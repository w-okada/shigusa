//! The skirt, legs and shoes are painted on the same ito-v1 texture.
//! Share the skirt edge, then project the left and right legs independently.
use super::{P, body::Surface};
use crate::{params::*, raster::Split};

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn split<'a>(surface: &Surface<'a>, p: &Params) -> Option<Split<'a>> {
    let part = surface.part;
    let pose = surface.pose;
    let rig = part.joined.as_ref()?;
    let yaw = p[BODY_YAW].clamp(-1., 1.);
    let mesh = part.mesh;
    if yaw == 0. || !mesh.cols.is_multiple_of(2) {
        return None;
    }
    let (sin, cos) = (yaw * crate::constants::MAX_YAW_DEGREES)
        .to_radians()
        .sin_cos();
    // Start inside the skirt. The two halves must project their common
    // edge identically until the transparent channel between the legs.
    let row = part
        .grid
        .chunks_exact(mesh.cols + 1)
        .position(|line| line[0][1] >= 1450.)?;
    let columns = mesh.cols / 2;
    let mid = part.grid[columns][0];
    // Compare depths in face-width units. The nearer leg is drawn last.
    let spacing = (rig.centers[1] - rig.centers[0]) / 255.;
    let right_near = p[LEG_R] - p[LEG_L] > spacing * sin;
    // Ito's shoes are seen from above. A full 45° body turn corresponds
    // to a smaller rotation of their long axis in the image plane.
    let (shoe_sin, shoe_cos) = (yaw * 16_f64.to_radians()).sin_cos();
    let patches = std::array::from_fn(|order| {
        let side = if right_near { order } else { 1 - order };
        // Turn the complete shoe around the moving ankle. Using the posed
        // pivot also preserves the existing toe pitch during a stride.
        let ankle = P(rig.centers[side] as f32, 2395.);
        let pivot = ankle + surface.displacement(ankle);
        let mut patch = Vec::with_capacity((mesh.rows + 1 - row) * (columns + 1));
        for j in row..=mesh.rows {
            let y = part.grid[j * (mesh.cols + 1)][1];
            let hem = smooth((y - 1500.) / 410.);
            let separate = smooth((y - rig.start) / 155.);
            let knee = 1. - smooth((y - 1920.) / 465.);
            let shoe = smooth((y - 2335.) / 110.);
            for col in 0..=columns {
                let i = j * (mesh.cols + 1) + side * columns + col;
                let x = part.grid[i][0];
                let [bx, by] = pose.vertices[i];
                let t = smooth(0.5 + (x - mid) / 195.);
                let right = t + separate * (side as f64 - t);
                let across = |[l, r]: [f64; 2]| l + (r - l) * right;
                let k = crate::stride::perspective(p[DISTANCE] - across([p[LEG_L], p[LEG_R]]));
                let lift = across([p[KNEE_L], p[KNEE_R]]);
                let u = x - across(rig.centers);
                let z = (17. + lift * 25.) * knee + lift * 5.;
                // Give the swing foot clearance without shifting the planted
                // shoe sideways as the other knee rises.
                let stance = sin * sin * (2. * right - 1.) * (15. + 18. * lift);
                let dx = sin * z + (1. - knee) * stance - (1. - cos) * u * 0.16 * (1. - shoe);
                let dy = sin * (1. - 2. * right) * 24.;
                let ax = bx - pivot.0 as f64;
                let ay = by - pivot.1 as f64;
                let x = bx + hem * k * dx + shoe * ((shoe_cos - 1.) * ax + shoe_sin * ay);
                let y = by + hem * k * dy + shoe * ((shoe_cos - 1.) * ay - shoe_sin * ax);
                patch.push(([x, y], i));
            }
        }
        patch
    });
    Some(Split {
        part,
        row,
        columns,
        patches,
    })
}
