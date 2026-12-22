use crate::{
    avatar::{Avatar, Level, Mesh, Part, Point},
    deform::Pose,
};
use serde::{Deserialize, Serialize};
use std::{
    ops::Range,
    sync::{Arc, Mutex, Weak},
};
pub const BG: u32 = 0xff261e1c;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ViewPreset {
    Full,
    Portrait,
    Face,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<ViewPreset>,
    /// Enable wide turns and, where available, painted three-quarter views.
    pub painted: bool,
    pub zoom: f64,
    pub pan_x: f64,
    pub pan_y: f64,
}
impl Default for View {
    fn default() -> Self {
        Self {
            preset: None,
            painted: true,
            zoom: 1.,
            pan_x: 0.,
            pan_y: 0.,
        }
    }
}
impl View {
    pub fn portrait() -> Self {
        Self {
            preset: Some(ViewPreset::Portrait),
            ..Self::default()
        }
    }

    pub fn for_avatar(a: &Avatar) -> Self {
        let Some(c) = &a.content else {
            return Self::default();
        };
        let top = c.top / a.canvas.height as f64;
        let bottom = c.bottom / a.canvas.height as f64;
        let zoom = (if c.cut { 1.06 } else { 0.96 } - 0.04) / (bottom - top);
        Self {
            preset: None,
            painted: true,
            zoom,
            pan_x: 0.,
            pan_y: 1. - zoom - 2. * (0.04 - zoom * top),
        }
    }

    /// Resolve the crop in source coordinates at the requested aspect ratio.
    /// Manual zoom stays centered on the crop, and pan uses output coordinates.
    pub fn projection(self, a: &Avatar, w: f64, h: f64) -> (f64, f64, f64) {
        let cw = a.canvas.width as f64;
        let ch = a.canvas.height as f64;
        let fit = (w / cw).min(h / ch);
        let (scale, cx, cy) = match self.preset {
            None => (fit, cw / 2., ch / 2.),
            Some(ViewPreset::Full) => {
                let full = Self::for_avatar(a);
                let scale = fit * full.zoom;
                (scale, cw / 2., ch / 2. + h * full.pan_y / (2. * scale))
            }
            Some(preset) => {
                let l = &a.landmarks;
                let f = l.face_width;
                let [x, y] = l.head_center;
                let top = a
                    .content
                    .as_ref()
                    .map_or(y - f, |c| c.top)
                    .clamp(y - 1.5 * f, y - 0.85 * f)
                    - 0.16 * f;
                // Include shoulders for a close-up and the chest for a portrait.
                let (below_chin, min_width) = if preset == ViewPreset::Face {
                    (0.70, 1.60)
                } else {
                    (2.15, 2.45)
                };
                let bottom = l.chin[1] + below_chin * f;
                let height = (bottom - top).max(f);
                ((h / height).min(w / (min_width * f)), x, top + height / 2.)
            }
        };
        let scale = scale * self.zoom;
        let tx = w * (1. + self.pan_x) * 0.5 - scale * cx;
        let ty = h * (1. - self.pan_y) * 0.5 - scale * cy;
        (scale, tx, ty)
    }
}
#[derive(Clone, Copy)]
pub struct Settings {
    pub width: usize,
    pub height: usize,
    pub threads: usize,
    pub simd: bool,
    pub cull: bool,
    pub error: f32,
    pub view: View,
    pub bg: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            width: 648,
            height: 864,
            threads: 1,
            simd: true,
            cull: true,
            error: 0.25,
            view: View::default(),
            bg: BG,
        }
    }
}

#[derive(Copy, Clone)]
struct Vertex {
    x: f32,
    y: f32,
    u: f32,
    v: f32,
}
#[derive(Copy, Clone)]
struct Bounds {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
impl Bounds {
    fn intersect(self, o: Self) -> Self {
        Self {
            l: self.l.max(o.l),
            t: self.t.max(o.t),
            r: self.r.min(o.r),
            b: self.b.min(o.b),
        }
    }
    fn empty(self) -> bool {
        self.l >= self.r || self.t >= self.b
    }
}
fn first(x: f32) -> i32 {
    (x - 0.5).ceil() as i32
}
/// Replace the rows below a shared edge with independent grids. Each vertex
/// carries a posed canvas point and its original grid index for UV lookup.
pub(crate) struct Split<'a> {
    pub part: &'a Part,
    pub row: usize,
    pub columns: usize,
    pub patches: [Vec<(Point, usize)>; 2],
}

