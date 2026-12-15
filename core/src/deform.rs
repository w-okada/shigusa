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

const LAYER_CHIN_SHIFT: f64 = 0.15;

// Interpolate the frontal artwork towards a three-quarter pose. The target
// offsets and widths were measured on the 45° reference and normalized by
// face width. Project after expression, gaze and lip motion, before head roll.
struct HeadTurn<'a> {
    avatar: &'a Avatar,
    sin: f64,
    cos: f64,
    progress: f64,
    depth: f64,
    // layers-v1 projects separate facial features onto a registered skin.
    layered: bool,
}

impl<'a> HeadTurn<'a> {
    fn new(avatar: &'a Avatar, degrees: f64) -> Self {
        let (sin, cos) = angle(degrees);
        let progress = sin / MAX_YAW_DEGREES.to_radians().sin();
        // Limit custom depth so the far eye cannot pass the temple.
        let depth = (progress * avatar.tuning.yaw_height / DEFAULT_YAW_HEIGHT).clamp(-1., 1.);
        Self {
            avatar,
            sin,
            cos,
            progress,
            layered: avatar
                .parts
                .iter()
                .any(|part| part.role == Head && part.turns.is_some()),
            depth,
        }
    }

    fn project(&self, [x, y]: Point, part: &Part, eye: Rect) -> f64 {
        let l = &self.avatar.landmarks;
        let f = l.face_width;
        let [cx, cy] = l.head_center;
        let u = (x - cx) / f;
        let v = (y - cy) / f;
        let turn = self.progress;
        let across = u * turn.signum();
        let far = (part.side == Side::Right) == (turn > 0.);
        let dx = match part.role {
            EyeWhite | EyeClosed | Iris | EyeLine | Brow => {
                // One pivot for the entire eye stack, including the clipping mask.
                let pivot = eye.x + eye.w * 0.5;
                let offset = (x - pivot) / f;
                let (shift, width) = if self.layered {
                    // Rotate the measured eye centers together. Their spacing
                    // contracts by cos(yaw) regardless of the original eye gap.
                    let center = (pivot - cx) / f;
                    (
                        0.175 * self.depth - center * (1. - self.cos),
                        if far { 0.64 } else { 0.94 },
                    )
                } else {
                    let (shift, width) = if far { (0.188, 0.53) } else { (0.325, 0.94) };
                    (shift * self.depth, width)
                };
                shift - offset * (1. - width) * turn.abs()
            }
            Nose if self.layered => {
                // Leave the bridge between the eyes and let the tip lead.
                let t = (y - part.rect.y) / part.rect.h;
                let tip = smooth(0.12, 0.73, t) * smooth(1., 0.73, t);
                let relief = (0.15 * part.rect.w / f).min(0.046);
                (0.212 + relief * tip) * self.depth - (1. - self.cos) * u
            }
            Nose => 0.366 * self.depth - 0.22 * turn.abs() * u,
            MouthOpen | MouthClosed => {
                let (travel, compression) = if self.layered {
                    (0.192, 0.72)
                } else {
                    (0.29, 1.)
                };
                travel * self.depth - (x - l.mouth[0]) / f * (1. - self.cos) * compression
            }
            Head if self.layered => {
                // The registered skin keeps the frontal contour. Ease into
                // the narrower jaw without dragging the cheek past the ear.
                let jaw = smooth(0.1, (l.chin[1] - cy) / f, v);
                let crown = smooth(-0.86, -0.24, v);
                let central = (1. - (u / 0.46).powi(2)).max(0.);
                let cheek = 0.08 * central * central + 0.043 - 0.015 * across;
                let chin = LAYER_CHIN_SHIFT - 0.25 * across;
                self.depth * crown * (cheek * (1. - jaw) + chin * jaw)
            }
            Head => {
                // Keep the cheek next to the near ear and taper towards the chin.
                let jaw = smooth(0.12, (l.chin[1] - cy) / f, v);
                let crown = 1. - smooth(0.15, 0.95, -v);
                let central = (1. - (u / 0.54).powi(2)).max(0.);
                let cheek = 0.16 * central + 0.047 + 0.036 * smooth(-0.4, 0.4, across);
                self.depth * crown * (cheek * (1. - jaw) + (0.245 - 0.20 * across) * jaw)
            }
            Ear if self.avatar.cat_ears => -u * (1. - self.cos) * 0.60 + turn * 0.06,
            Ear if far => -u * 0.24 * turn.abs(),
            Ear if self.layered => 0.027 * turn,
            Ear => 0.05 * turn,
            HairBack => -0.06 * turn,
            HairSide if self.layered && !far => turn * (0.039 + 0.088 * smooth(-0.1, 0.57, v)),
            HairSide if !far => turn * (-0.145 + 0.26 * smooth(-0.05, 0.78, v)),
            HairSide | HairFront | HeadExtra => {
                // Wrap the far lock around the temple, clear of the visible eye.
                let (edge, center, slope) = if self.layered {
                    (-0.052, 0.198, 0.39)
                } else {
                    (-0.10, 0.30, 0.45)
                };
                let shift = if across < 0. {
                    edge + (center - edge) * smooth(-0.5, 0., across)
                } else {
                    center - slope * across
                };
                turn * shift * smooth(-1.12, -0.24, v)
            }
            _ => unreachable!("only head layers use the three-quarter projection"),
        };
        x + dx * f
    }
}

