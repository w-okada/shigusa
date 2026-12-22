//! Three-view portrait renderer. The landmark tables and facial controls
//! are calibrated for the Ito paintings, in the original canvas units.
use crate::{avatar::Avatar, params::*, raster::Settings};
use anyhow::{Context, Result, ensure};
use std::sync::{Arc, Mutex, Weak};
mod body;
use body::Body;
#[cfg(target_arch = "x86_64")]
mod avx;
mod coverage;
mod expression;
mod full;
pub(crate) mod keyed;
#[cfg(target_arch = "x86_64")]
mod keyed_avx;
mod legs;
mod motion;
mod neck;
use std::f32::consts::FRAC_1_SQRT_2 as C;
use std::ops::{Add, Mul, Sub};
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct P(f32, f32);
impl P {
    fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}
impl Add for P {
    type Output = P;
    fn add(self, p: P) -> P {
        P(self.0 + p.0, self.1 + p.1)
    }
}
impl Sub for P {
    type Output = P;
    fn sub(self, p: P) -> P {
        P(self.0 - p.0, self.1 - p.1)
    }
}
impl Mul<f32> for P {
    type Output = P;
    fn mul(self, s: f32) -> P {
        P(self.0 * s, self.1 * s)
    }
}
fn cross(a: P, b: P) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[derive(Clone, Copy)]
struct Mark {
    a: P,
    b: P,
    dst: P,
    x: f32,
    z: f32,
    arc: f32,
    axis: f32,
}
fn calibrate(left: bool, p: P) -> P {
    if left {
        P(764. + (p.0 - 1467.) * 1.36, p.1 * 1.365 + 87.)
    } else {
        P(
            764. + (p.0 - 505.) * 0.924,
            p.1 * 0.9 + 86. + 12. * ease(p.1 / 220.) * (1. - ease((p.1 - 410.) / 580.)),
        )
    }
}
impl Mark {
    fn parse(line: &str, left: bool) -> Self {
        let mut fields = line
            .split_whitespace()
            .map(|s| s.parse::<f32>().expect("built-in landmark"));
        let [x, y, u, v] = std::array::from_fn(|_| fields.next().expect("landmark coordinate"));
        let a = P(x, y);
        let b = P(u, v);
        let dst = calibrate(left, b);
        let x = x - 764.;
        Self {
            a,
            b,
            dst,
            x,
            z: ((dst.0 - 764.) - C * x) / C,
            axis: 764.,
            arc: fields.next().unwrap_or(if left { 0.6 } else { 1. }),
        }
    }
    fn pose(self, t: f32) -> P {
        let (s, c) = (t * std::f32::consts::FRAC_PI_4).sin_cos();
        // x' = x cos(yaw) + z sin(yaw). Silhouettes slide across the
        // surface, so the outer contour follows the measured outline instead.
        let turned = self.x * c + self.z * s;
        let outline = mix(self.x, self.dst.0 - self.axis, t);
        P(
            self.axis + mix(outline, turned, self.arc),
            mix(self.a.1, self.dst.1, t),
        )
    }
}
type Face = [usize; 3];
fn quality(f: Face, m: &[Mark]) -> f32 {
    // Twice the minimum signed projected area across the turn.
    (0..=8)
        .map(|i| {
            let t = i as f32 / 8.;
            let [a, b, c] = f.map(|v| m[v].pose(t));
            cross(b - a, c - a)
        })
        .fold(f32::INFINITY, f32::min)
}
fn topology(m: &[Mark]) -> Vec<Face> {
    let p: Vec<_> = m
        .iter()
        .map(|v| {
            let P(x, y) = v.pose(0.5);
            delaunator::Point {
                x: x as f64,
                y: y as f64,
            }
        })
        .collect();
    let mut faces: Vec<Face> = delaunator::triangulate(&p)
        .triangles
        .chunks_exact(3)
        .map(|t| [t[0], t[2], t[1]])
        .collect();
    // A diagonal that is legal in one view can invert in the other.
    // Choose the alternate diagonal only if it improves the worst pose.
    for _ in 0..64 {
        let mut edited = false;
        for i in 0..faces.len() {
            let f = faces[i];
            let q = quality(f, m);
            if q > 1. {
                continue;
            }
            for k in 0..3 {
                let (a, b, c) = (f[k], f[(k + 1) % 3], f[(k + 2) % 3]);
                let Some(j) = faces
                    .iter()
                    .position(|r| r.contains(&a) && r.contains(&b) && !r.contains(&c))
                else {
                    continue;
                };
                let g = faces[j];
                let d = *g.iter().find(|&&x| x != a && x != b).unwrap();
                if faces.iter().any(|r| r.contains(&c) && r.contains(&d)) {
                    continue;
                }
                let (u, v) = ([a, d, c], [c, d, b]);
                if quality(u, m).min(quality(v, m)) > q.min(quality(g, m)) + 0.01 {
                    faces[i] = u;
                    faces[j] = v;
                    edited = true;
                    break;
                }
            }
        }
        if !edited {
            break;
        }
    }
    faces
}
#[derive(Default)]
struct Image {
    data: Vec<u8>,
    w: usize,
    h: usize,
}
impl Image {
    fn read(bytes: &[u8], size: (u32, u32)) -> Result<Self> {
        let mut r = png::Decoder::new(bytes).read_info()?;
        ensure!(
            r.info().size() == size
                && r.info().color_type == png::ColorType::Rgba
                && r.info().bit_depth == png::BitDepth::Eight,
            "expected {}x{} RGBA8 portrait",
            size.0,
            size.1
        );
        let mut data = vec![0; r.output_buffer_size()];
        r.next_frame(&mut data)?;
        for p in data.chunks_exact_mut(4) {
            let alpha = p[3] as u32;
            for v in &mut p[..3] {
                *v = ((*v as u32 * alpha + 127) / 255) as u8;
            }
        }
        Ok(Self {
            data,
            w: size.0 as usize,
            h: size.1 as usize,
        })
    }

