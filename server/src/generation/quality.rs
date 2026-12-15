//! Deterministic contact sheet and inexpensive visual checks. The inspection
//! owns its animation state so it cannot move a connected viewer's avatar.
use crate::{
    animator::Mode,
    avatar::{Avatar, Level, Role},
    frame::{Encoder, Format, HEADER},
    params::*,
    raster::{Settings, ViewPreset},
    server::Session,
};
use anyhow::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{fs, path::Path};

const W: usize = 320;
const H: usize = 400;
const N: usize = 13;
const MID: usize = N / 2;

// Detect a second, displaced drawing of the upper garment. Ignore fine
// lighting differences and transparency at the armholes.
fn shifted_ink(front: &Level, side: &Level) -> bool {
    let mut solid = 0;
    let mut changed = 0;
    for y in (0..front.height / 4).step_by(3) {
        for x in (0..front.width).step_by(3) {
            let i = y * (front.width + 1) + x;
            let (a, b) = (front.pixels[i], side.pixels[i]);
            if a >> 24 < 200 || b >> 24 < 200 {
                continue;
            }
            solid += 1;
            let delta: u32 = [0, 8, 16]
                .iter()
                .map(|s| ((a >> s) & 255u32).abs_diff((b >> s) & 255u32))
                .sum();
            if delta > 3 * 48 {
                changed += 1;
            }
        }
    }
    solid > 50 && changed * 10 > solid
}

fn gap(a: &Avatar, settings: Settings, pixels: &[u32]) -> bool {
    let (scale, tx, ty) = settings.view.projection(a, W as f64, H as f64);
    let [cx, chin] = a.landmarks.chin;
    let f = a.landmarks.face_width;
    let x = |offset: f64| ((cx + offset * f) * scale + tx).clamp(0., W as f64) as usize;
    let y = |offset: f64| ((chin + offset * f) * scale + ty).clamp(0., H as f64) as usize;
    let (l, r) = (x(-0.17), x(0.17));
    if l >= r {
        return false;
    }
    (y(-0.06)..y(0.4)).any(|row| {
        pixels[row * W + l..row * W + r]
            .iter()
            .filter(|p| **p >> 24 < 80)
            .count()
            * 3
            > r - l
    })
}

// Check for detached sleeves and feet in the rendered silhouette. Ignore
// small highlights and accessories. Only count a second substantial island.
fn detached(pixels: &[u32]) -> bool {
    let mut mask: Vec<_> = pixels.iter().map(|p| p >> 24 >= 80).collect();
    let mut islands = 0;
    let mut stack = Vec::new();
    for start in 0..mask.len() {
        if !mask[start] {
            continue;
        }
        stack.push(start);
        mask[start] = false;
        let mut count = 0;
        while let Some(i) = stack.pop() {
            count += 1;
            let x = i % W;
            for y in (i / W).saturating_sub(1)..=(i / W + 1).min(H - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(W - 1) {
                    let j = y * W + col;
                    if mask[j] {
                        mask[j] = false;
                        stack.push(j);
                    }
                }
            }
        }
        if count > W * H / 600 {
            islands += 1;
        }
        if islands >= 2 {
            return true;
        }
    }
    false
}

// A brow sometimes gets extracted both as a separate part and as part of
// the lid. Check actual ink intersections, not just overlapping rectangles.
fn overlapping_brow(a: &Avatar) -> bool {
    for brow in a.parts.iter().filter(|p| p.visible && p.role == Role::Brow) {
        let b = brow.rect;
        let base = &brow.levels[0];
        for lid in a.parts.iter().filter(|p| {
            p.visible && matches!(p.role, Role::EyeLine | Role::EyeClosed) && p.side == brow.side
        }) {
            let r = lid.rect;
            if r.y >= b.y + b.h || r.y + r.h <= b.y {
                continue;
            }
            let eye = &lid.levels[0];
            let mut ink = 0;
            let mut overlap = 0;
            for y in 0..base.height {
                let v = (b.y + (y as f64 + 0.5) * b.h / base.height as f64 - r.y) / r.h;
                for x in 0..base.width {
                    if base.pixels[y * (base.width + 1) + x] >> 24 < 100 {
                        continue;
                    }
                    ink += 1;
                    let u = (b.x + (x as f64 + 0.5) * b.w / base.width as f64 - r.x) / r.w;
                    if (0.0..1.).contains(&u) && (0.0..1.).contains(&v) {
                        let j = (v * eye.height as f64) as usize * (eye.width + 1)
                            + (u * eye.width as f64) as usize;
                        if eye.pixels[j] >> 24 > 80 {
                            overlap += 1;
                        }
                    }
                }
            }
            if ink > 10 && overlap * 2 > ink {
                return true;
            }
        }
    }
    false
}

