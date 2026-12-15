//! Three-view head attached to a conventional layered body. Coordinates are
//! measured on the 768x920 portrait and a transparent 1536x1024 two-view sheet.
use super::{C, Face, Image, Mark, P, body::Surface, cross, ease, neck, quality, topology};
use crate::{
    avatar::{Avatar, Role},
    constants::MAX_YAW_DEGREES,
    deform::{Pose, deform, head_surface},
    params::*,
    raster::{self, Settings, View},
};
use anyhow::{Result, ensure};
use serde::Deserialize;

const W: usize = 768;
const H: usize = 920;
const AXIS: f32 = 386.;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Calibration {
    centers: [f32; 2],
    #[serde(default)]
    exposed_ears: bool,
    scale: f32,
    top: f32,
    eye_x: [f32; 2],
    eye_y: f32,
    // Half-width and half-height of the frontal eye patch (portrait pixels).
    eye_radii: Option<[f32; 2]>,
    // Fraction of the rear hair height to tuck under the painted crown.
    crown_inset: Option<f64>,
    mouth_y: f32,
    eye_bounds: [[[f32; 4]; 2]; 2],
    #[serde(default)]
    cut: [Vec<[f32; 2]>; 2],
    // front x,y / left x,y / right x,y / rotation weight
    points: Vec<[f32; 7]>,
}

struct Mesh {
    marks: Vec<Mark>,
    faces: Vec<Face>,
}
impl Mesh {
    fn new(c: &Calibration, side: usize) -> Result<Self> {
        let mut marks = Vec::new();
        for &[x, y, l, v, r, w, arc] in &c.points {
            let b = [P(l, v), P(r, w)][side];
            ensure!(
                (0. ..=768.).contains(&x)
                    && (0. ..=920.).contains(&y)
                    && (0. ..=768.).contains(&(b.0 - 768. * side as f32))
                    && (0. ..=1024.).contains(&b.1)
                    && (0. ..=1.).contains(&arc),
                "invalid head landmark"
            );
            let dst = P(
                AXIS + (b.0 - c.centers[side]) * c.scale,
                c.top + b.1 * c.scale,
            );
            marks.push(Mark {
                a: P(x, y),
                b,
                dst,
                axis: AXIS,
                x: x - AXIS,
                z: (dst.0 - AXIS) / C - (x - AXIS),
                arc,
            });
        }
        let faces = topology(&marks);
        ensure!(!faces.is_empty(), "empty head mesh");
        for &f in &faces {
            ensure!(
                quality(f, &marks) > 0.,
                "folded head mesh, side {side}, points {f:?}"
            );
        }
        Ok(Self { marks, faces })
    }
}

pub(crate) struct Head {
    mesh: [Mesh; 2],
    body: Vec<bool>,
    head: usize,
    front: Vec<u32>,
    sheet: Vec<u32>,
    sheet_scale: f32,
    far_delay: f32,
    pub(crate) crown_inset: f64,
    eye_radii: [f32; 2],
    eye_x: [f32; 2],
    eye_y: f32,
    mouth_y: f32,
    eye_bounds: [[[f32; 4]; 2]; 2],
}

fn reference() -> Settings {
    Settings {
        width: W,
        height: H,
        bg: 0,
        view: View::portrait(),
        ..Settings::default()
    }
}

fn front(a: &Avatar, body: &[bool], params: &Params) -> Vec<u32> {
    let mut p = DEFAULT;
    p[EYE_OPEN_L..=MOUTH_SMILE].copy_from_slice(&params[EYE_OPEN_L..=MOUTH_SMILE]);
    p[BLINK] = params[BLINK];
    let mask: Vec<_> = a
        .parts
        .iter()
        .zip(body)
        .map(|(part, &body)| part.visible && !body)
        .collect();
    // Jaw displacement is already in the attachment surface.
    let mut poses = deform(a, &p);
    for (part, pose) in a.parts.iter().zip(&mut poses) {
        if part.role == Role::Head {
            pose.vertices.clone_from(&part.grid);
        }
    }
    raster::render(a, &poses, &mask, reference())
}