struct Surface<'a> {
    extra: Vec<[Vertex; 3]>,
    vertices: Vec<Vertex>,
    mesh: Mesh,
    level: Texture<'a>,
    opacity: u32,
    bounds: Bounds,
    step: (usize, usize),
    rows: Vec<(i32, i32)>,
}
/// A mip level from the avatar, or a blend shared with the session's cache.
enum Texture<'a> {
    Artwork(&'a Level),
    Turned(Arc<Level>),
}
impl std::ops::Deref for Texture<'_> {
    type Target = Level;
    fn deref(&self) -> &Level {
        match self {
            Self::Artwork(level) => level,
            Self::Turned(level) => level,
        }
    }
}

/// Head and body angles for painted layers, with optional storage for reuse.
#[derive(Clone, Copy)]
pub(crate) struct Turn<'a> {
    pub params: &'a crate::params::Params,
    pub cache: Option<&'a Turns>,
}

/// The last blend of each painted layer. A steady body keeps its texture
/// between frames, and a moving one reuses the allocation.
#[derive(Default)]
pub(crate) struct Turns(Mutex<Vec<Turned>>);
struct Turned {
    source: Weak<[Vec<Level>; 2]>,
    // Mip level, right side, blend weight.
    key: (usize, bool, u32),
    rows: Range<usize>,
    level: Arc<Level>,
}

// Blend only the selected mip level and only for layers with side artwork.
// The remaining rows are unspecified, so callers pass every row they sample.
fn turned_level<'a>(
    part: &'a Part,
    index: usize,
    yaw: f64,
    rows: Range<usize>,
    cache: Option<&Turns>,
) -> Texture<'a> {
    let front = &part.levels[index];
    let Some(turns) = &part.turns else {
        return Texture::Artwork(front);
    };
    let amount = yaw.abs().clamp(0., 1.);
    let weight = (256. * amount * amount * (3. - 2. * amount)).round() as u32;
    if weight == 0 || rows.is_empty() {
        return Texture::Artwork(front);
    }
    let right = yaw > 0.;
    let side = &turns[usize::from(right)][index];
    if weight == 256 {
        return Texture::Artwork(side);
    }
    let key = (index, right, weight);
    // Breathing moves the crop by a few rows. Leave some margin around it.
    let mut rows = rows.start / 32 * 32..rows.end.next_multiple_of(32).min(front.height + 1);
    let source = Arc::downgrade(turns);
    let mut cached = cache.map(|cache| cache.0.lock().unwrap());
    let mut previous = None;
    if let Some(entries) = cached.as_deref_mut() {
        entries.retain(|entry| entry.source.strong_count() > 0);
        if let Some(i) = entries.iter().position(|e| e.source.ptr_eq(&source)) {
            let entry = &entries[i];
            if entry.key == key {
                if entry.rows.start <= rows.start && rows.end <= entry.rows.end {
                    return Texture::Turned(entry.level.clone());
                }
                rows = rows.start.min(entry.rows.start)..rows.end.max(entry.rows.end);
            }
            previous = Arc::try_unwrap(entries.swap_remove(i).level).ok();
        }
    }
    let mut level = previous
        .filter(|level| (level.width, level.height) == (front.width, front.height))
        .unwrap_or_else(|| Level {
            width: front.width,
            height: front.height,
            pixels: vec![0; front.pixels.len()],
            occupied: Vec::new(),
        });
    level.occupied.clear();
    level.occupied.extend(
        front
            .occupied
            .iter()
            .zip(&side.occupied)
            .map(|(a, b)| a | b),
    );
    let stride = front.width + 1;
    let range = rows.start * stride..rows.end * stride;
    blend(
        &front.pixels[range.clone()],
        &side.pixels[range.clone()],
        &mut level.pixels[range],
        weight,
    );
    if let Some(legs) = &part.joined {
        // A turned toe extends beyond the frontal outline. Interpolate each
        // shoe in its own half of the walking mesh before the stride is applied.
        let r = part.rect;
        let at = |u: f64, n: usize| (u.clamp(0., 1.) * n as f64).round() as usize;
        let split = at((legs.split - r.x) / r.w, front.width);
        let top = at((legs.start - r.y) / r.h, front.height);
        for y in top.max(rows.start)..front.height.min(rows.end) {
            for half in [0..split, split..front.width] {
                let range = (y * stride + half.start)..(y * stride + half.end);
                turn_shoe_row(
                    &front.pixels[range.clone()],
                    &side.pixels[range.clone()],
                    &mut level.pixels[range],
                    weight,
                );
            }
        }
    }
    let level = Arc::new(level);
    if let Some(entries) = cached.as_deref_mut() {
        entries.push(Turned {
            source,
            key,
            rows,
            level: level.clone(),
        });
    }
    Texture::Turned(level)
}