pub(super) fn inspect(a: &Avatar) -> Result<(Value, Vec<u8>)> {
    let cast = std::slice::from_ref(a);
    let wide = a.has_portrait_rig();
    let limit = if wide {
        a.tuning.yaw_degrees
    } else {
        a.tuning.yaw_degrees.min(21.)
    };
    let rows = if a.can_walk_in_place() { 6 } else { 5 };
    let mut sheet = vec![0; N * W * H * rows];
    let mut issues = Vec::new();
    let mut flag = |message: &str, row: usize, col: usize, fix: &str| {
        issues.push(json!({"message":message,"row":row,"col":col,"fix":fix}));
    };
    if let Some(torso) = a.parts.iter().find(|p| p.role == Role::Torso)
        && let Some(sides) = torso.turn_images()
        && let Some(index) = sides.iter().position(|s| shifted_ink(&torso.levels[0], s))
    {
        flag(
            "胸元の絵柄に大きな差があります。襟やボタンの重なりを確認してください。",
            0,
            if index == 0 { 3 } else { 9 },
            "garment",
        );
    }
    if !a.can_walk_in_place() && a.content.as_ref().is_some_and(|c| !c.cut) {
        flag(
            "歩行用の脚を検出できません。足先までの輪郭を確認してください。",
            4,
            MID,
            "torso",
        );
    }
    if overlapping_brow(a) {
        flag(
            "眉とまぶたの線が重なっています。眉の二重描画を確認してください。",
            1,
            MID,
            "refit",
        );
    }
    let mut separated = false;
    let mut neck = false;
    let mut missing_motion = [false; 2];
    for col in 0..N {
        let yaw = col as f64 / MID as f64 - 1.;
        let mut neutral = Vec::new();
        for row in 0..rows {
            let mut s = Session::new(a);
            s.settings.width = W;
            s.settings.height = H;
            s.settings.bg = 0;
            if row >= 4 {
                s.settings.view.preset = Some(ViewPreset::Full);
            }
            let animator = &mut s.animator;
            animator.mode = Mode::Manual;
            animator.auto_blink = false;
            animator.breath = false;
            animator.sway = false;
            let p = &mut animator.manual;
            p[HEAD_YAW] = yaw;
            p[BODY_YAW] = yaw;
            match row {
                1 => p[BLINK] = 1.,
                2 => p[MOUTH_OPEN] = 0.85,
                3 => {
                    p[MOUTH_SMILE] = 1.;
                    p[MOUTH_WIDE] = 0.45;
                }
                5 => {
                    animator.walk.configure(Some("walk"), None, None).unwrap();
                    for _ in 0..(5 + col) {
                        s.step(cast, 0.07);
                    }
                }
                _ => {}
            }
            let poses = s.step(cast, 0.);
            let pixels = s.render(cast, &poses);
            if row == 0 && !neck && gap(a, s.settings, &pixels) {
                flag(
                    "顎の下に透けた箇所があります。首のつながりを確認してください。",
                    row,
                    col,
                    "adjust",
                );
                neck = true;
            }
            if row >= 4 && !separated && detached(&pixels) {
                flag(
                    "全身の輪郭が離れています。肩や足のつながりを確認してください。",
                    row,
                    col,
                    "refit",
                );
                separated = true;
            }
            if (1..=2).contains(&row) && !missing_motion[row - 1] {
                let changed = pixels
                    .iter()
                    .zip(&neutral)
                    .filter(|(a, b)| a != b)
                    .take(12)
                    .count();
                if changed < 12 {
                    missing_motion[row - 1] = true;
                    let (msg, fix) = if row == 1 {
                        (
                            "まばたきの変化が小さいため、閉じ目を確認してください。",
                            "eye_closed",
                        )
                    } else {
                        (
                            "口の開閉が小さいため、開いた口を確認してください。",
                            "mouth_open",
                        )
                    };
                    flag(msg, row, col, fix);
                }
            }
            for (y, line) in pixels.chunks_exact(W).enumerate() {
                let start = (row * H + y) * W * N + col * W;
                for (out, &px) in sheet[start..start + W].iter_mut().zip(line) {
                    let alpha = px >> 24;
                    let bg = |v: u32| v * (255 - alpha) / 255;
                    *out = px + (bg(27) | (bg(30) << 8) | (bg(39) << 16));
                }
            }
            if row == 0 {
                neutral = pixels;
            }
        }
    }
    let mut jpeg = Encoder::new()?.encode(&sheet, W * N, H * rows, Format::Jpeg, 93, 0)?;
    jpeg.drain(..HEADER);
    Ok((
        json!({"name":a.name,"columns":N,"rows":rows,"limit":limit,"wide":wide,"issues":issues}),
        jpeg,
    ))
}

pub(super) fn record(a: &Avatar, dir: &Path) -> Result<()> {
    let (report, sheet) = inspect(a)?;
    fs::write(dir.join("inspection.jpg"), sheet)?;
    fs::write(dir.join("inspection.json"), serde_json::to_vec(&report)?)?;
    Ok(())
}

pub(super) fn response(mut report: Value, sheet: Vec<u8>) -> Value {
    report["image"] = json!(STANDARD.encode(sheet));
    report["state"] = json!("ready");
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separation_ignores_pixel_noise() {
        let mut frame = vec![0; W * H];
        frame[W..3 * W].fill(!0);
        frame[8 * W] = !0;
        assert!(!detached(&frame));
        frame[6 * W..8 * W].fill(!0);
        assert!(detached(&frame));
        for y in 3..6 {
            frame[y * W + 3] = !0;
        }
        assert!(!detached(&frame));
    }

    #[test]
    fn clothing_check_distinguishes_light_and_displaced_ink() {
        let front = Level {
            width: 120,
            height: 320,
            pixels: vec![0xff303030; 121 * 321],
            occupied: vec![],
        };
        let mut side = front.clone();
        side.pixels.fill(0xff404040);
        assert!(!shifted_ink(&front, &side));
        for row in side.pixels.chunks_mut(121) {
            row[40..70].fill(0xffeeeeee);
        }
        assert!(shifted_ink(&front, &side));
    }
}
