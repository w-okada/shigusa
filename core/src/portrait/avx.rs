//! Eight horizontal samples. All callers check AVX2 at the band or row boundary.
use super::{Image, P, Segment, cross, ease};
use std::arch::x86_64::*;
use std::arch::x86_64::{
    _mm256_add_ps as add, _mm256_div_ps as div, _mm256_mul_ps as mul, _mm256_sub_ps as sub,
};
use std::arch::x86_64::{_mm256_set1_epi32 as int, _mm256_set1_ps as f};

#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn lerp(a: __m256, b: __m256, t: __m256) -> __m256 {
    _mm256_add_ps(a, _mm256_mul_ps(_mm256_sub_ps(b, a), t))
}

// For nonnegative values, match f32::round even just below 0.5.
#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn round(x: __m256) -> __m256i {
    let whole = _mm256_cvttps_epi32(x);
    let rem = _mm256_sub_ps(x, _mm256_cvtepi32_ps(whole));
    _mm256_sub_epi32(
        whole,
        _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(rem, f(0.5))),
    )
}

#[inline]
#[target_feature(enable = "avx2")]
fn pack([r, g, b, a]: [__m256i; 4]) -> __m256i {
    let rg = _mm256_or_si256(r, _mm256_slli_epi32::<8>(g));
    let ba = _mm256_or_si256(b, _mm256_slli_epi32::<8>(a));
    _mm256_or_si256(rg, _mm256_slli_epi32::<16>(ba))
}

impl Image {
    // Keep gather indices in signed 32 bits and dimensions exactly representable in f32.
    pub(super) fn check_layout(&self) {
        assert!((2..=1 << 24).contains(&self.w) && (2..=1 << 24).contains(&self.h));
        assert!(self.w * self.h <= i32::MAX as usize && self.data.len() == self.w * self.h * 4);
    }
}

pub(super) struct Quad {
    pixels: [__m256i; 4],
    u: __m256,
    v: __m256,
}

impl Quad {
    // Caller has checked Image::check_layout. Map off-image samples to
    // transparent black, including lanes outside a triangle's coverage.
    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn fetch<const ADJACENT: bool>(image: &Image, x: __m256, y: __m256) -> Self {
        let inside = |p, n: usize| {
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_GE_OQ>(p, f(0.)),
                _mm256_cmp_ps::<_CMP_LT_OQ>(p, f((n - 1) as f32)),
            )
        };
        let valid = _mm256_and_ps(inside(x, image.w), inside(y, image.h));
        let x = _mm256_and_ps(x, valid);
        let y = _mm256_and_ps(y, valid);
        let i = _mm256_cvttps_epi32(x);
        let j = _mm256_cvttps_epi32(y);
        let stride = int(image.w as i32);
        let index = _mm256_add_epi32(_mm256_mullo_epi32(j, stride), i);
        // SAFETY: invalid coordinates were zeroed. Even the bottom-right
        // neighbour of a valid sample is inside the checked RGBA buffer.
        let get = |k| unsafe {
            _mm256_and_si256(
                _mm256_castps_si256(valid),
                _mm256_i32gather_epi32::<4>(image.data.as_ptr().cast(), k),
            )
        };
        let next = _mm256_add_epi32(index, stride);
        // Breathing and small inclinations usually move whole groups by
        // the same integer offset. Use adjacent loads for those groups.
        let base = _mm256_extract_epi32::<0>(index);
        let offsets = _mm256_sub_epi32(index, int(base));
        let consecutive = _mm256_cmpeq_epi32(offsets, _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7));
        let pixels = if ADJACENT
            && _mm256_movemask_epi8(_mm256_and_si256(consecutive, _mm256_castps_si256(valid))) == -1
        {
            let load = |i: usize| {
                let bytes = &image.data[i * 4..i * 4 + 32];
                // SAFETY: each slice holds eight pixels, unaligned loads are supported.
                unsafe { _mm256_loadu_si256(bytes.as_ptr().cast()) }
            };
            let k = base as usize;
            [
                load(k),
                load(k + 1),
                load(k + image.w),
                load(k + image.w + 1),
            ]
        } else {
            [
                get(index),
                get(_mm256_add_epi32(index, int(1))),
                get(next),
                get(_mm256_add_epi32(next, int(1))),
            ]
        };
        Self {
            pixels,
            u: _mm256_sub_ps(x, _mm256_cvtepi32_ps(i)),
            v: _mm256_sub_ps(y, _mm256_cvtepi32_ps(j)),
        }
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    fn channel(&self, shift: i32) -> __m256 {
        let [a, b, c, d] = self.pixels.map(|p| {
            _mm256_cvtepi32_ps(_mm256_and_si256(int(255), _mm256_srlv_epi32(p, int(shift))))
        });
        lerp(lerp(a, b, self.u), lerp(c, d, self.u), self.v)
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn over(&self, bg: u32) -> __m256i {
        let [a, b, c, d] = self.pixels;
        let mask = int(0xff000000u32 as i32);
        let any = _mm256_or_si256(_mm256_or_si256(a, b), _mm256_or_si256(c, d));
        if _mm256_testz_si256(any, mask) != 0 {
            return int(bg as i32);
        }
        let alpha = self.channel(24);
        let opacity = _mm256_div_ps(alpha, f(255.));
        let solid = _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(alpha, f(255.)));
        let bg = bg.to_le_bytes();
        let rgb = |i: usize| {
            let c = self.channel(8 * i as i32);
            let opaque = _mm256_cvttps_epi32(_mm256_add_ps(c, f(0.5)));
            let blended = round(lerp(f(bg[i] as f32), c, opacity));
            _mm256_blendv_epi8(blended, opaque, solid)
        };
        let alpha = round(_mm256_add_ps(
            alpha,
            _mm256_mul_ps(_mm256_sub_ps(f(1.), opacity), f(bg[3] as f32)),
        ));
        pack([rgb(0), rgb(1), rgb(2), alpha])
    }
}

