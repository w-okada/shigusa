//! Eight pixels of the keyed head at a time. Every operation has the same
//! order and rounding as the portable path in keyed.rs, so both produce
//! identical bytes. Pixels near moving lids, brows and lips use that path.
use super::{
    P,
    avx::{lerp, round, smooth},
    keyed::{AXIS, H, Paint, SHEET, Triangle, W},
};
use std::arch::x86_64::*;
use std::arch::x86_64::{
    _mm256_add_ps as add, _mm256_div_ps as div, _mm256_mul_ps as mul, _mm256_sub_ps as sub,
};
use std::arch::x86_64::{_mm256_set1_epi32 as int, _mm256_set1_ps as f};

#[inline]
#[target_feature(enable = "avx2")]
fn abs(x: __m256) -> __m256 {
    _mm256_andnot_ps(f(-0.), x)
}

// ease((x - start) / width), and its complement.
#[inline]
#[target_feature(enable = "avx2")]
fn ramp(x: __m256, start: f32, width: f32) -> __m256 {
    smooth(div(sub(x, f(start)), f(width)))
}
#[inline]
#[target_feature(enable = "avx2")]
fn inv(x: __m256) -> __m256 {
    sub(f(1.), x)
}

#[inline]
#[target_feature(enable = "avx2")]
fn dup(k: __m256i) -> __m256i {
    _mm256_or_si256(k, _mm256_slli_epi32::<16>(k))
}

// raster::mix. The products fit in unsigned 16 bits for weights 0 to 256.
#[inline]
#[target_feature(enable = "avx2")]
fn mix(a: __m256i, b: __m256i, k: __m256i) -> __m256i {
    let mask = int(0x00ff00ff);
    let k = dup(k);
    let rest = _mm256_sub_epi16(_mm256_set1_epi16(256), k);
    let pair = |a, b| {
        _mm256_srli_epi16::<8>(_mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_and_si256(a, mask), rest),
            _mm256_mullo_epi16(_mm256_and_si256(b, mask), k),
        ))
    };
    let high = pair(_mm256_srli_epi32::<8>(a), _mm256_srli_epi32::<8>(b));
    _mm256_or_si256(pair(a, b), _mm256_slli_epi32::<8>(high))
}

// raster::over
#[inline]
#[target_feature(enable = "avx2")]
fn over(src: __m256i, dst: __m256i) -> __m256i {
    let mask = int(0x00ff00ff);
    let inv = dup(_mm256_sub_epi32(int(255), _mm256_srli_epi32::<24>(src)));
    let pair = |v| {
        let t = _mm256_add_epi16(
            _mm256_mullo_epi16(_mm256_and_si256(v, mask), inv),
            int(0x00800080),
        );
        _mm256_srli_epi16::<8>(_mm256_add_epi16(t, _mm256_srli_epi16::<8>(t)))
    };
    let high = _mm256_slli_epi32::<8>(pair(_mm256_srli_epi32::<8>(dst)));
    _mm256_add_epi32(_mm256_add_epi32(src, pair(dst)), high)
}

// keyed::sample, with zero outside the image.
#[inline]
#[target_feature(enable = "avx2")]
fn sample(image: &[u32], (w, h): (usize, usize), [x, y]: [__m256; 2]) -> __m256i {
    assert!(w >= 2 && h >= 2 && image.len() == w * h && image.len() <= 1 << 24);
    let x = sub(x, f(0.5));
    let y = sub(y, f(0.5));
    let inside = |p, n: usize| {
        _mm256_and_ps(
            _mm256_cmp_ps::<_CMP_GE_OQ>(p, f(0.)),
            _mm256_cmp_ps::<_CMP_LT_OQ>(p, f((n - 1) as f32)),
        )
    };
    let valid = _mm256_and_ps(inside(x, w), inside(y, h));
    let x = _mm256_and_ps(x, valid);
    let y = _mm256_and_ps(y, valid);
    let i = _mm256_cvttps_epi32(x);
    let j = _mm256_cvttps_epi32(y);
    let index = _mm256_add_epi32(_mm256_mullo_epi32(j, int(w as i32)), i);
    // SAFETY: invalid coordinates were zeroed, and the lower right neighbour
    // of every remaining position is inside the image checked above.
    let get = |offset: usize| unsafe {
        _mm256_i32gather_epi32::<4>(
            image.as_ptr().cast(),
            _mm256_add_epi32(index, int(offset as i32)),
        )
    };
    let fraction = |p, whole| _mm256_cvttps_epi32(mul(sub(p, _mm256_cvtepi32_ps(whole)), f(256.)));
    let u = fraction(x, i);
    let color = mix(
        mix(get(0), get(1), u),
        mix(get(w), get(w + 1), u),
        fraction(y, j),
    );
    _mm256_and_si256(color, _mm256_castps_si256(valid))
}