// Give overlapping hair layers a common surface at the temples. Use the
// resting grid for the blend weights so swaying tips don't move the seam.
fn temple_depth(a: &Avatar, role: Role, [x, y]: Point, yaw: f64, depth: Point) -> Point {
    let [cx, cy] = a.landmarks.head_center;
    let f = a.landmarks.face_width;
    let u = ((x - cx) / f).abs();
    let v = (y - cy) / f;
    let zone = smooth(-0.97, -0.44, v) * (1. - smooth(0.22, 0.70, v));
    let near = smooth(0., 0.25, (cx - x) / f * yaw);
    let edge = match role {
        HairBack => 0.42 + 0.58 * smooth(0., 0.49, u),
        Ear => near,
        _ => smooth(0.18, 0.40, u),
    };
    // Keep the root of the near ear just underneath the cheek.
    let overlap = if role == Ear { 0.037 } else { 0. };
    let surface = (0.255 + 0.58 * (0.49 - u)).clamp(0.055, 0.48);
    let shared = f * (surface + overlap - 0.105 * near);
    blend(depth, [shared, shared * 0.8], zone * edge)
}

pub fn deform(a: &Avatar, p: &Params) -> Vec<Pose> {
    deform_impl::<true>(a, p, &a.parts)
}

/// Original dome projection and flat torso, using only frontal layers.
pub fn deform_classic(a: &Avatar, p: &Params) -> Vec<Pose> {
    deform_impl::<false>(a, p, &a.parts)
}

// Give the keyed head a moving attachment surface with the same pitch, roll,
// jaw and stride as the normal mesh. Its own landmarks already apply yaw.
pub(crate) fn head_surface(a: &Avatar, p: &Params, head: &Part) -> Pose {
    let mut local = *p;
    local[HEAD_YAW] = 0.;
    deform_impl::<true>(a, &local, std::slice::from_ref(head))
        .pop()
        .unwrap()
}

