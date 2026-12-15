//! Resample the assembled portrait after applying breathing, tilt and sway.
use super::{Image, P, ease, mix};

// A block supplies eight adjacent samples. The final block may extend past
// the viewport, in which case only the visible lanes are drawn.
pub(super) struct Columns {
    x: f32,
    dx: [f32; 8],
    breath: [f32; 8],
    arm: [f32; 8],
    weight: [f32; 8],
}

pub(super) fn columns(
    width: usize,
    pad: usize,
    origin: f32,
    scale: f32,
    breath: f32,
    arms: [f32; 2],
) -> Vec<Columns> {
    (0..width)
        .step_by(8)
        .map(|i| {
            let x = (i + pad) as f32;
            let distance: [f32; 8] =
                std::array::from_fn(|j| origin + (x + j as f32 + 0.5) / scale - 764.);
            let dx = distance.map(|d| d * scale);
            Columns {
                x,
                dx,
                breath: dx.map(|d| d * breath * 0.02),
                arm: distance.map(|d| arms[usize::from(d > 0.)]),
                weight: distance.map(|d| ease((d.abs() - 125.) / 138.)),
            }
        })
        .collect()
}

pub(super) struct Row {
    pub v: f32,
    pub shift: f32,
    pub rise: f32,
    pub slope: f32,
    pub chest: f32,
    pub swing: f32,
    pub free: f32,
    pub fade: u32,
    pub bg: u32,
}

impl Row {
    pub(super) fn paint(&self, image: &Image, columns: &[Columns], line: &mut [u32], simd: bool) {
        #[cfg(target_arch = "x86_64")]
        if simd && self.fade == 0 && is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 is available, and the input image is tightly packed RGBA.
            unsafe { self.vector(image, columns, line) };
            return;
        }
        #[cfg(not(target_arch = "x86_64"))]
        let _ = simd;
        for (block, dst) in columns.iter().zip(line.chunks_mut(8)) {
            self.scalar(image, block, dst);
        }
    }

    fn scalar(&self, image: &Image, col: &Columns, line: &mut [u32]) {
        let bg = self.bg.to_le_bytes();
        for (i, dst) in line.iter_mut().enumerate() {
            let arm = col.arm[i] * self.swing * col.weight[i];
            let x = col.x + i as f32 + self.free * (self.shift - col.breath[i] * self.chest + arm);
            let y = self.v + self.free * (self.rise - col.dx[i] * self.slope);
            let color = image.get(P(x, y));
            let upper = if color[3] >= 255. {
                u32::from_le_bytes([
                    (color[0] + 0.5) as u8,
                    (color[1] + 0.5) as u8,
                    (color[2] + 0.5) as u8,
                    255,
                ])
            } else if color[3] <= 0. {
                self.bg
            } else {
                let a = color[3] / 255.;
                let rgb = |k: usize| mix(bg[k] as f32, color[k], a).round() as u8;
                u32::from_le_bytes([
                    rgb(0),
                    rgb(1),
                    rgb(2),
                    (color[3] + (1. - a) * bg[3] as f32).round() as u8,
                ])
            };
            *dst = if self.fade > 0 {
                crate::raster::mix(upper, *dst, self.fade)
            } else {
                upper
            };
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn vector(&self, image: &Image, columns: &[Columns], line: &mut [u32]) {
        use std::arch::x86_64::*;
        image.check_layout();
        let splat = _mm256_set1_ps;
        let free = splat(self.free);
        let lanes = _mm256_setr_ps(0., 1., 2., 3., 4., 5., 6., 7.);
        for (cols, dst) in columns.iter().zip(line.chunks_mut(8)) {
            if dst.len() < 8 {
                self.scalar(image, cols, dst);
                break;
            }
            // SAFETY: each column array has exactly eight initialized lanes.
            let load = |a: &[f32; 8]| unsafe { _mm256_loadu_ps(a.as_ptr()) };
            let arm = _mm256_mul_ps(
                _mm256_mul_ps(load(&cols.arm), splat(self.swing)),
                load(&cols.weight),
            );
            let shift = _mm256_sub_ps(
                splat(self.shift),
                _mm256_mul_ps(load(&cols.breath), splat(self.chest)),
            );
            let x = _mm256_add_ps(
                _mm256_add_ps(lanes, splat(cols.x)),
                _mm256_mul_ps(free, _mm256_add_ps(shift, arm)),
            );
            let rise = _mm256_sub_ps(
                splat(self.rise),
                _mm256_mul_ps(load(&cols.dx), splat(self.slope)),
            );
            let y = _mm256_add_ps(splat(self.v), _mm256_mul_ps(free, rise));
            // SAFETY: image dimensions were checked before the loop.
            let samples = unsafe { super::avx::Quad::fetch::<true>(image, x, y) };
            // SAFETY: the short tail was handled before entering this path.
            unsafe {
                _mm256_storeu_si256(dst.as_mut_ptr().cast(), samples.over(self.bg));
            }
        }
    }
}
