//! One-time fitting for generated artwork without hand-authored guides.
use crate::avatar::{Avatar, Part, Role::*, Side};

pub(crate) fn fit(a: &mut Avatar, painted_lips: bool) {
    let f = a.landmarks.face_width;
    // Human portraits can have ears on the crown. Require a matching pair
    // above the eyes and preserve explicitly rigged creature ears.
    let [cx, cy] = a.landmarks.head_center;
    a.cat_ears = [Side::Left, Side::Right].into_iter().all(|side| {
        a.parts.iter().any(|p| {
            let r = p.rect;
            p.role == Ear
                && p.side == side
                && p.sway.is_none()
                && r.h > 0.2 * f
                && r.y + r.h < cy - 0.12 * f
                && (r.x + 0.5 * r.w < cx) == (side == Side::Left)
        })
    });
    // Long side locks overlap the fringe at the temples. Keep the separate
    // cheek correction for exposed jaws, and leave crown ears independent.
    a.join_temples = !a.cat_ears
        && a.parts
            .iter()
            .any(|p| p.role == HairFront && p.rect.y <= cy && p.rect.y + p.rect.h >= cy)
        && [Side::Left, Side::Right].into_iter().all(|side| {
            a.parts.iter().any(|p| {
                p.role == HairSide
                    && p.side == side
                    && p.rect.y <= cy
                    && p.rect.y + p.rect.h >= a.landmarks.chin[1]
            })
        });
    if let Some(index) = a.parts.iter().position(|p| p.role == Torso) {
        let (before, rest) = a.parts.split_at_mut(index);
        let (torso, after) = rest.split_first_mut().unwrap();
        let collar = torso.rect.y;
        for part in before.iter_mut().chain(after) {
            let r = part.rect;
            // Broad neck layers include the clavicles. Their lower part must stay
            // in the shirt opening even when the jaw turns away from the collar.
            if part.role == Neck
                && part.seam_y.is_none()
                && r.w > 0.6 * f
                && r.y < collar
                && collar < r.y + r.h
            {
                part.seam_y = Some(collar);
                if collar < a.landmarks.chin[1] {
                    // A raised collar can start above the chin. Follow the shirt
                    // opening under the jaw, but leave the shoulders anchored.
                    for &[x, _] in &part.grid[..=part.mesh.cols] {
                        let u = (x - torso.rect.x) / torso.rect.w;
                        let top = if (x - a.landmarks.chin[0]).abs() < 0.5 * f
                            && (0. ..=1.).contains(&u)
                        {
                            span(torso, u).map_or(collar, |[y, _]| y.min(a.landmarks.body_pivot[1]))
                        } else {
                            collar
                        };
                        part.collar_y.push(top.clamp(collar, r.y + r.h));
                    }
                }
            }
        }
    }
    if a.parts.iter().any(|p| p.joined.is_some()) {
        for p in &mut a.parts {
            if p.role == Arm
                && p.seam_x.is_none()
                && p.seam_y.is_none()
                && p.rect.y < p.anchor[1]
                && p.anchor[1] < p.rect.y + p.rect.h
            {
                p.seam_y = Some(p.anchor[1]);
            }
        }
    }
    if painted_lips {
        fit_lips(a);
    }
}

// Measure the painted span, excluding the transparent border around each PNG.
fn span(part: &Part, u: f64) -> Option<[f64; 2]> {
    let image = &part.levels[0];
    let x = ((image.width - 1) as f64 * u).round() as usize;
    let mut rows =
        (0..image.height).filter(|&y| image.pixels[y * (image.width + 1) + x] >> 24 >= 96);
    let top = rows.next()?;
    // A disconnected shadow below the closed mouth is not a lip. Including
    // the gap stretches only the central columns when the mouth opens.
    let bottom = if part.role == MouthClosed {
        let mut end = top + 1;
        for y in rows {
            if y != end {
                break;
            }
            end += 1;
        }
        end
    } else {
        rows.next_back()? + 1
    };
    let scale = part.rect.h / image.height as f64;
    Some([
        part.rect.y + top as f64 * scale,
        (bottom - top) as f64 * scale,
    ])
}

