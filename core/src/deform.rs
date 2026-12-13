use crate::{avatar::*, constants::*, params::*};
use Role::*;
#[derive(Clone)]
pub struct Pose {
    pub vertices: Vec<Point>,
    pub opacity: f64,
}
fn unit(x: f64) -> f64 {
    x.clamp(0., 1.)
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    if a == b {
        return if x > a { 1. } else { 0. };
    }
    let t = unit((x - a) / (b - a));
    t * t * (3. - 2. * t)
}
fn blend(a: Point, b: Point, t: f64) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn rot([x, y]: Point, [cx, cy]: Point, (sin, cos): (f64, f64)) -> Point {
    [
        cx + (x - cx) * cos - (y - cy) * sin,
        cy + (x - cx) * sin + (y - cy) * cos,
    ]
}
fn angle(deg: f64) -> (f64, f64) {
    deg.to_radians().sin_cos()
}

// Close only the gap between the two edges. Artwork outside it (lashes,
// lips) moves with its respective edge and keeps its original thickness.
fn close_gap(y: f64, rect: Rect, [top, bottom]: [f64; 2], seam: f64, open: f64) -> f64 {
    let edge = y.clamp(rect.y + top * rect.h, rect.y + bottom * rect.h);
    y + (seam - edge) * (1. - open)
}