// Head::weight
#[inline]
#[target_feature(enable = "avx2")]
fn weight(paint: &Paint, [x, y]: [__m256; 2]) -> __m256i {
    let t = paint.yaw.abs();
    if t <= 0.12 {
        return int(0);
    }
    let side = mul(sub(x, f(AXIS)), f(paint.yaw.signum()));
    let dy = sub(y, f(paint.head.eye_y));
    let w = if t >= 0.85 {
        f(1.)
    } else {
        let near = sub(f(0.), side);
        let ear = mul(ramp(near, 63., 28.), ramp(dy, -52., 53.));
        let far = mul(ramp(side, 74., 24.), ramp(dy, -49., 65.));
        let crown = inv(ramp(dy, -122., 109.));
        let dx = abs(sub(x, f(385.)));
        let nose = mul(
            inv(ramp(dx, 14., 18.)),
            inv(ramp(abs(sub(dy, f(43.))), 16., 13.)),
        );
        let eye = mul(inv(ramp(abs(dy), 13., 13.)), inv(ramp(dx, 78., 12.)));
        let v = add(f(t - 0.31), mul(f(0.19), ear));
        let v = sub(v, mul(f(paint.head.far_delay), far));
        let v = sub(v, mul(f(0.14), crown));
        let v = add(v, mul(f(0.12), nose));
        let v = add(v, mul(f(0.10), eye));
        let width = sub(sub(f(0.39), mul(f(0.11), nose)), mul(f(0.05), eye));
        smooth(div(v, width))
    };
    let locks = mul(ramp(dy, 80., 76.), ramp(abs(side), 34., 30.));
    round(mul(f(256.), lerp(w, ramp(w, 0.31, 0.38), locks)))
}

/// Pixels that Head::animate or Head::painted_pixel may change.
#[inline]
#[target_feature(enable = "avx2")]
fn moving(paint: &Paint, [x, y]: [__m256; 2]) -> i32 {
    let Some(expr) = paint.expression else {
        return 0;
    };
    let head = paint.head;
    let below = |a, b| _mm256_cmp_ps::<_CMP_LT_OQ>(a, f(b));
    let mut mask = _mm256_setzero_ps();
    let eyes = expr.eyes.iter().any(|&v| v > 0.);
    let brows = expr.brows != [[0.; 2]; 2];
    if eyes || brows {
        let dy = sub(y, f(head.eye_y));
        let top = if brows { -72. } else { -33. };
        let bottom = if eyes { 30. } else { -18. };
        let right = _mm256_cmp_ps::<_CMP_GT_OQ>(x, f(AXIS));
        let center = _mm256_blendv_ps(f(head.eye_x[0]), f(head.eye_x[1]), right);
        let rows = _mm256_and_ps(_mm256_cmp_ps::<_CMP_GE_OQ>(dy, f(top)), below(dy, bottom));
        mask = _mm256_and_ps(rows, below(abs(sub(x, center)), 48.));
    }
    if expr.lips > 0. {
        // The ellipse in Head::animate is 44.05 pixels wide on either side.
        let lips = _mm256_and_ps(
            below(abs(sub(y, f(head.mouth_y))), 36.),
            below(abs(sub(x, f(AXIS))), 45.),
        );
        mask = _mm256_or_ps(mask, lips);
    }
    _mm256_movemask_ps(mask)
}

/// Draw one row of a triangle. The first pixel is at column x0.
#[target_feature(enable = "avx2")]
pub(super) fn row(paint: &Paint, tri: &Triangle, x0: usize, y: f32, line: &mut [u32]) {
    let steps = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
    let centers = _mm256_setr_ps(0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5);
    let [g, e] = tri.edges;
    let dy = f(y - tri.origin.1);
    for (n, block) in line.chunks_mut(8).enumerate() {
        let valid = _mm256_cmpgt_epi32(int(block.len() as i32), steps);
        let covered = _mm256_movemask_ps(_mm256_castsi256_ps(valid));
        let x = add(f((x0 + n * 8) as f32), centers);
        let dx = sub(x, f(tri.origin.0));
        let u = div(sub(mul(dx, f(e.1)), mul(dy, f(e.0))), f(tri.area));
        let v = div(sub(mul(f(g.0), dy), mul(f(g.1), dx)), f(tri.area));
        let point = |[o, j, k]: [P; 3]| {
            let at = |o, j, k| add(add(f(o), mul(f(j), u)), mul(f(k), v));
            [at(o.0, j.0, k.0), at(o.1, j.1, k.1)]
        };
        let src = point(tri.front);
        let dst = point(tri.side);
        let weight = weight(paint, src);
        let mask = |m| _mm256_movemask_ps(_mm256_castsi256_ps(m)) & covered;
        let side_only = mask(_mm256_cmpeq_epi32(weight, int(256)));
        let turned = mask(_mm256_cmpgt_epi32(weight, int(0)));
        let mut color = if turned == 0 {
            sample(paint.front, (W, H), src)
        } else {
            // Most blocks need only one of the two paintings.
            let side = sample(&paint.head.sheet, SHEET, dst);
            if side_only == covered {
                side
            } else {
                mix(sample(paint.front, (W, H), src), side, weight)
            }
        };
        let mut special = if turned == 0 {
            0
        } else {
            moving(paint, src) & turned
        };
        if special != 0 {
            let store = |v: __m256| {
                let mut out = [0f32; 8];
                // SAFETY: the array holds eight lanes.
                unsafe { _mm256_storeu_ps(out.as_mut_ptr(), v) };
                out
            };
            let ([sx, sy], [dx, dy]) = (src.map(store), dst.map(store));
            let mut lanes = [0u32; 8];
            // SAFETY: the array holds eight lanes, both here and when reading it back.
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), color) };
            while special != 0 {
                let i = special.trailing_zeros() as usize;
                lanes[i] = paint.color(P(sx[i], sy[i]), P(dx[i], dy[i]));
                special &= special - 1;
            }
            color = unsafe { _mm256_loadu_si256(lanes.as_ptr().cast()) };
        }
        // SAFETY: lanes beyond the block are masked out and never accessed.
        unsafe {
            let ptr = block.as_mut_ptr().cast();
            let below = _mm256_maskload_epi32(ptr, valid);
            _mm256_maskstore_epi32(ptr, valid, over(color, below));
        }
    }
}