impl Head {
    pub(crate) fn load(a: &Avatar, raw: &serde_json::Value, bytes: &[u8]) -> Result<Self> {
        let c = Calibration::deserialize(raw)?;
        let eye_radii = c.eye_radii.unwrap_or([28., 16.]);
        let crown_inset = c.crown_inset.unwrap_or(0.);
        ensure!(
            (4..=256).contains(&c.points.len())
                && (0.1..=2.).contains(&c.scale)
                && (0. ..=0.3).contains(&crown_inset)
                && c.centers.iter().all(|x| (0. ..=1536.).contains(x))
                && c.top.abs() < 920.
                && c.eye_x.iter().all(|x| (0. ..=768.).contains(x))
                && (0. ..=920.).contains(&c.eye_y)
                && eye_radii.iter().all(|r| (1. ..=48.).contains(r))
                && (0. ..=920.).contains(&c.mouth_y),
            "invalid head calibration"
        );
        for &[l, r, t, b] in c.eye_bounds.iter().flatten() {
            ensure!(
                l >= 0. && r <= 1536. && r - l >= 4. && t >= 0. && b <= 1024. && b - t >= 4.,
                "invalid eye bounds"
            );
        }
        let mesh = [Mesh::new(&c, 0)?, Mesh::new(&c, 1)?];
        let image = Image::read(bytes, (1536, 1024))?;
        let mut sheet: Vec<_> = image
            .data
            .chunks_exact(4)
            .map(|p| u32::from_le_bytes(p.try_into().unwrap()))
            .collect();
        // Bust paintings may include a collar. Clip along the measured jaw
        // once on load so the animated neck always shows beneath the head.
        for (side, cut) in c.cut.iter().enumerate() {
            if !cut.is_empty() {
                ensure!(
                    (2..=128).contains(&cut.len())
                        && cut.windows(2).all(|w| w[0][0] < w[1][0])
                        && cut.iter().flatten().all(|x| x.abs() <= 1536.),
                    "invalid jaw cut"
                );
                let curve: Vec<_> = cut.iter().map(|&[x, y]| P(x, y)).collect();
                for x in side * 768..(side + 1) * 768 {
                    let y = neck::height(&curve, x as f32 + 0.5);
                    for row in y as usize..1024 {
                        let p = &mut sheet[row * 1536 + x];
                        *p = raster::mix(0, *p, ((y - row as f32).clamp(0., 1.) * 256.) as u32);
                    }
                }
            }
            ensure!(
                sheet
                    .chunks_exact(1536)
                    .any(|row| row[side * 768..(side + 1) * 768]
                        .iter()
                        .any(|v| v >> 24 > 0)),
                "missing head artwork"
            );
        }
        // Cat ears have their own controls. Draw them behind the head on
        // every frame instead of baking them into the frontal texture.
        let body: Vec<_> = a
            .parts
            .iter()
            .map(|p| {
                p.visible
                    && ((a.cat_ears && p.role == Role::Ear)
                        || matches!(
                            p.role,
                            Role::Arm
                                | Role::Torso
                                | Role::BodyExtra
                                | Role::Leg
                                | Role::Neck
                                | Role::HairBack
                        ))
            })
            .collect();
        Ok(Self {
            mesh,
            head: a.parts.iter().position(|p| p.role == Role::Head).unwrap(),
            front: front(a, &body, &DEFAULT),
            body,
            sheet,
            sheet_scale: c.scale,
            // A visible far ear disappears before the temple rotates away.
            far_delay: if c.exposed_ears { -0.15 } else { 0.14 },
            crown_inset,
            eye_x: c.eye_x,
            eye_y: c.eye_y,
            eye_radii,
            mouth_y: c.mouth_y,
            eye_bounds: c.eye_bounds,
        })
    }