// Premultiplied RGBA keeps partially transparent outlines free of dark seams.
#[inline(always)]
fn blend_pixels(front: &[u32], side: &[u32], dst: &mut [u32], weight: u32) {
    let pair =
        |a: u32, b: u32| (((a & RB) * (256 - weight) + (b & RB) * weight + 0x800080) >> 8) & RB;
    for ((dst, &a), &b) in dst.iter_mut().zip(front).zip(side) {
        *dst = pair(a, b) | (pair(a >> 8, b >> 8) << 8);
    }
}
fn blend(front: &[u32], side: &[u32], dst: &mut [u32], weight: u32) {
    #[cfg(target_arch = "x86_64")]
    {
        // The same integer operations, vectorized by the compiler.
        #[target_feature(enable = "avx2")]
        fn wide(front: &[u32], side: &[u32], dst: &mut [u32], weight: u32) {
            blend_pixels(front, side, dst, weight);
        }
        if is_x86_feature_detected!("avx2") {
            // SAFETY: checked AVX2 support above.
            return unsafe { wide(front, side, dst, weight) };
        }
    }
    blend_pixels(front, side, dst, weight);
}

// Match the two silhouettes at this height. A plain opacity blend would
// show two translucent outlines as the toe swings across the row.
fn turn_shoe_row(front: &[u32], side: &[u32], dst: &mut [u32], weight: u32) {
    fn extent(row: &[u32]) -> Option<(f32, f32)> {
        let solid = |p: &u32| p >> 24 >= 64;
        Some((
            row.iter().position(solid)? as f32,
            (row.iter().rposition(solid)? + 1) as f32,
        ))
    }
    let (Some(a), Some(b)) = (extent(front), extent(side)) else {
        return;
    };
    if a == b {
        return;
    }
    let lerp = |x: f32, y: f32| x + (y - x) * weight as f32 / 256.;
    let left = lerp(a.0, b.0);
    let width = lerp(a.1, b.1) - left;
    let sample = |row: &[u32], (l, r): (f32, f32), t: f32| {
        let x = (l + t * (r - l) - 0.5) * 256.;
        let i = (x.floor() as i32) >> 8;
        let get = |j: i32| row.get(j as usize).copied().unwrap_or(0);
        mix(get(i), get(i + 1), (x.floor() as i32 & 255) as u32)
    };
    for (i, pixel) in dst.iter_mut().enumerate() {
        let t = (i as f32 + 0.5 - left) / width;
        *pixel = mix(sample(front, a, t), sample(side, b, t), weight);
    }
}

#[test]
fn turning_shoes_move_the_outline_without_a_double_exposure() {
    let front = [0, !0, !0, !0, 0, 0, 0, 0];
    let side = [0, 0, 0, 0, 0, !0, !0, !0];
    let mut row = [0; 8];
    turn_shoe_row(&front, &side, &mut row, 128);
    assert_eq!(row, [0, 0, 0, !0, !0, !0, 0, 0]);
}

