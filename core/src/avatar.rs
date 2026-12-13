use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

pub type Point = [f64; 2];
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Torso,
    Neck,
    Arm,
    Leg,
    BodyExtra,
    Head,
    Ear,
    HairBack,
    HairSide,
    HairFront,
    HeadExtra,
    Nose,
    Brow,
    EyeWhite,
    Iris,
    EyeLine,
    EyeClosed,
    MouthClosed,
    MouthOpen,
    FaceExtra,
}
use Role::*;
impl Role {
    fn depth(self) -> f64 {
        match self {
            Ear => -0.15,
            HairBack => -0.8,
            HairSide => 0.2,
            HairFront => 0.7,
            Nose => 1.,
            Brow => 0.6,
            EyeWhite | Iris => 0.45,
            EyeLine | EyeClosed | FaceExtra => 0.5,
            MouthClosed | MouthOpen => 0.55,
            _ => 0.,
        }
    }
}
#[derive(Deserialize, Default, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    Right,
    #[default]
    None,
}
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Front,
    Side,
    Back,
    Extra,
}
#[derive(Deserialize, Default, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Down,
    Up,
}
#[derive(Deserialize, Clone, Copy)]
pub struct Sway {
    pub channel: Channel,
    #[serde(default = "amount")]
    pub amount: f64,
    #[serde(default)]
    pub direction: Direction,
}
fn amount() -> f64 {
    0.05
}
fn one() -> f64 {
    1.
}
fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
#[derive(Deserialize, Clone, Copy)]
pub struct Mesh {
    pub cols: usize,
    pub rows: usize,
}
#[derive(Deserialize)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
}
#[derive(Deserialize)]
pub struct Content {
    pub top: f64,
    pub bottom: f64,
    pub cut: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Landmarks {
    pub face_width: f64,
    pub head_center: Point,
    pub head_pivot: Point,
    pub body_pivot: Point,
    pub chin: Point,
    pub mouth: Point,
}
#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tuning {
    /// Reduce the inward step for figures already standing with feet close together.
    pub walk_inset_scale: f64,
    /// Fade torso motion from the hip to this height on standing figures.
    pub fixed_from_y: Option<f64>,
    pub yaw_degrees: f64,
    pub yaw_height: f64,
    pub eye_gap: [f64; 2],
    pub mouth_gap: [f64; 2],
    pub lip_curve: f64,
    pub lip_line: f64,
    pub pitch_degrees: f64,
    pub roll_degrees: f64,
    pub mouth_open_scale: f64,
    pub jaw_drop: f64,
    pub gaze_x: f64,
    pub gaze_y: f64,
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
            walk_inset_scale: 1.,
            fixed_from_y: None,
            yaw_degrees: 21.,
            yaw_height: 0.55,
            eye_gap: [0.18, 0.85],
            mouth_gap: [0.12, 0.88],
            lip_curve: 0.,
            lip_line: 0.5,
            pitch_degrees: 7.,
            roll_degrees: 9.,
            mouth_open_scale: 1.,
            jaw_drop: 0.04,
            gaze_x: 0.16,
            gaze_y: 0.10,
        }
    }
}
#[derive(Deserialize)]
pub struct Part {
    pub id: String,
    image: String,
    pub rect: Rect,
    pub mesh: Mesh,
    pub role: Role,
    #[serde(default)]
    pub side: Side,
    #[serde(default = "unset")]
    pub depth: f64,
    #[serde(default = "unset_point")]
    pub anchor: Point,
    #[serde(rename = "clip")]
    mask: Option<String>,
    pub sway: Option<Sway>,
    #[serde(rename = "seamX")]
    pub seam_x: Option<f64>,
    #[serde(rename = "seamY")]
    pub seam_y: Option<f64>,
    #[serde(rename = "ankleY")]
    pub ankle_y: Option<f64>,
    #[serde(default = "one")]
    pub opacity: f64,
    #[serde(default = "yes")]
    pub visible: bool,
    #[serde(skip)]
    pub clip: Option<usize>,
    #[serde(skip)]
    pub levels: Vec<Level>,
    #[serde(skip)]
    pub grid: Vec<Point>,
    #[serde(skip)]
    pub uv: Vec<[f32; 2]>,
    #[serde(skip)]
    pub(crate) closed_y: Vec<f64>,
    #[serde(skip)]
    pub(crate) collar_y: Vec<f64>,
    #[serde(skip)]
    pub(crate) joined: Option<crate::fit::JoinedLegs>,
}
fn unset() -> f64 {
    f64::NAN
}
fn unset_point() -> Point {
    [f64::NAN; 2]
}
#[derive(Deserialize)]
pub struct Avatar {
    format: String,
    version: u32,
    pub name: String,
    pub canvas: Canvas,
    pub landmarks: Landmarks,
    pub content: Option<Content>,
    #[serde(default)]
    pub tuning: Tuning,
    pub parts: Vec<Part>,
    #[serde(skip)]
    pub cat_ears: bool,
    #[serde(skip)]
    pub id: String,
}
impl Avatar {
    pub fn can_walk(&self) -> bool {
        self.parts.iter().any(|p| p.joined.is_some())
            || [Side::Left, Side::Right]
                .into_iter()
                .all(|side| self.parts.iter().any(|p| p.role == Leg && p.side == side))
    }
    pub fn can_walk_in_place(&self) -> bool {
        self.can_walk()
            || (self.content.as_ref().is_some_and(|c| c.cut)
                && self.parts.iter().any(|p| p.role == Torso))
    }
}