    pub(crate) fn render(
        &self,
        a: &Avatar,
        p: &Params,
        poses: &[Pose],
        settings: Settings,
    ) -> Vec<u32> {
        let mut frame = raster::render_from_row(a, poses, &self.body, settings, 0, None, Some(p));
        let yaw = (p[HEAD_YAW].clamp(-1., 1.) * a.tuning.yaw_degrees / MAX_YAW_DEGREES) as f32;
        let mesh = &self.mesh[usize::from(yaw > 0.)];
        let s = reference().view.projection(a, W as f64, H as f64);
        let (scale, tx, ty) =
            settings
                .view
                .projection(a, settings.width as f64, settings.height as f64);
        let part = &a.parts[self.head];
        let pose = head_surface(a, p, part);
        let attachment = Surface { part, pose: &pose };
        let posed: Vec<_> = mesh
            .marks
            .iter()
            .map(|m| {
                let mut v = m.pose(yaw.abs());
                let hair = ease(((m.a.0 - AXIS).abs() - 75.) / 42.)
                    * ease((m.a.1 - self.eye_y + 60.) / 280.);
                let fringe = ease((self.eye_y - m.a.1) / 45.) * ease((m.a.1 - 70.) / 140.);
                v.0 += hair * (12. * p[SWAY_SIDE] + 5. * p[SWAY_BACK]) as f32
                    + fringe * 5. * p[SWAY_FRONT] as f32;
                let q = P(
                    ((v.0 as f64 - s.1) / s.0) as f32,
                    ((v.1 as f64 - s.2) / s.0) as f32,
                );
                (q + attachment.displacement(q)) * scale as f32 + P(tx as f32, ty as f32)
            })
            .collect();
        let expression = Expression::new(p);
        let live = expression.active().then(|| front(a, &self.body, p));
        let pixels = live.as_deref().unwrap_or(&self.front);
        let w = settings.width;
        raster::bands(&mut frame, w, settings.threads, |top, band| {
            let end = top + band.len() / w;
            for &face in &mesh.faces {
                let [a, b, c] = face.map(|i| posed[i]);
                let area = cross(b - a, c - a);
                if area <= 0. {
                    continue;
                }
                let [i, j, k] = face.map(|i| mesh.marks[i]);
                let lo = (a.1.min(b.1).min(c.1) as usize).max(top);
                let hi = (a.1.max(b.1).max(c.1).ceil() as usize).min(end);
                for y in lo..hi {
                    let row = y as f32 + 0.5;
                    let (mut l, mut r) = (f32::INFINITY, f32::NEG_INFINITY);
                    for (mut u, mut v) in [(a, b), (b, c), (c, a)] {
                        if u.1 > v.1 {
                            std::mem::swap(&mut u, &mut v)
                        }
                        if u.1 <= row && row < v.1 {
                            let x = u.0 + (row - u.1) * (v.0 - u.0) / (v.1 - u.1);
                            l = l.min(x);
                            r = r.max(x);
                        }
                    }
                    let x0 = ((l - 0.5).ceil() as usize).min(w);
                    let x1 = ((r - 0.5).ceil() as usize).min(w);
                    for x in x0..x1 {
                        let d = P(x as f32 + 0.5, row) - a;
                        let u = cross(d, c - a) / area;
                        let v = cross(b - a, d) / area;
                        let src = i.a + (j.a - i.a) * u + (k.a - i.a) * v;
                        let dst = i.b + (j.b - i.b) * u + (k.b - i.b) * v;
                        let weight = self.weight(src, yaw);
                        let (src, weight) = if weight > 0 && live.is_some() {
                            self.animate(src, dst, yaw, weight, &expression)
                        } else {
                            (src, weight)
                        };
                        let color = if weight == 0 {
                            sample(pixels, W, src)
                        } else {
                            let side = self.painted_pixel(src, dst, yaw, &expression);
                            if weight == 256 {
                                side
                            } else {
                                raster::mix(sample(pixels, W, src), side, weight)
                            }
                        };
                        let dst = &mut band[(y - top) * w + x];
                        *dst = raster::over(color, *dst);
                    }
                }
            }
        });
        frame
    }

    // Stagger the reveal of the exposed ear, far temple, nose and fringe.
    // Reuse the animated frontal eyelids and lips at their projected positions.
    #[inline]
    fn weight(&self, p: P, yaw: f32) -> u32 {
        let t = yaw.abs();
        if t <= 0.12 {
            return 0;
        }
        let side = (p.0 - AXIS) * yaw.signum();
        let dy = p.1 - self.eye_y;
        let w = if t >= 0.85 {
            1.
        } else {
            let ear = ease((-side - 63.) / 28.) * ease((dy + 52.) / 53.);
            let far = ease((side - 74.) / 24.) * ease((dy + 49.) / 65.);
            let crown = 1. - ease((dy + 122.) / 109.);
            let nose = (1. - ease(((p.0 - 385.).abs() - 14.) / 18.))
                * (1. - ease(((dy - 43.).abs() - 16.) / 13.));
            let eye =
                (1. - ease((dy.abs() - 13.) / 13.)) * (1. - ease(((p.0 - 385.).abs() - 78.) / 12.));
            ease(
                (t - 0.31 + 0.19 * ear - self.far_delay * far - 0.14 * crown
                    + 0.12 * nose
                    + 0.10 * eye)
                    / (0.39 - 0.11 * nose - 0.05 * eye),
            )
        };
        // A narrow transition at the long locks avoids two translucent
        // tips over the collar when the hair slides past the shoulders.
        let locks = ease((dy - 80.) / 76.) * ease((side.abs() - 34.) / 30.);
        (256. * super::mix(w, ease((w - 0.31) / 0.38), locks)).round() as u32
    }