// Specialize the vertex loops once per projection, sharing expression and gait.
fn deform_impl<const WIDE: bool>(a: &Avatar, p: &Params, parts: &[Part]) -> Vec<Pose> {
    let l = &a.landmarks;
    let t = &a.tuning;
    let f = l.face_width;
    let [cx, cy] = l.head_center;
    let [bx, by] = l.body_pivot;
    let [mx, my] = l.mouth;
    let hip = crate::stride::Stride::hip(a);
    let stride = crate::stride::Stride::new(a, p);
    let theta = p[BODY_ROLL] * BODY_ANGLE;
    let rotation = angle(theta);
    let breath = p[BREATH] - 0.5;
    let expand = |x: f64| bx + (x - bx) * (1. + BREATH_WIDTH * breath);
    // A rounded rib cage: the placket moves in front of the far shoulder.
    // Keep the spine independent of that surface, so the head can face the
    // camera while the chest turns. All distances are in face widths.
    let body_yaw = p[BODY_YAW].clamp(-1., 1.);
    let (body_sin, body_cos) = angle(body_yaw * MAX_YAW_DEGREES);
    // Ease the twist out through the waist. A hard stop at the hip kinks
    // long skirts and can pull the hands behind the fabric.
    let twist = |y| 1. - smooth(by + 0.55 * f, hip[1] + 0.32 * f, y);
    let spine = |[x, y]: Point| {
        let weight = ((hip[1] - y) / (HIP * f)).clamp(0., WEIGHT_MAX);
        let (width, shift) = if WIDE {
            (1. - 0.54 * (1. - body_cos) * twist(y), BODY_SHIFT)
        } else {
            (
                1. - CLASSIC_BODY_NARROW * body_yaw.abs(),
                CLASSIC_BODY_SHIFT,
            )
        };
        rot(
            [
                bx + (x - bx) * width + body_yaw * shift * f * weight,
                y - breath * BREATH_RISE * f * weight,
            ],
            hip,
            rotation,
        )
    };
    let body = |[x, y]: Point| {
        if !WIDE {
            return spine([x, y]);
        }
        let u = (x - bx) / f;
        let front = 1. / (1. + 1.65 * u * u);
        let depth = 0.18 + 0.38 * smooth(l.chin[1], by + 0.53 * f, y);
        spine([x + f * body_sin * front * depth * twist(y), y])
    };
    let [px, py] = l.head_pivot;
    let [hx, hy] = spine(l.head_pivot);
    let input = p[HEAD_YAW].clamp(-1., 1.);
    let (yaw, degrees) = if WIDE {
        let yaw = input * t.yaw_degrees / MAX_YAW_DEGREES;
        (yaw, yaw * MAX_YAW_DEGREES)
    } else {
        (input, input * t.classic_yaw_degrees())
    };
    let roll = angle(p[HEAD_ROLL] * t.roll_degrees + theta);
    let rigid = |q: Point| {
        let [x, y] = rot(q, l.head_pivot, roll);
        [
            x + hx - px + yaw * HEAD_SHIFT[0] * f,
            y + hy - py - p[HEAD_PITCH] * HEAD_SHIFT[1] * f,
        ]
    };
    let turn = HeadTurn::new(a, degrees);
    let yaw_height = if WIDE {
        t.yaw_height
    } else {
        t.classic_yaw_height.unwrap_or(t.yaw_height)
    };
    // Classic projection keeps a short sideburn attached to the near cheek.
    let near = if turn.sin > 0. {
        Side::Left
    } else {
        Side::Right
    };
    let exposed_ear = !WIDE
        && !a.join_temples
        && !a.cat_ears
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
    let chin_shift = if WIDE && turn.layered {
        LAYER_CHIN_SHIFT * f * turn.depth
    } else if WIDE {
        0.23 * f * turn.depth
    } else {
        yaw_height * dome(l.chin) * turn.sin
    };
    // Stretch the V-shaped neck edge under the jaw. Moving it sideways with
    // the chin exposes the background when the shoulders turn the other way.
    // The keyed jaw rotates around the neck. Its shorter travel needs
    // less lift to hide the old outline and preserve the painted shadow.
    let lift = if WIDE && a.keyed.is_some() {
        0.66
    } else {
        COLLAR_LIFT
    };
    let neck_lift = lift * chin_shift.abs();
    // The chin also rises when looking up. Keep the neck's painted jawline
    // beneath the face as the head pitches independently of the chest.
    let chin_rise = ((l.chin[1] - cy) * (1. - cp) + dome(l.chin) * DOME[2] * sp).max(0.);
    let collar_lift = neck_lift + 1.5 * chin_rise;
    let has_open = a.parts.iter().any(|r| r.role == MouthOpen);
    let lips = a
        .parts
        .iter()
        .find(|r| r.role == MouthClosed)
        .map(|r| r.rect);
    let m = p[MOUTH_OPEN];
    let show_open = m > MOUTH_SWITCH;
    let opening = m * (1. + SPEECH_OPEN * (1. - m)) * t.mouth_open_scale;
    parts
        .iter()
        .map(|part| {
            let r = part.rect;
            let role = part.role;
            let join =
                !WIDE && a.join_temples && matches!(role, HairFront | HairSide | HairBack | Ear);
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
                        // Some rear layers repeat the crown of the painted head.
                        // Tuck that outline inside the silhouette, keeping the nape fixed.
                        HairBack if WIDE => {
                            if let Some(head) = &a.keyed {
                                let inset =
                                    head.crown_inset * smooth(0.43, 0.2, (x - cx).abs() / f);
                                q[1] += (r.y + r.h - y) * inset;
                            }
                        }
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
                                // Turn the gaze inside the mask before foreshortening.
                                // Ease off as explicit gaze takes over, or the iris
                                // can disappear behind the far corner of the eye.
                                let gaze = p[GAZE_X];
                                let follow = if WIDE {
                                    0.12 * turn.depth * (1. - 0.75 * gaze.abs())
                                } else {
                                    0.
                                };
                                q[0] += (gaze * t.gaze_x + follow) * eye.w;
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
                                    if WIDE {
                                        [q[0] + 0.20 * chin_shift, q[1] - neck_lift]
                                    } else {
                                        [q[0] + chin_shift, q[1]]
                                    },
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
                            let depths = [z(yaw_height), z(DOME[2])];
                            let [depth, pitch] = if join {
                                temple_depth(a, role, q0, yaw, depths)
                            } else {
                                depths
                            };
                            let turned_x = if WIDE && role != FaceExtra {
                                turn.project(q, part, eye)
                            } else {
                                let mut x1 = cx + (q[0] - cx) * turn.cos + depth * turn.sin;
                                if role == Head && exposed_ear {
                                    let cheek =
                                        smooth(0.16 * f, 0.45 * f, (cx - x) * turn.sin.signum());
                                    x1 += (q[0] - x1) * cheek;
                                }
                                x1
                            };
                            let head = rigid([turned_x, cy + (q[1] - cy) * cp - pitch * sp]);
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