    // Extract the already decoded premultiplied texture, without mip padding.
    fn part(a: &Avatar, id: &str, w: usize, h: usize) -> Result<Self> {
        let level = &a
            .parts
            .iter()
            .find(|p| p.id == id)
            .with_context(|| format!("missing portrait part {id}"))?
            .levels[0];
        ensure!(
            (level.width, level.height) == (w, h),
            "portrait part {id} dimensions"
        );
        let data = level
            .pixels
            .chunks_exact(w + 1)
            .take(h)
            .flat_map(|row| row[..w].iter().flat_map(|p| p.to_le_bytes()))
            .collect();
        Ok(Self { data, w, h })
    }
    #[inline(always)]
    fn get(&self, p: P) -> [f32; 4] {
        if p.0 < 0.
            || p.1 < 0.
            || p.0 >= self.w.saturating_sub(1) as f32
            || p.1 >= self.h.saturating_sub(1) as f32
        {
            return [0.; 4];
        }
        let (x, y) = (p.0 as i32, p.1 as i32);
        let i = (y as usize * self.w + x as usize) * 4;
        let a: [u8; 8] = self.data[i..i + 8].try_into().unwrap();
        let j = i + self.w * 4;
        let b: [u8; 8] = self.data[j..j + 8].try_into().unwrap();
        // A large share of the two key drawings is empty around the silhouette.
        if a == [0; 8] && b == [0; 8] {
            return [0.; 4];
        }
        let (u, v) = (p.0 - x as f32, p.1 - y as f32);
        bilinear(a, b, u, v)
    }
}