fn prepare<'a>(
    p: &'a Part,
    pose: &Pose,
    (scale, tx, ty): (f64, f64, f64),
    settings: Settings,
    split: Option<&Split>,
    // Horizontal angle, visible screen rows and storage for blended artwork.
    (yaw, screen, cache): (f64, Range<i32>, Option<&Turns>),
) -> Surface<'a> {
    let base = &p.levels[0];
    let density =
        (base.width as f64 / (p.rect.w * scale)).max(base.height as f64 / (p.rect.h * scale));
    let index = (density.log2().round() as usize).min(p.levels.len() - 1);
    // Side artwork has the same dimensions at every level.
    let (width, height) = (p.levels[index].width, p.levels[index].height);
    // Validate before entering the AVX2 loop, including for programmatically
    // constructed textures. This also bounds gather indices to signed i32.
    assert!((1..=32768).contains(&width) && (1..=32768).contains(&height));
    let mut bounds = Bounds {
        l: i32::MAX,
        r: i32::MIN,
        t: i32::MAX,
        b: i32::MIN,
    };
    let mut vertex = |[x, y]: Point, [u, v]: [f32; 2]| {
        let x = (x * scale + tx) as f32;
        let y = (y * scale + ty) as f32;
        bounds.l = bounds.l.min(first(x));
        bounds.r = bounds.r.max(first(x));
        bounds.t = bounds.t.min(first(y));
        bounds.b = bounds.b.max(first(y));
        Vertex {
            x,
            y,
            u: u * width as f32 - 0.5,
            v: v * height as f32 - 0.5,
        }
    };
    let mut mesh = p.mesh;
    let split = split.filter(|split| std::ptr::eq(split.part, p));
    if let Some(split) = split {
        mesh.rows = split.row;
    }
    let vertices: Vec<_> = pose
        .vertices
        .iter()
        .zip(&p.uv)
        .take((mesh.rows + 1) * (mesh.cols + 1))
        .map(|(&pos, &uv)| vertex(pos, uv))
        .collect();
    let rows: Vec<_> = vertices
        .chunks_exact(p.mesh.cols + 1)
        .map(|row| {
            row.iter().fold((i32::MAX, i32::MIN), |(lo, hi), v| {
                (lo.min(first(v.y)), hi.max(first(v.y)))
            })
        })
        .collect();
    let mut step = choose_step(&vertices, mesh, settings.error);
    let sampled = if split.is_some() {
        0..height + 1
    } else {
        // Texture rows are parallel to the mesh rows. Use the same test as
        // Band::draw, and include the lower neighbour for interpolation.
        let row = |j: usize| {
            vertices[j * (mesh.cols + 1)]
                .v
                .clamp(0., (height - 1) as f32)
        };
        (0..mesh.rows)
            .step_by(step.1)
            .map(|y| (y, (y + step.1).min(mesh.rows)))
            .filter(|&(y, b)| {
                rows[y].1.max(rows[b].1) > screen.start && rows[y].0.min(rows[b].0) < screen.end
            })
            .map(|(y, b)| row(y) as usize..row(b) as usize + 2)
            .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
            .unwrap_or(0..0)
    };
    let level = turned_level(p, index, yaw, sampled, cache);
    assert_eq!(level.pixels.len(), (width + 1) * (height + 1));
    let mut extra = Vec::new();
    if let Some(split) = split {
        let stride = split.columns + 1;
        for patch in &split.patches {
            let points: Vec<_> = patch.iter().map(|&(pos, i)| vertex(pos, p.uv[i])).collect();
            for (row, rows) in points.windows(2 * stride).step_by(stride).enumerate() {
                for j in 0..split.columns {
                    let i = patch[row * stride + j].1;
                    // Unlike vertices, the occupancy grid has no end column.
                    let cell = i - i / (mesh.cols + 1);
                    if settings.cull && !level.occupied[cell] {
                        continue;
                    }
                    let (a, b, c, d) =
                        (rows[j], rows[j + 1], rows[j + stride], rows[j + stride + 1]);
                    extra.extend([[a, c, b], [b, c, d]]);
                }
            }
        }
    }
    if !extra.is_empty() {
        step = (1, 1);
    }
    Surface {
        extra,
        vertices,
        level,
        mesh,
        opacity: (pose.opacity * 256.).round() as u32,
        bounds,
        step,
        rows,
    }
}