#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn smooth(x: __m256) -> __m256 {
    let t = _mm256_max_ps(f(0.), _mm256_min_ps(f(1.), x));
    mul(mul(t, t), sub(f(3.), mul(f(2.), t)))
}

// Same masks as Segment::visibility. Each mask is bounded by source rows,
// so most of the face and shirt require only the global weight.
#[inline]
#[target_feature(enable = "avx2")]
fn weight(left: bool, t: f32, x: __m256, y: __m256) -> __m256 {
    let mut v = f(ease(t));
    let ramp = |p, start, width| smooth(div(sub(p, f(start)), f(width)));
    let inv = |s| sub(f(1.), s);
    if left {
        let ear = mul(ramp(x, 838., 40.), inv(ramp(y, 410., 85.)));
        return lerp(v, f(ease((t - 0.1) / 0.5)), ear);
    }
    let overlaps = |lo, hi| {
        _mm256_movemask_ps(_mm256_and_ps(
            _mm256_cmp_ps::<_CMP_GT_OQ>(y, f(lo)),
            _mm256_cmp_ps::<_CMP_LT_OQ>(y, f(hi)),
        )) != 0
    };
    let dx = _mm256_andnot_ps(f(-0.), sub(x, f(764.)));
    if overlaps(300., 455.) {
        let ear = mul(
            mul(inv(ramp(y, 409., 46.)), ramp(y, 300., 60.)),
            ramp(dx, 92., 32.),
        );
        v = lerp(
            v,
            f(ease((t - 0.1) / 0.45)),
            mul(ear, inv(ramp(x, 760., 80.))),
        );
    }
    if overlaps(637., 1083.) {
        let arm = mul(
            mul(ramp(x, 857., 85.), ramp(y, 637., 97.)),
            inv(ramp(y, 975., 108.)),
        );
        v = lerp(v, f(ease((t - 0.52) / 0.48)), arm);
    }
    if overlaps(438., 616.) {
        let neck = mul(
            mul(ramp(y, 438., 68.), inv(ramp(y, 548., 68.))),
            inv(ramp(dx, 60., 60.)),
        );
        v = lerp(v, f(ease((t - 0.17) / 0.47)), neck);
    }
    if overlaps(536., 754.) || overlaps(f32::NEG_INFINITY, 310.) {
        let collar = mul(
            mul(ramp(y, 536., 64.), inv(ramp(y, 666., 88.))),
            inv(ramp(dx, 81., 64.)),
        );
        let hair = inv(ramp(y, 230., 80.));
        v = lerp(v, f(ease((t - 0.37) / 0.54)), _mm256_max_ps(collar, hair));
    }
    if overlaps(372., 438.) {
        let a = div(sub(x, f(765.)), f(39.));
        let b = div(sub(y, f(405.)), f(33.));
        v = lerp(
            v,
            f(ease((t - 0.15) / 0.48)),
            inv(smooth(add(mul(a, a), mul(b, b)))),
        );
    }
    v
}