// Use the same sequence of operations as the portable path so the native
// renderer and WASM produce identical bytes, including semi-transparent edges.
#[cfg(any(test, not(all(target_arch = "x86_64", target_feature = "sse2"))))]
#[inline(always)]
fn scalar(a: [u8; 8], b: [u8; 8], u: f32, v: f32) -> [f32; 4] {
    std::array::from_fn(|k| {
        let row = |r: [u8; 8]| mix(r[k] as f32, r[k + 4] as f32, u);
        mix(row(a), row(b), v)
    })
}
#[cfg(not(all(target_arch = "x86_64", target_feature = "sse2")))]
use scalar as bilinear;

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[inline(always)]
fn bilinear(a: [u8; 8], b: [u8; 8], u: f32, v: f32) -> [f32; 4] {
    use std::arch::x86_64::*;
    // SAFETY: SSE2 is a compile-time target feature here. Both rows have
    // exactly two RGBA pixels and the output has four f32 lanes.
    unsafe {
        let zero = _mm_setzero_si128();
        let lerp = |a, b, t| _mm_add_ps(a, _mm_mul_ps(_mm_sub_ps(b, a), _mm_set1_ps(t)));
        let row = |bytes| {
            let pair = _mm_unpacklo_epi8(_mm_cvtsi64_si128(i64::from_le_bytes(bytes)), zero);
            let left = _mm_cvtepi32_ps(_mm_unpacklo_epi16(pair, zero));
            let right = _mm_cvtepi32_ps(_mm_unpackhi_epi16(pair, zero));
            lerp(left, right, u)
        };
        let mut out = [0.; 4];
        _mm_storeu_ps(out.as_mut_ptr(), lerp(row(a), row(b), v));
        out
    }
}
#[derive(Clone, Copy)]
struct View<'a> {
    #[cfg(target_arch = "x86_64")]
    simd: bool,
    cull: bool,
    body: Option<&'a Body<'a>>,
    threads: usize,
    w: usize,
    h: usize,
    origin: P,
    scale: f32,
}
struct Segment {
    left: bool,
    marks: Vec<Mark>,
    faces: Vec<Face>,
    limits: Vec<[f32; 3]>,
    front: Arc<Image>,
    side: Image,
}
impl Segment {
    fn new(left: bool, front: Arc<Image>, side: Image) -> Self {
        let table = if left {
            include_str!("front-left.txt")
        } else {
            include_str!("points.txt")
        };
        let marks: Vec<_> = table
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
            .map(|s| Mark::parse(s, left))
            .collect();
        let faces = topology(&marks);
        let limits = coverage::limits(&front, &side, &marks, &faces);
        Self {
            left,
            limits,
            faces,
            marks,
            front,
            side,
        }
    }
    #[inline]
    fn visibility(&self, p: P, t: f32) -> f32 {
        let mut f = ease(t);
        if self.left {
            let ear = ease((p.0 - 838.) / 40.) * (1. - ease((p.1 - 410.) / 85.));
            return mix(f, ease((t - 0.1) / 0.5), ear);
        }
        // Each local visibility mask vanishes outside a small range of
        // source rows. Keep the blend order where adjacent masks overlap.
        let x = (p.0 - 764.).abs();
        if p.1 > 300. && p.1 < 455. {
            let ear =
                (1. - ease((p.1 - 409.) / 46.)) * ease((p.1 - 300.) / 60.) * ease((x - 92.) / 32.);
            f = mix(
                f,
                ease((t - 0.1) / 0.45),
                ear * (1. - ease((p.0 - 760.) / 80.)),
            );
        }
        if p.1 > 637. && p.1 < 1083. && p.0 > 857. {
            let arm = ease((p.0 - 857.) / 85.)
                * ease((p.1 - 637.) / 97.)
                * (1. - ease((p.1 - 975.) / 108.));
            f = mix(f, ease((t - 0.52) / 0.48), arm);
        }
        if p.1 > 438. && p.1 < 616. {
            let neck = ease((p.1 - 438.) / 68.)
                * (1. - ease((p.1 - 548.) / 68.))
                * (1. - ease((x - 60.) / 60.));
            f = mix(f, ease((t - 0.17) / 0.47), neck);
        }
        if p.1 < 310. {
            let hair = 1. - ease((p.1 - 230.) / 80.);
            f = mix(f, ease((t - 0.37) / 0.54), hair);
        } else if p.1 > 536. && p.1 < 754. {
            let collar = ease((p.1 - 536.) / 64.)
                * (1. - ease((p.1 - 666.) / 88.))
                * (1. - ease((x - 81.) / 64.));
            f = mix(f, ease((t - 0.37) / 0.54), collar);
        }
        if p.1 > 372. && p.1 < 438. {
            let nose = 1. - ease(((p.0 - 765.) / 39.).powi(2) + ((p.1 - 405.) / 33.).powi(2));
            f = mix(f, ease((t - 0.15) / 0.48), nose);
        }
        f
    }