pub fn deform(a: &Avatar, p: &Params) -> Vec<Pose> {
    let l = &a.landmarks;
    let t = &a.tuning;
    let f = l.face_width;
    let [cx, cy] = l.head_center;
    let [bx, by] = l.body_pivot;
    let [mx, my] = l.mouth;
    let hip = [bx, by + HIP * f];
    let stride = crate::stride::Stride::new(a, p, hip);
    let theta = p[BODY_ROLL] * BODY_ANGLE;
    let rotation = angle(theta);
    let breath = p[BREATH] - 0.5;
    let expand = |x: f64| bx + (x - bx) * (1. + BREATH_WIDTH * breath);
    let body = |[x, y]: Point| {
        let weight = ((hip[1] - y) / (HIP * f)).clamp(0., WEIGHT_MAX);
        rot(
            [
                bx + (x - bx) * (1. - BODY_NARROW * p[BODY_YAW].abs())
                    + p[BODY_YAW] * BODY_SHIFT * f * weight,
                y - breath * BREATH_RISE * f * weight,
            ],
            hip,
            rotation,
        )
    };
    let [px, py] = l.head_pivot;
    let [hx, hy] = body(l.head_pivot);
    let roll = angle(p[HEAD_ROLL] * t.roll_degrees + theta);
    let rigid = |q: Point| {
        let [x, y] = rot(q, l.head_pivot, roll);
        [
            x + hx - px + p[HEAD_YAW] * HEAD_SHIFT[0] * f,
            y + hy - py - p[HEAD_PITCH] * HEAD_SHIFT[1] * f,
        ]
    };
    let (sy, cyaw) = angle(p[HEAD_YAW] * t.yaw_degrees);
    // On the near side a short sideburn exposes the cheek all the way to
    // the ear. Keep that edge attached as the front of the face turns.
    let near = if sy > 0. { Side::Left } else { Side::Right };
    let exposed_ear = !a.cat_ears
        && a.parts.iter().any(|p| p.role == Neck)
        && a.parts.iter().any(|p| p.role == Ear && p.side == near)
        && !a
            .parts
            .iter()
            .any(|p| p.role == HairSide && p.side == near && p.rect.y + p.rect.h >= l.chin[1]);
    let (sp, cp) = angle(p[HEAD_PITCH] * t.pitch_degrees);
    let dome = |[x, y]: Point| {
        let u = ((x - cx) / (DOME[0] * f)).powi(2) + ((y - cy) / (DOME[1] * f)).powi(2);
        f * (1. - u).max(0.)
    };
    let chin_shift = t.yaw_height * dome(l.chin) * sy;
    // The chin also rises when looking up. Keep the neck's painted jawline
    // beneath the face as the head pitches independently of the chest.
    let chin_rise = ((l.chin[1] - cy) * (1. - cp) + dome(l.chin) * DOME[2] * sp).max(0.);
    let collar_lift = COLLAR_LIFT * chin_shift.abs() + 1.5 * chin_rise;
    let has_open = a.parts.iter().any(|r| r.role == MouthOpen);
    let lips = a
        .parts
        .iter()
        .find(|r| r.role == MouthClosed)
        .map(|r| r.rect);
    let m = p[MOUTH_OPEN];
    let show_open = m > MOUTH_SWITCH;
    let opening = m * (1. + SPEECH_OPEN * (1. - m)) * t.mouth_open_scale;
    a.parts
        .iter()
        .map(|part| {
            let r = part.rect;
            let role = part.role;
            let side = (part.side == Side::Right) as usize;
            let leg = stride
                .as_ref()
                .filter(|_| role == Leg)
                .map(|s| s.leg(part, side));
            let joined = stride
                .as_ref()
                .zip(part.joined.as_ref())
                .map(|(s, rig)| (rig, s.joined(rig)));
            let sign = if side == 0 { 1. } else { -1. };
            let find = |role| {
                a.parts
                    .iter()
                    .find(|q| q.side == part.side && q.role == role)
                    .map(|q| q.rect)
            };
            let eye = find(EyeWhite).or_else(|| find(Iris)).unwrap_or(r);
            let closed = find(EyeClosed);
            let lid = closed.map_or(eye.y + LID * eye.h, |r| r.y + r.h / 2.);
            let o = p[EYE_OPEN_L + side] * (1. - p[BLINK]);
            let shut = closed.is_some() && o <= EYE_SWITCH;
            let opacity = part.opacity
                * match role {
                    EyeWhite | Iris | EyeLine if shut => 0.,
                    EyeClosed if !shut => 0.,
                    MouthClosed if has_open && show_open => 0.,
                    MouthOpen if !show_open => 0.,
                    _ => 1.,
                };
            let local = angle(
                sign * match role {
                    Ear if a.cat_ears => {
                        let lift = p[EAR_L + side];
                        let degrees = if lift < 0. { 34. } else { 18. };
                        lift * degrees + sign * 10. * p[SWAY_EXTRA]
                    }
                    Arm => p[ARM_L + side] * ARM_SWING,
                    Brow => p[BROW_TILT_L + side] * BROW_ROT,
                    _ => 0.,
                },
            );
            let vertices = part
                .grid
                .iter()
                .enumerate()
                .map(|(i, &q0)| {
                    if role == Leg {
                        return match (&stride, &leg) {
                            (Some(s), Some(l)) => l.vertex(s, part, q0),
                            _ => q0,
                        };
                    }
                    let [x, y] = q0;
                    let mut q = q0;
                    match role {
                        Torso => q[0] = expand(x),
                        Ear if a.cat_ears => {
                            // The root runs diagonally down the hairline. Rotate
                            // the tip as a unit and leave the buried edge fixed.
                            let root = [r.x + 0.5 * r.w, r.y + 0.65 * r.h];
                            let tip = (root[1] - y) / r.h + sign * (root[0] - x) / r.w;
                            q = blend(q, rot(q, root, local), smooth(-0.15, 0.95, tip));
                        }
                        Arm => {
                            let swung = rot(q, part.anchor, local);
                            q = if let Some(seam) = part.seam_x {
                                // The sleeve and torso share artwork along this edge.
                                // Keep it attached through arm motion and breathing.
                                let outer = if part.side == Side::Left {
                                    r.x
                                } else {
                                    r.x + r.w
                                };
                                let [sx, sy] = blend(q, swung, smooth(seam, outer, x));
                                [expand(sx), sy]
                            } else if let Some(seam) = part.seam_y {
                                // Keep the shoulder attached, then let the free sleeve
                                // and hand swing together without stretching the fingers.
                                let end = (seam + f).min(r.y + r.h);
                                let [sx, sy] = blend(q, swung, smooth(seam, end, y));
                                [expand(sx), sy]
                            } else {
                                swung
                            };
                        }
                        Brow => {
                            q = rot(q, part.anchor, local);
                            q[1] -= p[BROW_RAISE_L + side] * BROW_RISE * f;
                        }
                        Iris | EyeLine | EyeWhite => {
                            if role == Iris {
                                q[0] += p[GAZE_X] * t.gaze_x * eye.w;
                                q[1] -= p[GAZE_Y] * t.gaze_y * eye.h;
                            }
                            // A masked iris stays round behind the moving eyelids.
                            let open = if closed.is_some() { o } else { o.max(EYE_MIN) };
                            if role == Iris && part.clip.is_some() {
                                let center = r.y + r.h / 2.;
                                q[1] +=
                                    IRIS_FOLLOW * (lid + LID_CURVE * eye.h - center) * (1. - open);
                            } else {
                                let across = (2. * (x - eye.x) / eye.w - 1.).clamp(-1., 1.);
                                let seam = lid + LID_CURVE * eye.h * (1. - across.powi(2));
                                q[1] = close_gap(q[1], eye, t.eye_gap, seam, open);
                            }
                        }
                        MouthOpen | MouthClosed => {
                            let u = (x - r.x) / r.w;
                            let corner = (2. * u - 1.).powi(2);
                            let wide = p[MOUTH_WIDE];
                            let rest_x = |x: f64| mx + (x - mx) * (1. + MOUTH_WIDTH[0] * wide);
                            if role == MouthClosed {
                                q[0] = rest_x(x);
                            } else {
                                let full = mx + (x - mx) * (1. + MOUTH_WIDTH[1] * wide);
                                // Match both corners and the lip line at the change of artwork.
                                let (rest, lip) = lips.map_or((full, my), |c| {
                                    (
                                        rest_x(c.x + u * c.w),
                                        c.y + (t.lip_line - t.lip_curve * corner) * c.h,
                                    )
                                });
                                q[0] = rest + (full - rest) * m;
                                q[1] = match part.closed_y.get(i) {
                                    Some(&rest) => rest + (y - rest) * opening,
                                    None => close_gap(y, r, t.mouth_gap, lip, opening),
                                };
                            }
                            q[1] -= p[MOUTH_SMILE] * SMILE * f * corner;
                        }
                        Head => q[1] += p[MOUTH_OPEN] * t.jaw_drop * f * smooth(my, l.chin[1], y),
                        _ => {}
                    }
                    if let Some(s) = part.sway {
                        let ay = part.anchor[1];
                        let (dir, len) = if s.direction == Direction::Down {
                            (1., r.y + r.h - ay)
                        } else {
                            (-1., ay - r.y)
                        };
                        if len > 0. {
                            let dx = p[SWAY_FRONT + s.channel as usize]
                                * s.amount
                                * f
                                * unit(dir * (y - ay) / len).powi(2);
                            q[0] += dx;
                            q[1] -= dir * TIP_LIFT * dx.abs();
                        }
                    }
                    let posed = match role {
                        Torso | BodyExtra => {
                            let moved = body(q);
                            match t.fixed_from_y {
                                Some(end) => blend(moved, q0, smooth(hip[1], end, y)),
                                None => moved,
                            }
                        }
                        Arm => body(q),
                        Neck => {
                            let (start, end, upper) = if let Some(seam) = part.seam_y {
                                // Fitted shirts expose the neck through a fixed opening.
                                // Hide the painted jaw under the head by extending the neck
                                // upward, keeping its sides inside the collar.
                                let row = r.h / part.mesh.rows as f64;
                                let (start, seam) =
                                    match part.collar_y.get(i % (part.mesh.cols + 1)) {
                                        Some(&end) => ((end - 0.5 * row).min(l.chin[1]), end),
                                        None => (seam - 0.5 * row, seam),
                                    };
                                (start.max(r.y), seam, [q[0], q[1] - collar_lift])
                            } else {
                                (
                                    r.y + NECK[0] * r.h,
                                    r.y + NECK[1] * r.h,
                                    [q[0] + chin_shift, q[1]],
                                )
                            };
                            let base = if part.seam_y.is_some() {
                                [expand(x), y]
                            } else {
                                q
                            };
                            blend(body(base), rigid(upper), 1. - smooth(start, end, y))
                        }
                        _ => {
                            let dome = dome(q);
                            let d = part.depth;
                            let z = |height: f64| {
                                if d >= 0. {
                                    dome * height + d * DEPTH * f
                                } else {
                                    d * (dome * height + DEPTH * f)
                                }
                            };
                            let mut turned_x = cx + (q[0] - cx) * cyaw + z(t.yaw_height) * sy;
                            if role == Head && exposed_ear {
                                let cheek = smooth(0.16 * f, 0.45 * f, (cx - x) * sy.signum());
                                turned_x += (q[0] - turned_x) * cheek;
                            }
                            let head = rigid([turned_x, cy + (q[1] - cy) * cp - z(DOME[2]) * sp]);
                            if matches!(role, HairBack | HairSide) {
                                blend(
                                    body(q),
                                    head,
                                    1. - smooth(
                                        l.chin[1] + HAIR[0] * f,
                                        l.chin[1] + HAIR[1] * f,
                                        y,
                                    ),
                                )
                            } else {
                                head
                            }
                        }
                    };
                    let Some(s) = &stride else { return posed };
                    let upper = s.upper(part, side, posed);
                    if let Some((rig, legs)) = &joined {
                        let weight = smooth(rig.start - 0.28 * f, rig.start + 0.68 * f, y);
                        if weight > 0. {
                            let leg = &legs[usize::from(x >= rig.split)];
                            return blend(upper, leg.vertex(s, part, q0), weight);
                        }
                    }
                    upper
                })
                .collect();
            Pose { vertices, opacity }
        })
        .collect()
}