#[inline]
#[target_feature(enable = "avx2")]
fn paint(l: Quad, r: Quad, t: f32, left: bool, x: __m256, y: __m256) -> __m256i {
    let alpha_bits = int(0xff000000u32 as i32);
    let combine =
        |[a, b, c, d]: [__m256i; 4]| _mm256_or_si256(_mm256_or_si256(a, b), _mm256_or_si256(c, d));
    if _mm256_testz_si256(
        _mm256_or_si256(combine(l.pixels), combine(r.pixels)),
        alpha_bits,
    ) != 0
    {
        return int(0);
    }
    let blend = weight(left, t, x, y);
    let color = |shift| lerp(l.channel(shift), r.channel(shift), blend);
    let alpha = color(24);
    let opaque = _mm256_cmp_ps::<_CMP_GE_OQ>(alpha, f(255.));
    let rgb = |p| _mm256_cvttps_epi32(add(p, f(0.5)));
    if _mm256_movemask_ps(opaque) == 255 {
        return pack([rgb(color(0)), rgb(color(8)), rgb(color(16)), int(255)]);
    }
    let channel = |shift| {
        let c = color(shift);
        let straight = div(mul(c, f(255.)), _mm256_max_ps(alpha, f(1.)));
        _mm256_min_epi32(int(255), rgb(_mm256_blendv_ps(straight, c, opaque)))
    };
    let rounded = _mm256_cvtepi32_ps(round(alpha));
    let edge = mul(f(255.), smooth(div(sub(rounded, f(70.)), f(115.))));
    let corrected = lerp(rounded, edge, f(4. * t * (1. - t)));
    let a = _mm256_blendv_ps(
        rounded,
        corrected,
        _mm256_cmp_ps::<_CMP_LT_OQ>(alpha, f(254.)),
    );
    let rgba = pack([channel(0), channel(8), channel(16), _mm256_cvttps_epi32(a)]);
    _mm256_and_si256(
        rgba,
        _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(alpha, f(1.))),
    )
}

#[target_feature(enable = "avx2")]
pub(super) fn layer(
    segment: &Segment,
    posed: &[P],
    t: f32,
    view: super::View,
    top: usize,
    out: &mut [u8],
) {
    let w = view.w;
    segment.front.check_layout();
    segment.side.check_layout();
    let bottom = top + out.len() / (w * 4);
    let lanes = _mm256_setr_ps(0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5);
    for (&[i, j, k], &limits) in segment.faces.iter().zip(&segment.limits) {
        let limits = if view.cull { limits } else { [1.; 3] };
        let [a, b, c] = [i, j, k].map(|v| posed[v]);
        let (y0, y1) = super::coverage::bounds([a.1, b.1, c.1], limits);
        let first = top.max(y0);
        let end = bottom.min(y1);
        let (e, g) = (b - a, c - a);
        let area = cross(e, g);
        if area <= 0. || first >= end {
            continue;
        }
        let [p, q, r] = [i, j, k].map(|v| segment.marks[v]);
        let (x0, x1) = super::coverage::bounds([a.0, b.0, c.0], limits);
        let x1 = w.min(x1);
        for y in first..end {
            let dy = f((y as f32 + 0.5) - a.1);
            for col in (x0..x1).step_by(8) {
                // For the right edge, overlap the preceding group. The
                // coverage mask ensures we only write this triangle's pixels.
                let col = col.min(w - 8);
                let x = add(f(col as f32), lanes);
                let dx = sub(x, f(a.0));
                let u = div(sub(mul(dx, f(g.1)), mul(dy, f(g.0))), f(area));
                let v = div(sub(mul(f(e.0), dy), mul(f(e.1), dx)), f(area));
                let valid = _mm256_and_ps(
                    _mm256_cmp_ps::<_CMP_GE_OQ>(_mm256_min_ps(u, v), f(-0.00001)),
                    _mm256_cmp_ps::<_CMP_LE_OQ>(add(u, v), f(1.00001)),
                );
                let valid = _mm256_and_ps(
                    valid,
                    _mm256_and_ps(
                        _mm256_cmp_ps::<_CMP_GE_OQ>(x, f(x0 as f32)),
                        _mm256_cmp_ps::<_CMP_LT_OQ>(x, f(x1 as f32)),
                    ),
                );
                if _mm256_movemask_ps(valid) == 0 {
                    continue;
                }
                let at = |a, b, c| add(add(f(a), mul(f(b - a), u)), mul(f(c - a), v));
                let px = at(p.a.0, q.a.0, r.a.0);
                let py = at(p.a.1, q.a.1, r.a.1);
                let qx = at(p.b.0, q.b.0, r.b.0);
                let qy = at(p.b.1, q.b.1, r.b.1);
                // SAFETY: both image layouts were checked above.
                let (l, r) = unsafe {
                    (
                        Quad::fetch::<false>(&segment.front, px, py),
                        Quad::fetch::<false>(&segment.side, qx, qy),
                    )
                };
                let result = paint(l, r, t, segment.left, px, py);
                let idx = ((y - top) * w + col) * 4;
                let dst = &mut out[idx..idx + 32];
                // SAFETY: the slice holds all eight RGBA pixels, unaligned stores are supported.
                unsafe {
                    _mm256_maskstore_epi32(
                        dst.as_mut_ptr().cast(),
                        _mm256_castps_si256(valid),
                        result,
                    );
                }
            }
        }
    }
}