    fn render(&self, angle: f32, view: View, out: &mut [u8]) {
        let t = angle / 45.;
        let View {
            threads,
            w,
            h,
            origin,
            scale,
            ..
        } = view;
        let posed: Vec<_> = self
            .marks
            .iter()
            .map(|m| {
                let turned = m.pose(t);
                let point = view.body.map_or(turned, |body| body.bind(m.a, turned));
                (point - origin) * scale
            })
            .collect();
        crate::raster::bands(out, w * 4, threads, |top, out| {
            #[cfg(target_arch = "x86_64")]
            if view.simd
                && w >= 8
                && view.body.is_none()
                && t > 0.
                && t < 1.
                && is_x86_feature_detected!("avx2")
            {
                // SAFETY: checked AVX2 support above.
                unsafe { avx::layer(self, &posed, t, view, top, out) };
                return;
            }
            let bottom = (top + out.len() / (w * 4)).min(h);
            for (&[i, j, k], &limits) in self.faces.iter().zip(&self.limits) {
                let [a, b, c] = [i, j, k].map(|v| posed[v]);
                let area = cross(b - a, c - a);
                if area <= 0. {
                    continue;
                }
                let [v0, v1, v2] = [i, j, k].map(|v| self.marks[v]);
                let limits = if !view.cull || view.body.is_some() {
                    [1.; 3]
                } else {
                    limits
                };
                let (minx, maxx) = coverage::bounds([a.0, b.0, c.0], limits);
                let (miny, maxy) = coverage::bounds([a.1, b.1, c.1], limits);
                let maxx = maxx.min(w);
                for y in miny.max(top)..maxy.min(bottom) {
                    for x in minx..maxx {
                        let d = P(x as f32 + 0.5, y as f32 + 0.5) - a;
                        let u = cross(d, c - a) / area;
                        let v = cross(b - a, d) / area;
                        if u < -0.00001 || v < -0.00001 || u + v > 1.00001 {
                            continue;
                        }
                        let p = v0.a + (v1.a - v0.a) * u + (v2.a - v0.a) * v;
                        let q = v0.b + (v1.b - v0.b) * u + (v2.b - v0.b) * v;
                        let idx = ((y - top) * w + x) * 4;
                        let pix = &mut out[idx..idx + 4];
                        // The shirt returns to the front texture at the waist.
                        let color = if t == 0. {
                            self.front.get(p)
                        } else if t == 1. && (view.body.is_none() || p.1 <= Body::CHEST) {
                            self.side.get(q)
                        } else {
                            let l = self.front.get(p);
                            let r = self.side.get(q);
                            if l[3] == 0. && r[3] == 0. {
                                pix.fill(0);
                                continue;
                            }
                            let f = self.visibility(p, t);
                            let f = if view.body.is_some() {
                                f * (1. - Body::weight(p.1))
                            } else {
                                f
                            };
                            std::array::from_fn(|i| mix(l[i], r[i], f))
                        };
                        let alpha = color[3];
                        if alpha >= 255. {
                            pix[0] = (color[0] + 0.5) as u8;
                            pix[1] = (color[1] + 0.5) as u8;
                            pix[2] = (color[2] + 0.5) as u8;
                            pix[3] = 255;
                            continue;
                        }
                        if alpha < 1. {
                            pix.fill(0);
                            continue;
                        }
                        for channel in 0..3 {
                            pix[channel] = (color[channel] * 255. / alpha + 0.5) as u8;
                        }

                        // Suppress double silhouettes at intermediate angles.
                        pix[3] = if alpha < 254. {
                            mix(
                                alpha.round(),
                                255. * ease((alpha.round() - 70.) / 115.),
                                4. * t * (1. - t),
                            ) as u8
                        } else {
                            alpha.round() as u8
                        };
                    }
                }
            }
        });
    }
}

// Retain only the last unanimated layers per session. Avatars can be reloaded
// under the same name, so identify the actual paint set by its front texture.
#[derive(Default)]
pub(crate) struct Cache {
    layer: Mutex<Layer>,
    live: Mutex<keyed::Live>,
    pub(crate) turns: crate::raster::Turns,
}

#[derive(Default)]
struct Layer {
    front: Weak<Image>,
    angles: [f32; 2],
    origin: P,
    scale: f32,
    image: Image,
}