const RB: u32 = 0x00ff00ff;
#[inline(always)]
pub(crate) fn mix(a: u32, b: u32, k: u32) -> u32 {
    let pair = |a, b| (((a & RB) * (256 - k) + (b & RB) * k) >> 8) & RB;
    pair(a, b) | (pair(a >> 8, b >> 8) << 8)
}
#[inline(always)]
pub(crate) fn over(src: u32, dst: u32) -> u32 {
    let inv = 255 - (src >> 24);
    if inv == 0 {
        return src;
    }
    let pair = |v| {
        let t = (v & RB) * inv + 0x00800080;
        ((t + ((t >> 8) & RB)) >> 8) & RB
    };
    src + pair(dst) + (pair(dst >> 8) << 8)
}
#[derive(Clone, Copy)]
struct Axis {
    base: f32,
    dx: f32,
    dy: f32,
    inc: i64,
    lo: i64,
    hi: i64,
}
impl Axis {
    fn start(self, x: f32, y: f32) -> i64 {
        ((self.base + self.dx * x + self.dy * y) * 65536.) as i64
    }
}
struct Span<'a> {
    level: &'a Level,
    u: Axis,
    v: Axis,
    k: u32,
}
impl Span<'_> {
    #[inline(always)]
    fn sample(&self, u: i64, v: i64) -> u32 {
        let u = u.clamp(self.u.lo, self.u.hi) as usize;
        let v = v.clamp(self.v.lo, self.v.hi) as usize;
        let w = self.level.width + 1;
        let i = (v >> 16) * w + (u >> 16);
        let p = &self.level.pixels;
        let (a, b, c, d) = (p[i], p[i + 1], p[i + w], p[i + w + 1]);
        if a | b | c | d == 0 {
            return 0;
        }
        let fx = ((u >> 8) & 255) as u32;
        mix(mix(a, b, fx), mix(c, d, fx), ((v >> 8) & 255) as u32)
    }
}
#[derive(PartialEq, Clone, Copy)]
enum Pass {
    Paint,
    Mask,
    Clipped,
}
struct Band<'a> {
    rgba: &'a mut [u32],
    stencil: Vec<u8>,
    top: i32,
    generation: u8,
    settings: Settings,
}
impl Band<'_> {
    fn triangle(&mut self, verts: [Vertex; 3], surface: &Surface, clip: Bounds, pass: Pass) {
        let [a, b, c] = verts;
        let start = first(a.y.min(b.y).min(c.y)).max(clip.t);
        let end = first(a.y.max(b.y).max(c.y)).min(clip.b);
        if start >= end {
            return;
        }
        let (x1, y1, x2, y2) = (b.x - a.x, b.y - a.y, c.x - a.x, c.y - a.y);
        let det = x1 * y2 - x2 * y1;
        if det.abs() < 1e-6 {
            return;
        }
        let axis = |p: f32, q: f32, r: f32, n: usize| {
            let dx = ((q - p) * y2 - (r - p) * y1) / det;
            let dy = ((r - p) * x1 - (q - p) * x2) / det;
            let fixed = |x: f32| ((x * 65536.) as i64).clamp(0, ((n - 1) << 16) as i64);
            Axis {
                base: p,
                dx,
                dy,
                inc: (dx * 65536.) as i64,
                lo: fixed(p.min(q).min(r)),
                hi: fixed(p.max(q).max(r)),
            }
        };
        let span = Span {
            level: &surface.level,
            u: axis(a.u, b.u, c.u, surface.level.width),
            v: axis(a.v, b.v, c.v, surface.level.height),
            k: surface.opacity,
        };
        let edges = [(a, b), (b, c), (c, a)].map(|(a, b)| {
            let (l, h) = if (a.y, a.x) < (b.y, b.x) {
                (a, b)
            } else {
                (b, a)
            };
            (
                l.x,
                l.y,
                h.y,
                if l.y == h.y {
                    0.
                } else {
                    (h.x - l.x) / (h.y - l.y)
                },
            )
        });
        for row in start..end {
            let yc = row as f32 + 0.5;
            let (mut xl, mut xr) = (f32::INFINITY, f32::NEG_INFINITY);
            for (x, y, max_y, slope) in edges {
                if y <= yc && yc < max_y {
                    let x = x + (yc - y) * slope;
                    xl = xl.min(x);
                    xr = xr.max(x)
                }
            }
            let left = first(xl).max(clip.l);
            let right = first(xr).min(clip.r);
            if right <= left {
                continue;
            }
            let x = left as f32 + 0.5 - a.x;
            let mut u = span.u.start(x, yc - a.y);
            let mut v = span.v.start(x, yc - a.y);
            let offset = (row - self.top) as usize * self.settings.width + left as usize;
            let count = (right - left) as usize;
            let dst = &mut self.rgba[offset..offset + count];
            let mask = &mut self.stencil[offset..offset + count];
            #[cfg(target_arch = "x86_64")]
            let done = if count >= 8
                && pass == Pass::Paint
                && self.settings.simd
                && is_x86_feature_detected!("avx2")
            {
                // SAFETY: runtime feature check. The vector loop bounds both coordinates and writes.
                unsafe { span.vector(dst, u, v) }
            } else {
                0
            };
            #[cfg(not(target_arch = "x86_64"))]
            let done = 0;
            u = u.saturating_add(span.u.inc.saturating_mul(done as i64));
            v = v.saturating_add(span.v.inc.saturating_mul(done as i64));
            for i in done..count {
                if pass != Pass::Clipped || mask[i] == self.generation {
                    let mut src = span.sample(u, v);
                    if pass == Pass::Mask {
                        if src >> 24 >= 128 {
                            mask[i] = self.generation
                        }
                    } else if src >> 24 != 0 {
                        if span.k != 256 {
                            src = mix(0, src, span.k)
                        }
                        dst[i] = over(src, dst[i]);
                    }
                }
                u = u.saturating_add(span.u.inc);
                v = v.saturating_add(span.v.inc);
            }
        }
    }
    fn draw(&mut self, s: &Surface, clip: Bounds, pass: Pass) {
        let clip = clip.intersect(s.bounds);
        if clip.empty() {
            return;
        }
        let Mesh { cols, rows } = s.mesh;
        let (dx, dy) = s.step;
        let at = |x, y| s.vertices[y * (cols + 1) + x];
        for y in (0..rows).step_by(dy) {
            let b = (y + dy).min(rows);
            if s.rows[y].1.max(s.rows[b].1) <= clip.t || s.rows[y].0.min(s.rows[b].0) >= clip.b {
                continue;
            }
            for x in (0..cols).step_by(dx) {
                let r = (x + dx).min(cols);
                if self.settings.cull
                    && !(y..b).any(|j| s.level.occupied[j * cols + x..j * cols + r].contains(&true))
                {
                    continue;
                }
                let (tl, tr, bl, br) = (at(x, y), at(r, y), at(x, b), at(r, b));
                self.triangle([tl, bl, tr], s, clip, pass);
                self.triangle([tr, bl, br], s, clip, pass);
            }
        }
        for &triangle in &s.extra {
            self.triangle(triangle, s, clip, pass);
        }
    }
    fn run(&mut self, surfaces: &[Surface], a: &Avatar, poses: &[Pose], visible: &[bool]) {
        let w = self.settings.width;
        let screen = Bounds {
            l: 0,
            t: self.top,
            r: w as i32,
            b: self.top + (self.rgba.len() / w) as i32,
        };
        let shown = |i: usize| visible.get(i).copied().unwrap_or(a.parts[i].visible);
        for (i, s) in surfaces.iter().enumerate() {
            if !shown(i) || poses[i].opacity < 1. / 255. {
                continue;
            }
            let clip = screen.intersect(s.bounds);
            if clip.empty() {
                continue;
            }
            if let Some(j) = a.parts[i].clip {
                if !shown(j) {
                    continue;
                }
                if self.generation == 255 {
                    self.stencil.fill(0);
                    self.generation = 0
                }
                self.generation += 1;
                self.draw(&surfaces[j], clip, Pass::Mask);
                self.draw(s, clip, Pass::Clipped);
            } else {
                self.draw(s, clip, Pass::Paint)
            }
        }
    }
}
/// Use the walking mesh below the painted chest in wide shots.
/// Decide from the resting crop so starting a stride cannot change artwork.
pub fn render_animated(
    a: &Avatar,
    params: &crate::params::Params,
    poses: &[Pose],
    visible: &[bool],
    settings: Settings,
) -> Vec<u32> {
    render_with_cache(a, params, poses, visible, settings, None)
}