// Blend corresponding columns of head and shoulder paintings along the jaw.
// The caller handles any trailing pixels with the portable implementation.
#[target_feature(enable = "avx2")]
pub(super) fn join(
    high: &[u8],
    low: &[u8],
    line: &mut [u8],
    delta: &[f32],
    outer: &[f32],
    y: f32,
    scale: f32,
) -> usize {
    let w = line.len() / 4;
    assert!(w <= 1 << 24 && high.len() == line.len() && low.len() == line.len());
    let lanes = _mm256_setr_ps(0., 1., 2., 3., 4., 5., 6., 7.);
    for (block, dst) in line.chunks_exact_mut(32).enumerate() {
        let x = block * 8;
        let pos = add(lanes, f(x as f32));
        let load = |values: &[f32]| {
            let src = &values[x..x + 8];
            // SAFETY: the slice contains eight floats.
            unsafe { _mm256_loadu_ps(src.as_ptr()) }
        };
        let dx = load(delta);
        let far = load(outer);
        let curve = |a, b| add(f(a), mul(f(b), far));
        let t = smooth(div(curve(y - 510., 28.), curve(36., 48.)));
        let a = smooth(div(curve(y - 487., 72.), curve(37., 65.)));
        let b = sub(f(1.), smooth(div(f(y - 527.), curve(35., 79.))));
        let sample = |row: &[u8], shift: __m256| {
            let p = add(pos, mul(shift, f(scale)));
            let valid = _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_GE_OQ>(p, f(0.)),
                _mm256_cmp_ps::<_CMP_LT_OQ>(add(p, f(1.)), f(w as f32)),
            );
            let p = _mm256_and_ps(p, valid);
            let i = _mm256_cvttps_epi32(p);
            // SAFETY: masked coordinates are zero, the remaining lanes have
            // both neighbours within this row, and the row holds >= 8 pixels.
            let get = |k| unsafe {
                _mm256_and_si256(
                    _mm256_castps_si256(valid),
                    _mm256_i32gather_epi32::<4>(row.as_ptr().cast(), k),
                )
            };
            (
                get(i),
                get(_mm256_add_epi32(i, int(1))),
                sub(p, _mm256_cvtepi32_ps(i)),
            )
        };
        let upper = sample(high, mul(mul(dx, f(0.48)), a));
        let lower = sample(low, mul(mul(sub(f(0.), dx), f(0.52)), b));
        let pair = |shift| {
            let unpack = |p| {
                _mm256_cvtepi32_ps(_mm256_and_si256(int(255), _mm256_srlv_epi32(p, int(shift))))
            };
            [upper, lower].map(|(a, b, t)| lerp(unpack(a), unpack(b), t))
        };
        let [l, r] = pair(24);
        let alpha = lerp(l, r, t);
        let v = div(mul(t, r), _mm256_max_ps(f(0.5), alpha));
        let channel = |k| {
            let [a, b] = pair(k);
            _mm256_min_epi32(int(255), _mm256_max_epi32(int(0), round(lerp(a, b, v))))
        };
        let rgba = pack([channel(0), channel(8), channel(16), round(alpha)]);
        let pixel = _mm256_and_si256(
            rgba,
            _mm256_castps_si256(_mm256_cmp_ps::<_CMP_GE_OQ>(alpha, f(0.5))),
        );
        // SAFETY: each full chunk is exactly 32 bytes.
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().cast(), pixel) }
    }
    w / 8 * 8
}