pub(crate) struct Portrait {
    full: Option<full::Full>,
    turns: [Segment; 2],
    lids: [Image; 2],
    lips: Image,
}
impl Portrait {
    pub(crate) fn load(
        a: &Avatar,
        full: bool,
        mut read: impl FnMut(&str) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        ensure!(
            (a.canvas.width, a.canvas.height) == (1530, 2720),
            "Ito canvas"
        );
        let mut image = |name: &str, size| {
            Image::read(&read(name)?, size).with_context(|| format!("portrait image {name}"))
        };
        let front = Arc::new(image("preview.png", (1530, 2720))?);
        Ok(Self {
            full: if full {
                Some(full::Full::new([
                    image("parts/turn_full_right.png", (941, 1672))?,
                    image("parts/turn_full_left.png", (941, 1672))?,
                ]))
            } else {
                None
            },
            turns: [
                Segment::new(
                    false,
                    front.clone(),
                    image("parts/turn_right.png", (1024, 1536))?,
                ),
                Segment::new(true, front, image("parts/turn_left.png", (1774, 887))?),
            ],
            lids: [
                Image::part(a, "eye_closed_left", 83, 39)?,
                Image::part(a, "eye_closed_right", 83, 39)?,
            ],
            lips: Image::part(a, "mouth_open", 88, 61)?,
        })
    }

    fn layer(&self, yaw: f32, view: View, out: &mut [u8]) {
        self.turns[usize::from(yaw < 0.)].render(yaw.abs(), view, out);
    }
    fn draw(&self, head: f32, body: f32, view: View, out: &mut [u8]) {
        let View {
            threads,
            w,
            h,
            origin,
            scale,
            ..
        } = view;
        if head == body {
            self.layer(head, view, out);
        } else {
            // Only the short joint between the chin and collar needs both
            // views. The jaw, cheek and nose always come from the same pose.
            let row = |y: f32| (((y - origin.1) * scale).round() as usize).min(h);
            let start = row(415.);
            let end = row(641.);
            let mut upper = vec![0; w * end * 4];
            self.layer(head, View { h: end, ..view }, &mut upper);
            self.layer(
                body,
                View {
                    h: h - start,
                    origin: origin + P(0., start as f32 / scale),
                    ..view
                },
                &mut out[start * w * 4..],
            );
            out[..start * w * 4].copy_from_slice(&upper[..start * w * 4]);
            let joint = Joint::new(head, body);
            let (delta, outer): (Vec<_>, Vec<_>) = (0..w)
                .map(|x| joint.column(origin.0 + (x as f32 + 0.5) / scale))
                .unzip();
            crate::raster::bands(
                &mut out[start * w * 4..end * w * 4],
                w * 4,
                threads,
                |top, band| {
                    let mut lower = vec![0; w * 4];
                    for (i, line) in band.chunks_exact_mut(w * 4).enumerate() {
                        let y = start + top + i;
                        lower.copy_from_slice(line);
                        let high = &upper[y * w * 4..(y + 1) * w * 4];
                        let wy = origin.1 + (y as f32 + 0.5) / scale;
                        #[cfg(target_arch = "x86_64")]
                        let first = if view.simd && is_x86_feature_detected!("avx2") {
                            // SAFETY: checked AVX2 support above.
                            unsafe { avx::join(high, &lower, line, &delta, &outer, wy, scale) }
                        } else {
                            0
                        };
                        #[cfg(not(target_arch = "x86_64"))]
                        let first = 0;
                        for (x, pixel) in line.chunks_exact_mut(4).enumerate().skip(first) {
                            let (dh, db, t) = Joint::sample(delta[x], outer[x], wy);
                            let a = sample(high, x as f32 + dh * scale);
                            let b = sample(&lower, x as f32 + db * scale);
                            let alpha = mix(a[3], b[3], t);
                            if alpha < 0.5 {
                                pixel.fill(0);
                                continue;
                            }
                            for k in 0..3 {
                                pixel[k] = mix(a[k], b[k], t * b[3] / alpha).round() as u8;
                            }
                            pixel[3] = alpha.round() as u8;
                        }
                    }
                },
            );
        }
        neck::draw(self, head, body, view, out);
    }
}