pub(crate) fn render_with_cache(
    a: &Avatar,
    params: &crate::params::Params,
    poses: &[Pose],
    visible: &[bool],
    settings: Settings,
    cache: Option<&crate::portrait::Cache>,
) -> Vec<u32> {
    let view = settings.view;
    let painted = view.painted && visible.iter().zip(&a.parts).all(|(&v, p)| v == p.visible);
    if let Some(head) = &a.keyed
        && painted
        && params[crate::params::HEAD_YAW] != 0.
    {
        return head.render(a, params, poses, settings, cache);
    }
    if let Some(rig) = &a.portrait
        && painted
        && view.preset.is_some()
    {
        let height = settings.height as f64;
        let (scale, tx, ty) = view.projection(a, settings.width as f64, height);
        const BOTTOM: f64 = 1240.;
        if view.preset != Some(ViewPreset::Full) && (height - ty) / scale <= BOTTOM {
            let projection = if let Some(stride) = crate::stride::Stride::new(a, params) {
                let (k, [dx, dy]) = stride.upper_motion();
                // Follow the face instead of the hips as the character recedes.
                // Keep the bottom edge of the painted blouse outside the frame.
                let [cx, cy] = a.landmarks.head_center;
                let follow = if view.preset == Some(ViewPreset::Face) {
                    0.55
                } else {
                    1.
                };
                let x = tx + scale * (cx * (1. - k) + dx * k * follow);
                let y = ty + scale * (cy * (1. - k) + dy * k * follow);
                (scale * k, x, y.max(height - scale * k * BOTTOM))
            } else {
                (scale, tx, ty)
            };
            return rig.render(a, params, settings, projection, None, cache);
        }
        return rig.render(a, params, settings, (scale, tx, ty), Some(poses), cache);
    }
    let turn = Turn {
        params,
        cache: cache.map(|cache| &cache.turns),
    };
    render_from_row(a, poses, visible, settings, 0, None, Some(turn))
}

pub fn render(a: &Avatar, poses: &[Pose], visible: &[bool], settings: Settings) -> Vec<u32> {
    render_from_row(a, poses, visible, settings, 0, None, None)
}