#[cfg(not(target_arch = "wasm32"))]
use std::fs::{self, File};

#[cfg(not(target_arch = "wasm32"))]
pub fn load(dir: &Path) -> Result<Avatar> {
    let bytes = fs::read(dir.join("avatar.json"))?;
    let id = dir.file_name().context("directory name")?.to_string_lossy();
    load_bytes(&id, &bytes, |name| Ok(fs::read(dir.join(name))?))
}

/// Decode a manifest and its referenced PNG files from any storage backend.
pub fn load_bytes(
    id: &str,
    bytes: &[u8],
    mut read: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<Avatar> {
    let raw: serde_json::Value = serde_json::from_slice(bytes)?;
    let mut a: Avatar = serde_path_to_error::deserialize(&raw).map_err(|e| {
        let path = e.path().to_string();
        let id = path
            .strip_prefix("parts[")
            .and_then(|s| s.split(']').next()?.parse::<usize>().ok())
            .and_then(|i| raw["parts"][i]["id"].as_str())
            .unwrap_or("");
        anyhow::anyhow!("{id} {e}")
    })?;
    ensure!(a.format == "cpu-avatar" && a.version == 1, "format/version");
    ensure!(a.canvas.width > 0 && a.canvas.height > 0, "canvas");
    ensure!(a.landmarks.face_width > 0., "landmarks.faceWidth");
    ensure!(
        (0. ..=1.).contains(&a.tuning.walk_inset_scale),
        "tuning.walkInsetScale"
    );
    for (name, [top, bottom]) in [
        ("eyeGap", a.tuning.eye_gap),
        ("mouthGap", a.tuning.mouth_gap),
    ] {
        ensure!(0. <= top && top < bottom && bottom <= 1., "tuning.{name}");
    }
    ensure!((-1. ..=1.).contains(&a.tuning.lip_curve), "tuning.lipCurve");
    ensure!((0. ..=1.).contains(&a.tuning.lip_line), "tuning.lipLine");
    ensure!(
        (0. ..=1.).contains(&a.tuning.yaw_height),
        "tuning.yawHeight"
    );
    if let Some(y) = a.tuning.fixed_from_y {
        ensure!(
            y > a.landmarks.body_pivot[1] + crate::constants::HIP * a.landmarks.face_width
                && y <= a.canvas.height as f64,
            "tuning.fixedFromY must be below the hip and within the canvas"
        );
    }
    if let Some(c) = &a.content {
        ensure!(c.bottom > c.top, "content.bottom")
    }
    a.id = id.to_owned();
    let custom_lips = ["mouthGap", "lipCurve", "lipLine"]
        .iter()
        .any(|k| raw["tuning"].get(*k).is_some());
    let painted_lips = !custom_lips
        && a.parts
            .iter()
            .any(|p| p.role == MouthClosed && p.rect.h > p.rect.w * 0.2);
    let combined = a.tuning.fixed_from_y.is_some() && !a.parts.iter().any(|p| p.role == Leg);
    let mut ids = HashMap::new();
    let mut head = false;
    for (i, p) in a.parts.iter_mut().enumerate() {
        let id = &p.id;
        if p.role == Head {
            ensure!(!head, "{id} role: duplicate head");
            head = true
        }
        ensure!(!ids.contains_key(id), "{id} duplicate id");
        if let Some(m) = &p.mask {
            p.clip = Some(
                *ids.get(m)
                    .with_context(|| format!("{id} clip {m} must precede part"))?,
            )
        }
        ids.insert(id.clone(), i);
        if matches!(
            p.role,
            Arm | Leg | Brow | EyeWhite | Iris | EyeLine | EyeClosed
        ) {
            ensure!(p.side != Side::None, "{id} side required")
        }
        let Rect { x, y, w, h } = p.rect;
        ensure!(w > 0. && h > 0., "{id} rect.w/h");
        if let Some(seam) = p.seam_x {
            ensure!(
                p.role == Arm && seam > x && seam < x + w,
                "{id} seamX must be inside an arm rect"
            );
        }
        if let Some(seam) = p.seam_y {
            ensure!(
                matches!(p.role, Arm | Neck) && p.seam_x.is_none() && seam > y && seam < y + h,
                "{id} seamY requires an arm or neck, an interior y coordinate and no seamX"
            );
        }
        let Mesh { cols, rows } = p.mesh;
        ensure!(
            (1..=64).contains(&cols) && (1..=64).contains(&rows),
            "{id} mesh.cols/rows"
        );
        ensure!((0. ..=1.).contains(&p.opacity), "{id} opacity");
        if p.depth.is_nan() {
            p.depth = p.role.depth()
        }
        ensure!((-1. ..=1.).contains(&p.depth), "{id} depth");
        if p.anchor[0].is_nan() {
            p.anchor = [x + w / 2., y + h / 2.]
        }
        if p.role == Leg {
            let knee = p.anchor[1];
            ensure!(
                knee > y
                    && knee
                        > a.landmarks.body_pivot[1]
                            + crate::constants::HIP * a.landmarks.face_width
                    && p.ankle_y.is_some_and(|ankle| knee < ankle && ankle < y + h),
                "{id} leg needs knee anchor and ankleY below the knee inside its rect"
            );
        }
        ensure!(
            !p.image.contains("..") && Path::new(&p.image).is_relative(),
            "{id} image path"
        );
        if p.role == MouthOpen && painted_lips {
            p.mesh.cols = cols.max(16);
            p.mesh.rows = rows.max(24);
        }
        if combined && p.role == Torso {
            // Resolve each side of the narrow channel between the shoes.
            p.mesh.cols = cols.max(48);
            p.mesh.rows = rows.max(64);
        }
        let Mesh { cols, rows } = p.mesh;
        p.levels = read(&p.image)
            .and_then(|data| texture(&data, p.mesh))
            .with_context(|| format!("{id} image {}", p.image))?;
        if combined && p.role == Torso {
            let f = a.landmarks.face_width;
            let [cx, by] = a.landmarks.body_pivot;
            p.joined = crate::fit::joined_legs(p, cx, by + crate::constants::HIP * f, f);
        }
        for j in 0..=rows {
            for i in 0..=cols {
                p.grid.push([
                    x + w * i as f64 / cols as f64,
                    y + h * j as f64 / rows as f64,
                ]);
                p.uv.push([i as f32 / cols as f32, j as f32 / rows as f32]);
            }
        }
    }
    ensure!(head, "parts.role: missing head");
    crate::fit::fit(&mut a, painted_lips);
    Ok(a)
}

pub struct Level {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
    pub occupied: Vec<bool>,
}
fn texture(bytes: &[u8], mesh: Mesh) -> Result<Vec<Level>> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info()?;
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data)?;
    let (mut w, mut h) = (info.width as usize, info.height as usize);
    ensure!(w <= 32768 && h <= 32768, "texture exceeds 16.16 range");
    let mut pixels: Vec<_> = data[..info.buffer_size()]
        .chunks_exact(info.color_type.samples())
        .map(|s| {
            let [r, g, b, a] = match *s {
                [g] => [g, g, g, 255],
                [g, a] => [g, g, g, a],
                [r, g, b] => [r, g, b, 255],
                [r, g, b, a] => [r, g, b, a],
                _ => unreachable!(),
            };
            let mul = |c: u8| ((c as u32 * a as u32 + 127) / 255) as u8;
            u32::from_le_bytes([mul(r), mul(g), mul(b), a])
        })
        .collect();
    let mut levels = Vec::new();
    loop {
        let mut padded = Vec::with_capacity((w + 1) * (h + 1));
        for row in pixels.chunks_exact(w) {
            padded.extend(row);
            padded.push(row[w - 1]);
        }
        padded.extend_from_within((h - 1) * (w + 1)..);
        let mut occupied = Vec::new();
        let range = |i: usize, count: usize, n: usize| {
            let edge = |j| ((j as f64 / count as f64) * n as f64 - 0.5).floor() as i32;
            (edge(i) - 1).max(0) as usize..=(edge(i + 1) + 2).min(n as i32 - 1) as usize
        };
        for j in 0..mesh.rows {
            for i in 0..mesh.cols {
                occupied.push(
                    range(j, mesh.rows, h)
                        .any(|y| range(i, mesh.cols, w).any(|x| pixels[y * w + x] >> 24 != 0)),
                );
            }
        }
        levels.push(Level {
            width: w,
            height: h,
            pixels: padded,
            occupied,
        });
        if levels.len() == 6 || w == 1 && h == 1 {
            break;
        }
        let stride = w + 1;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        let p = &levels.last().unwrap().pixels;
        pixels.clear();
        for y in 0..h {
            for x in 0..w {
                let i = 2 * (y * stride + x);
                let mut out = 0;
                for shift in [0, 8, 16, 24] {
                    let sum = [i, i + 1, i + stride, i + stride + 1]
                        .map(|k| (p[k] >> shift) & 255u32)
                        .iter()
                        .sum::<u32>();
                    out |= ((sum + 2) / 4) << shift;
                }
                pixels.push(out);
            }
        }
    }
    Ok(levels)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(path: &Path, w: usize, h: usize, frame: &[u32]) -> Result<()> {
    let mut enc = png::Encoder::new(File::create(path)?, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.write_header()?.write_image_data(
        &frame
            .iter()
            .flat_map(|p| p.to_le_bytes())
            .collect::<Vec<_>>(),
    )?;
    Ok(())
}