// The neck edges and the main masses of hair in world coordinates, measured
// just below the jaw. Match the same four guides on both paintings.
struct Joint {
    middle: [f32; 4],
    delta: [f32; 4],
}
fn guides(angle: f32) -> [f32; 4] {
    let front = [560., 710., 823., 965.];
    let key = if angle < 0. {
        [599., 725., 827., 994.]
    } else {
        [531., 713., 818., 911.]
    };
    std::array::from_fn(|i| mix(front[i], key[i], angle.abs() / 45.))
}
impl Joint {
    fn new(head: f32, body: f32) -> Self {
        let a = guides(head);
        let b = guides(body);
        Self {
            middle: std::array::from_fn(|i| mix(a[i], b[i], 0.48)),
            delta: std::array::from_fn(|i| a[i] - b[i]),
        }
    }
    fn column(&self, x: f32) -> (f32, f32) {
        let p = self.middle;
        let i = if x < p[1] {
            0
        } else if x < p[2] {
            1
        } else {
            2
        };
        let dx = mix(
            self.delta[i],
            self.delta[i + 1],
            ease((x - p[i]) / (p[i + 1] - p[i])),
        );
        let outer = ease(((x - 764.).abs() - 73.) / 99.);
        (dx, outer)
    }
    fn sample(dx: f32, outer: f32, y: f32) -> (f32, f32, f32) {
        let f = ease((y - 510. + 28. * outer) / (36. + 48. * outer));
        let a = ease((y - 487. + 72. * outer) / (37. + 65. * outer));
        let b = 1. - ease((y - 527.) / (35. + 79. * outer));
        (dx * 0.48 * a, -dx * 0.52 * b, f)
    }
}
fn sample(line: &[u8], x: f32) -> [f32; 4] {
    if x < 0. || x + 1. >= (line.len() / 4) as f32 {
        return [0.; 4];
    }
    let off = x as usize * 4;
    std::array::from_fn(|k| mix(line[off + k] as f32, line[off + k + 4] as f32, x.fract()))
}