/// Leave rows covered by the painted upper body clear, preserving the full projection.
pub(crate) fn render_from_row(
    a: &Avatar,
    poses: &[Pose],
    visible: &[bool],
    settings: Settings,
    first_row: usize,
    split: Option<&Split>,
    turn: Option<Turn>,
) -> Vec<u32> {
    let Settings {
        width, height, bg, ..
    } = settings;
    let mut frame = vec![bg; width * height];
    if first_row < height {
        let rows = &mut frame[first_row * width..];
        draw_rows(a, poses, visible, settings, (first_row, rows), split, turn);
    }
    frame
}

/// Draw over whole rows of a frame, starting at the given row.
pub(crate) fn draw_rows(
    a: &Avatar,
    poses: &[Pose],
    visible: &[bool],
    settings: Settings,
    (first_row, frame): (usize, &mut [u32]),
    split: Option<&Split>,
    turn: Option<Turn>,
) {
    let Settings {
        width,
        height,
        view,
        ..
    } = settings;
    let screen = first_row as i32..(first_row + frame.len() / width) as i32;
    let w = width as f64;
    let h = height as f64;
    let (scale, tx, ty) = view.projection(a, w, h);
    let surfaces: Vec<_> = a
        .parts
        .iter()
        .zip(poses)
        .enumerate()
        .map(|(i, (p, q))| {
            let yaw = match turn.map(|turn| turn.params) {
                Some(values) if view.painted && p.turns.is_some() => {
                    if p.role == crate::avatar::Role::Head {
                        values[crate::params::HEAD_YAW] * a.tuning.yaw_degrees
                            / crate::constants::MAX_YAW_DEGREES
                    } else {
                        values[crate::params::BODY_YAW]
                    }
                }
                _ => 0.,
            };
            let screen = if visible.get(i).copied().unwrap_or(p.visible) {
                screen.clone()
            } else {
                0..0
            };
            let turn = (yaw, screen, turn.and_then(|turn| turn.cache));
            prepare(p, q, (scale, tx, ty), settings, split, turn)
        })
        .collect();
    let draw = |top, rgba: &mut [u32]| {
        Band {
            top,
            stencil: vec![0; rgba.len()],
            rgba,
            generation: 0,
            settings,
        }
        .run(&surfaces, a, poses, visible);
    };
    bands(frame, width, settings.threads, |top, pixels| {
        draw((first_row + top) as i32, pixels)
    });
}

/// Split independent rows without changing the sampling coordinates.
pub(crate) fn bands<T: Send>(
    frame: &mut [T],
    stride: usize,
    threads: usize,
    draw: impl Fn(usize, &mut [T]) + Sync,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (stride, threads);
        draw(0, frame);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if threads <= 1 {
        draw(0, frame)
    } else {
        use rayon::prelude::*;
        use std::sync::OnceLock;
        static POOLS: [OnceLock<Option<rayon::ThreadPool>>; 32] = [const { OnceLock::new() }; 32];
        let n = threads.min(32);
        let lines = (frame.len() / stride).div_ceil(n * 6).max(8);
        let pool = POOLS[n - 1]
            .get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(n).build().ok());
        if let Some(pool) = pool {
            pool.install(|| {
                frame
                    .par_chunks_mut(lines * stride)
                    .enumerate()
                    .for_each(|(i, b)| draw(lines * i, b))
            });
        } else {
            draw(0, frame)
        }
    }
}

