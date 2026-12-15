//! Keep the empty corners of each painting out of the rasterizer. Each limit
//! is a maximum barycentric weight, valid throughout the entire rotation.
use super::{Face, Image, Mark, P, cross};

pub(super) fn limits(front: &Image, side: &Image, marks: &[Mark], faces: &[Face]) -> Vec<[f32; 3]> {
    let a = tiles(front);
    let b = tiles(side);
    faces
        .iter()
        .map(|face| {
            let mut max = [0.; 3];
            expand(&mut max, &a, face.map(|v| marks[v].a));
            expand(&mut max, &b, face.map(|v| marks[v].b));
            max
        })
        .collect()
}

const STEP: usize = 8;
fn tiles(image: &Image) -> Vec<Vec<bool>> {
    let mut grid = vec![vec![false; image.w.div_ceil(STEP)]; image.h.div_ceil(STEP)];
    for (y, line) in image.data.chunks_exact(4 * image.w).enumerate() {
        for (v, group) in grid[y / STEP].iter_mut().zip(line.chunks(4 * STEP)) {
            *v = *v || group.iter().skip(3).step_by(4).any(|&a| a != 0);
        }
    }
    grid
}

fn expand(limits: &mut [f32; 3], tiles: &[Vec<bool>], [a, b, c]: [P; 3]) {
    let area = cross(b - a, c - a);
    if area.abs() < 1. {
        *limits = [1.; 3];
        return;
    }
    let x0 = (a.0.min(b.0).min(c.0) - 2.) as usize / STEP;
    let x1 = (a.0.max(b.0).max(c.0) + 2.) as usize / STEP + 1;
    let y0 = (a.1.min(b.1).min(c.1) - 2.) as usize / STEP;
    let y1 = (a.1.max(b.1).max(c.1) + 2.) as usize / STEP + 1;
    // Bound each affine weight over an entire tile, with a texel of padding
    // for bilinear filtering and slack for the edge tolerance.
    let radius = STEP as f32 * 0.5 + 1.;
    let pad = [c - b, a - c, b - a].map(|d| radius * (d.0.abs() + d.1.abs()) / area.abs() + 0.001);
    let center = |i: usize| ((i * STEP) as f32 + STEP as f32 * 0.5) - 0.5;
    for (j, row) in tiles.iter().enumerate().take(y1).skip(y0) {
        for (i, &hit) in row.iter().enumerate().take(x1).skip(x0) {
            if !hit {
                continue;
            }
            let d = P(center(i), center(j)) - a;
            let u = cross(d, c - a) / area;
            let v = cross(b - a, d) / area;
            let max = [1. - u - v + pad[0], u + pad[1], v + pad[2]];
            if max.iter().all(|&w| w >= 0.) {
                for k in 0..3 {
                    limits[k] = limits[k].max(max[k].min(1.));
                }
                if *limits == [1.; 3] {
                    return;
                }
            }
        }
    }
}

pub(super) fn bounds(v: [f32; 3], max: [f32; 3]) -> (usize, usize) {
    let mut lo = v[0].min(v[1]).min(v[2]);
    let mut hi = v[0].max(v[1]).max(v[2]);
    for i in 0..3 {
        if max[i] >= 1. {
            continue;
        }
        let a = v[(i + 1) % 3];
        let b = v[(i + 2) % 3];
        let l = a.min(b);
        let r = a.max(b);
        lo = lo.max(l + (v[i] - l).min(0.) * max[i] - 1.);
        hi = hi.min(r + (v[i] - r).max(0.) * max[i] + 1.);
    }
    (lo as usize, hi as usize + 1)
}