fn fit_lips(a: &mut Avatar) {
    let Some(i) = a.parts.iter().position(|p| p.role == MouthOpen) else {
        return;
    };
    let open = &a.parts[i];
    let Some(closed) = a.parts.iter().find(|p| p.role == MouthClosed) else {
        return;
    };
    let Some([top, height]) = span(closed, 0.5) else {
        return;
    };
    // A simple ink line has no separate upper/lower lip to preserve.
    if height < closed.rect.w * 0.14 {
        // The shadow can also lower the centre of the bounding box.
        a.tuning.lip_line = (top + 0.5 * height - closed.rect.y) / closed.rect.h;
        return;
    }

    let cols = open.mesh.cols;
    let profiles: Vec<_> = (0..=cols)
        .map(|i| {
            let u = i as f64 / cols as f64;
            // The corners taper to a point. Extend the nearest valid profile
            // through the transparent margin so the mesh stays continuous.
            let u = u.clamp(0.15, 0.85);
            span(open, u).zip(span(closed, u))
        })
        .collect();
    let rest = open
        .grid
        .iter()
        .enumerate()
        .map(|(i, &[_, y])| {
            let Some(([top, h], [rest, thickness])) = profiles[i % (cols + 1)] else {
                return a.landmarks.mouth[1];
            };
            // Only collapse the cavity. Map the outer lip bands onto the thickness
            // of the closed artwork so a small opening doesn't erase their colour.
            let upper = top + 0.14 * h;
            let lower = top + 0.72 * h;
            let seam = rest + 0.36 * thickness;
            if y < upper {
                seam + (y - upper) * 0.36 * thickness / (upper - top)
            } else if y > lower {
                seam + (y - lower) * 0.64 * thickness / (top + h - lower)
            } else {
                seam
            }
        })
        .collect();
    a.parts[i].closed_y = rest;
}

/// Generated full-body portraits may contain the skirt, legs and shoes in a
/// single torso layer. Keep it intact and skin only the separated lower legs.
pub(crate) struct JoinedLegs {
    pub split: f64,
    pub start: f64,
    pub centers: [f64; 2],
    pub ankle: f64,
    pub lift_scale: f64,
}

pub(crate) fn joined_legs(part: &Part, center: f64, hip: f64, f: f64) -> Option<JoinedLegs> {
    let r = part.rect;
    let image = &part.levels[0];
    let dx = r.w / image.width as f64;
    let dy = r.h / image.height as f64;
    let mid = ((center - r.x) / dx).round() as usize;
    if mid == 0 || mid >= image.width || r.y + r.h < hip + 2.5 * f {
        return None;
    }
    // Require a continuous transparent channel between two substantial legs.
    // A slit in a hem or a few isolated pixels must not count as two feet.
    let mut start = r.y + r.h;
    let mut centers = [0.; 2];
    let mut samples = 0;
    let solid = |pixel: &u32| pixel >> 24 >= 128;
    for row in (0..image.height).rev() {
        let y = r.y + row as f64 * dy;
        if y <= hip {
            break;
        }
        let offset = row * (image.width + 1);
        let pixels = &image.pixels[offset..offset + image.width];
        let Some(left) = pixels[..mid].iter().rposition(solid) else {
            continue;
        };
        let Some(right) = pixels[mid..].iter().position(solid) else {
            continue;
        };
        if samples != 0 && start - y > 0.12 * f {
            break;
        }
        if (mid - left - 1).min(right) as f64 * dx < 0.03 * f {
            break;
        }
        let xl = pixels[..mid].iter().position(solid)?;
        let xr = pixels[mid..].iter().rposition(solid)?;
        if (left - xl).min(xr - right) as f64 * dx < 0.12 * f {
            continue;
        }
        start = y;
        if y > r.y + r.h - f {
            centers[0] += r.x + (xl + left + 1) as f64 * dx * 0.5;
            centers[1] += r.x + (2 * mid + right + xr + 1) as f64 * dx * 0.5;
            samples += 1;
        }
    }
    let visible = r.y + r.h - start;
    if samples == 0 || visible < f || (visible < 1.4 * f && samples as f64 * dy < 0.85 * f) {
        return None;
    }
    // With a low hem, shorten the lift in proportion to the exposed shin.
    // Keep the shoe height and the planted foot's position unchanged.
    let ankle = r.y + r.h - 0.68 * f;
    Some(JoinedLegs {
        split: center,
        centers: centers.map(|v| v / samples as f64),
        start,
        ankle,
        lift_scale: ((ankle - start) / (0.72 * f)).min(1.),
    })
}