    #[inline]
    fn painted_pixel(&self, src: P, dst: P, yaw: f32, expr: &Expression) -> u32 {
        let base = sample(&self.sheet, 1536, dst);
        let idx = usize::from(src.0 > AXIS);
        let dy = src.1 - self.eye_y;
        let dx = src.0 - self.eye_x[idx];
        // Move the painted brow itself. Revealing the frontal brow over
        // the oblique painting would leave a second stroke near the fringe.
        let [rise, tilt] = expr.brows[idx];
        if (rise != 0. || tilt != 0.) && (-72. ..-18.).contains(&dy) && dx.abs() < 48. {
            // Pin the upper lid and forehead. Interpolate on either
            // side of the moving brow so no lash can enter the warp.
            let top = self.eye_bounds[usize::from(yaw > 0.)][idx][2];
            let h = (top - dst.1) * self.sheet_scale;
            let shift = (rise + tilt * dx).clamp(-10., 10.) * ease((48. - dx.abs()) / 21.);
            let center = 20. + shift;
            let falloff = (h / center).min((52. - h) / (52. - center)).clamp(0., 1.);
            let moved = P(dst.0, dst.1 + shift * falloff / self.sheet_scale);
            // Do not pull a strand across the skin or move hair with the brow.
            // Blend colours rather than UVs near a hair boundary. Sampling
            // halfway between the two positions can pick up a stray lock.
            let warm = |c: u32| {
                let red = (c & 255) as f32;
                let blue = ((c >> 16) & 255) as f32;
                let green = ((c >> 8) & 255) as f32;
                ease((red - blue - 5.) / 10.) * ease((red - green + 2.) / 7.)
            };
            if falloff > 0. {
                let shifted = sample(&self.sheet, 1536, moved);
                return raster::mix(
                    base,
                    shifted,
                    (256. * warm(base) * warm(shifted)).round() as u32,
                );
            }
        }
        base
    }

    // Bounds are measured in the painted sheet, independently of the
    // frontal eyelid guides. This keeps the reveal inside the bangs even
    // at the foreshortened outer corner of the far eye.
    #[inline]
    fn animate(&self, src: P, dst: P, yaw: f32, weight: u32, expr: &Expression) -> (P, u32) {
        let dy = src.1 - self.eye_y;
        let idx = usize::from(src.0 > AXIS);
        let dx = src.0 - self.eye_x[idx];
        let mut pos = src;
        let mut amount = 0.;
        if (-33. ..30.).contains(&dy) && dx.abs() < 48. && expr.eyes[idx] > 0. {
            let [l, r, t, b] = self.eye_bounds[usize::from(yaw > 0.)][idx];
            let x = (2. * dst.0 - l - r) / (r - l);
            let y = (2. * dst.1 - t - b) / (b - t);
            let edge = 1. - x * x - y * y;
            amount = expr.eyes[idx] * ease((edge + 0.18) / 0.28);
            // Straighten the lid and the iris when the gaze moves across
            // triangles that have different horizontal magnifications.
            let target = P(
                self.eye_x[idx] + x * self.eye_radii[0],
                self.eye_y + y * self.eye_radii[1],
            );
            pos = src.lerp(target, 0.78 * amount * weight as f32 / 256.);
        }
        if expr.lips > 0. && (src.1 - self.mouth_y).abs() < 36. {
            let u = (src.0 - AXIS) / 42.;
            let v = (src.1 - self.mouth_y - 4.) / 30.;
            amount = expr.lips * ease((1.1 - u * u - v * v) / 0.48);
        }
        // Keep animated lids and lips inside the side painting at the far contour.
        if amount > 0. && sample(&self.sheet, 1536, dst) >> 24 < 192 {
            return (src, weight);
        }
        (pos, (weight as f32 * (1. - amount)).round() as u32)
    }
}

struct Expression {
    eyes: [f32; 2],
    brows: [[f32; 2]; 2],
    lips: f32,
}
impl Expression {
    fn new(p: &Params) -> Self {
        let strength = |v: f64| ease(v.abs() as f32 * 5.);
        Self {
            eyes: std::array::from_fn(|i| {
                strength(1. - p[EYE_OPEN_L + i] * (1. - p[BLINK]))
                    .max(strength(p[GAZE_X]))
                    .max(strength(p[GAZE_Y]))
            }),
            brows: std::array::from_fn(|i| {
                [
                    10. * p[BROW_RAISE_L + i] as f32,
                    (if i == 0 { -1. } else { 1. }) * p[BROW_TILT_L + i] as f32 * 0.2,
                ]
            }),
            lips: strength(p[MOUTH_OPEN] * 4.)
                .max(strength(p[MOUTH_WIDE]))
                .max(strength(p[MOUTH_SMILE])),
        }
    }
    fn active(&self) -> bool {
        self.lips > 0. || self.eyes.iter().any(|&v| v > 0.) || self.brows != [[0.; 2]; 2]
    }
}

#[inline]
fn sample(image: &[u32], w: usize, p: P) -> u32 {
    let x = p.0 - 0.5;
    let y = p.1 - 0.5;
    if x < 0. || y < 0. || x >= w as f32 - 1. || y >= (image.len() / w - 1) as f32 {
        return 0;
    }
    let i = y as usize * w + x as usize;
    let k = (x.fract() * 256.) as u32;
    raster::mix(
        raster::mix(image[i], image[i + 1], k),
        raster::mix(image[i + w], image[i + w + 1], k),
        (y.fract() * 256.) as u32,
    )
}