// Work in the same canvas as the articulated avatar. Apply the small secondary
// movements to the assembled portrait so that the eyes, hair and jaw stay together.
impl Portrait {
    pub(crate) fn render(
        &self,
        avatar: &Avatar,
        p: &Params,
        settings: Settings,
        projection: (f64, f64, f64),
        poses: Option<&[crate::deform::Pose]>,
        cache: Option<&Cache>,
    ) -> Vec<u32> {
        let body_mesh = poses.and_then(|poses| Body::new(avatar, poses, p));
        let (scale, tx, ty) = body_mesh
            .as_ref()
            .map_or(projection, |mesh| mesh.projection(projection));
        let painted = self.full.as_ref().zip(body_mesh.as_ref());
        let mut frame = if let Some((full, mesh)) = painted {
            full.render(&self.turns[0].front, mesh, p, projection, settings)
        } else if let Some(poses) = poses {
            let Some(mesh) = &body_mesh else {
                return crate::raster::render(avatar, poses, &[], settings);
            };
            let first_row = (ty + scale * Body::JOIN as f64).floor() as usize;
            let split = mesh.legs(p);
            crate::raster::render_from_row(
                avatar,
                poses,
                &[],
                settings,
                first_row,
                split.as_ref(),
                None,
            )
        } else {
            vec![settings.bg; settings.width * settings.height]
        };
        let head = (p[HEAD_YAW].clamp(-1., 1.) * avatar.tuning.yaw_degrees) as f32;
        let yaw = p[BODY_YAW].clamp(-1., 1.);
        let shoulder = if painted.is_some() {
            yaw
        } else {
            yaw + (1. - yaw.abs()) * 0.14 * p[WALK_TURN]
        };
        let body = (shoulder * crate::constants::MAX_YAW_DEGREES) as f32;
        let scale = scale as f32;
        let width = settings.width;
        let (join, end) = if painted.is_some() {
            (full::JOIN, full::END)
        } else {
            (Body::JOIN, Body::WAIST)
        };
        let height = if body_mesh.is_some() {
            ((ty + end as f64 * scale as f64).ceil() as usize).min(settings.height)
        } else {
            settings.height
        };
        if height == 0 {
            return frame;
        }
        let tilt = (p[HEAD_ROLL] * avatar.tuning.roll_degrees).to_radians() as f32;
        let lean = (p[BODY_ROLL] * crate::constants::BODY_ANGLE).to_radians() as f32;
        let nod = (p[HEAD_PITCH] * avatar.tuning.pitch_degrees)
            .to_radians()
            .sin() as f32
            * 156.;
        let breath = p[BREATH] as f32 - 0.5;
        let sway = (p[SWAY_SIDE] + p[SWAY_BACK] + p[SWAY_FRONT]) as f32 * 2.;
        let arms = [p[ARM_L] as f32, p[ARM_R] as f32];
        let travel = tilt.abs() * 440.
            + lean.abs() * 1060.
            + nod.abs()
            + breath.abs() * 8.
            + sway.abs()
            + arms[0].abs().max(arms[1].abs()) * 36.;
        // Include a guard band for motion and sampling when the camera is panned.
        // Round it up so that breathing alone keeps the cached layer valid.
        let pad = ((travel * scale).ceil().min(256.) as usize + 2).next_multiple_of(16);
        let w = width + 2 * pad;
        let h = height + 2 * pad;
        let origin = P(
            (-tx as f32 - pad as f32) / scale,
            (-ty as f32 - pad as f32) / scale,
        );
        let view = View {
            // Only the legacy front mesh needs the lower vertices pulled
            // back to the front painting. The new panels have both side views.
            body: body_mesh.as_ref().filter(|_| painted.is_none()),
            #[cfg(target_arch = "x86_64")]
            simd: settings.simd,
            cull: settings.cull,
            threads: settings.threads,
            scale,
            origin,
            w,
            h,
        };
        // A v1 wide shot binds shoulders to the current walking mesh.
        // In other views we may reuse the painting before facial animation.
        let mut local = Layer::default();
        let mut cached = cache
            .filter(|_| view.body.is_none())
            .map(|cache| cache.layer.lock().unwrap());
        let keep = cached.is_some();
        let layer = cached.as_deref_mut().unwrap_or(&mut local);
        let front = Arc::downgrade(&self.turns[0].front);
        let image = &mut layer.image;
        if !layer.front.ptr_eq(&front)
            || layer.angles != [head, body]
            || layer.origin != origin
            || layer.scale != scale
            || (image.w, image.h) != (w, h)
        {
            image.w = w;
            image.h = h;
            image.data.clear();
            image.data.resize(4 * w * h, 0);
            self.draw(head, body, view, &mut image.data);
            layer.front = front;
            layer.angles = [head, body];
            layer.origin = origin;
            layer.scale = scale;
        }
        let original = self.animate(head, p, view, &mut image.data);
        let columns = motion::columns(width, pad, origin.0, scale, breath, arms);
        crate::raster::bands(
            &mut frame[..width * height],
            width,
            settings.threads,
            |top, band| {
                for (i, line) in band.chunks_exact_mut(width).enumerate() {
                    let row = i + top;
                    let y = origin.1 + ((row + pad) as f32 + 0.5) / scale;
                    // The posed vertices already include arm swing and lean.
                    let free = if view.body.is_some() {
                        1. - Body::weight(y)
                    } else {
                        1.
                    };
                    let fade = if body_mesh.is_some() {
                        (256. * ease((y - join) / (end - join))).round() as u32
                    } else {
                        0
                    };
                    let face = 1. - ease((y - 431.) / 190.);
                    let chest = ease((y - 510.) / 160.);
                    let shift = (lean * (y - 1120.) + tilt * face * (y - 503.)
                        - sway * ease((y - 260.) / 420.))
                        * scale;
                    let rise = (breath * 3. + nod * face) * scale;
                    let slope = lean + tilt * face;
                    let swing = ease((y - 650.) / 530.) * scale * 36.;
                    motion::Row {
                        v: (row + pad) as f32,
                        shift,
                        rise,
                        slope,
                        chest,
                        swing,
                        free,
                        fade,
                        bg: settings.bg,
                    }
                    .paint(image, &columns, line, settings.simd);
                }
            },
        );
        // The expression pass already saves its source rows. Restore just
        // those rows instead of allocating a second copy of the whole image.
        if keep && let Some((start, original)) = original {
            image.data[start..start + original.data.len()].copy_from_slice(&original.data);
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_interpolation_matches_portable_path() {
        let rows = [
            [0; 8],
            [255; 8],
            [1, 44, 255, 0, 223, 151, 234, 255],
            [34, 244, 133, 99, 3, 1, 19, 110],
        ];
        for a in rows {
            for b in rows {
                for i in 0..=37 {
                    let u = i as f32 / 37.;
                    let v = 1. - u * u;
                    assert_eq!(bilinear(a, b, u, v), scalar(a, b, u, v));
                }
            }
        }
    }
}