#[cfg(target_arch = "x86_64")]
impl Span<'_> {
    #[target_feature(enable = "avx2")]
    unsafe fn vector(&self, dst: &mut [u32], u: i64, v: i64) -> usize {
        use std::arch::x86_64::*;
        let n = dst.len() / 8 * 8;
        // For very steep triangles, use the wider scalar accumulator.
        for (start, inc) in [(u, self.u.inc), (v, self.v.inc)] {
            if i32::try_from(start).is_err()
                || i32::try_from(start.saturating_add(inc.saturating_mul(n as i64))).is_err()
            {
                return 0;
            }
        }
        let splat = _mm256_set1_epi32;
        let lanes = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
        let mask = splat(RB as i32);
        let dup = |x| _mm256_or_si256(x, _mm256_slli_epi32::<16>(x));
        let mix = |a, b, k| {
            let k = dup(k);
            let pair = |a, b| {
                let a = _mm256_and_si256(a, mask);
                let b = _mm256_and_si256(b, mask);
                _mm256_srli_epi16::<8>(_mm256_add_epi16(
                    _mm256_slli_epi16::<8>(a),
                    _mm256_mullo_epi16(_mm256_sub_epi16(b, a), k),
                ))
            };
            _mm256_or_si256(
                pair(a, b),
                _mm256_slli_epi16::<8>(pair(_mm256_srli_epi16::<8>(a), _mm256_srli_epi16::<8>(b))),
            )
        };
        let coord = |axis: Axis, start: i64| {
            _mm256_add_epi32(
                splat(start as i32),
                _mm256_mullo_epi32(lanes, splat(axis.inc as i32)),
            )
        };
        let mut us = coord(self.u, u);
        let mut vs = coord(self.v, v);
        let clamp = |a: Axis, x| {
            _mm256_min_epi32(splat(a.hi as i32), _mm256_max_epi32(splat(a.lo as i32), x))
        };
        let stride = splat((self.level.width + 1) as i32);
        let weight = |x| _mm256_and_si256(_mm256_srli_epi32::<8>(x), splat(255));
        for chunk in dst.chunks_exact_mut(8) {
            let x = clamp(self.u, us);
            let y = clamp(self.v, vs);
            us = _mm256_add_epi32(us, splat((self.u.inc as i32).wrapping_mul(8)));
            vs = _mm256_add_epi32(vs, splat((self.v.inc as i32).wrapping_mul(8)));
            let index = _mm256_add_epi32(
                _mm256_srli_epi32::<16>(x),
                _mm256_mullo_epi32(_mm256_srli_epi32::<16>(y), stride),
            );
            // Coordinates are clamped to [0,n-1]. Each mip has a replicated right column
            // and bottom row, so even the last gather is within the allocation.
            let fetch = |idx| unsafe {
                _mm256_i32gather_epi32::<4>(self.level.pixels.as_ptr().cast(), idx)
            };
            let row = |i| mix(fetch(i), fetch(_mm256_add_epi32(i, splat(1))), weight(x));
            let mut src = mix(row(index), row(_mm256_add_epi32(index, stride)), weight(y));
            if self.k != 256 {
                src = mix(splat(0), src, splat(self.k as i32))
            }
            let inv = dup(_mm256_sub_epi32(splat(255), _mm256_srli_epi32::<24>(src)));
            // Exactly eight u32 pixels in the mutable chunk, unaligned loads/stores.
            let ptr = chunk.as_mut_ptr().cast();
            let below = unsafe { _mm256_loadu_si256(ptr) };
            let pair = |v| {
                let t = _mm256_add_epi16(
                    _mm256_mullo_epi16(_mm256_and_si256(v, mask), inv),
                    splat(0x00800080),
                );
                _mm256_srli_epi16::<8>(_mm256_add_epi16(t, _mm256_srli_epi16::<8>(t)))
            };
            let back = _mm256_or_si256(
                pair(below),
                _mm256_slli_epi16::<8>(pair(_mm256_srli_epi16::<8>(below))),
            );
            unsafe { _mm256_storeu_si256(ptr, _mm256_add_epi8(src, back)) };
        }
        n
    }
}

fn choose_step(vertices: &[Vertex], Mesh { cols, rows }: Mesh, error: f32) -> (usize, usize) {
    if error <= 0. {
        return (1, 1);
    }
    let at = |x: usize, y: usize| vertices[y * (cols + 1) + x];
    'candidate: for (dx, dy) in [(4, 4), (4, 2), (2, 4), (2, 2), (2, 1), (1, 2)] {
        if dx > cols || dy > rows {
            continue;
        }
        for y in (0..rows).step_by(dy) {
            let b = (y + dy).min(rows);
            for x in (0..cols).step_by(dx) {
                let r = (x + dx).min(cols);
                let (tl, tr, bl, br) = (at(x, y), at(r, y), at(x, b), at(r, b));
                for j in y..=b {
                    for i in x..=r {
                        if (i == x || i == r) && (j == y || j == b) {
                            continue;
                        }
                        let fu = (i - x) as f32 / (r - x) as f32;
                        let fv = (j - y) as f32 / (b - y) as f32;
                        let (a, h, v, u, w) = if fu + fv <= 1. {
                            (tl, tr, bl, fu, fv)
                        } else {
                            (br, bl, tr, 1. - fu, 1. - fv)
                        };
                        let actual = at(i, j);
                        let ex = a.x + u * (h.x - a.x) + w * (v.x - a.x) - actual.x;
                        let ey = a.y + u * (h.y - a.y) + w * (v.y - a.y) - actual.y;
                        if ex * ex + ey * ey > error * error {
                            continue 'candidate;
                        }
                    }
                }
            }
        }
        return (dx, dy);
    }
    (1, 1)
}
