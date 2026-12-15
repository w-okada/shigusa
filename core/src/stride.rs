// Front-facing perspective. Hip and ankle positions determine the bent knee
// in the sagittal plane, then the mesh follows the thigh, shin and shoe.
use crate::{
    avatar::{Avatar, Part, Point, Role},
    params::*,
};

// Camera distance is measured in face widths.
pub(crate) fn perspective(distance: f64) -> f64 {
    1. / (1. + distance / 18.)
}

pub(crate) struct Stride {
    center: Point,
    shift: f64,
    rise: f64,
    unit: f64,
    distance: f64,
    step: [f64; 2],
    lift: [f64; 2],
    inset: [f64; 2],
    turn: f64,
}

impl Stride {
    pub fn hip(a: &Avatar) -> Point {
        let [x, y] = a.landmarks.body_pivot;
        [x, y + crate::constants::HIP * a.landmarks.face_width]
    }
    pub fn new(a: &Avatar, p: &Params) -> Option<Self> {
        if p[LEG_L..].iter().all(|&v| v == 0.) || !a.can_walk() {
            return None;
        }
        let f = a.landmarks.face_width;
        let lift = [p[KNEE_L], p[KNEE_R]];
        let swing = lift[0].max(lift[1]);
        Some(Self {
            center: Self::hip(a),
            shift: p[SHIFT] * f * 0.23,
            rise: f * p[WALK_WEIGHT] * (0.17 * swing - 0.18),
            unit: f,
            distance: p[DISTANCE],
            step: [p[LEG_L], p[LEG_R]],
            lift,
            inset: [p[INSET_L], p[INSET_R]].map(|v| v * a.tuning.walk_inset_scale),
            turn: p[WALK_TURN],
        })
    }
    fn magnification(&self, z: f64) -> f64 {
        perspective(self.distance - z / self.unit)
    }
    fn project(&self, [x, y]: Point, z: f64) -> Point {
        let [cx, cy] = self.center;
        let k = self.magnification(z);
        [cx + (x - cx) * k, cy + (y - cy) * k]
    }
    // Head and chest share the z=0 plane. The camera can follow this
    // translation while keeping the same perspective as the leg mesh.
    pub fn upper_motion(&self) -> (f64, Point) {
        (self.magnification(0.), [self.shift, -self.rise])
    }
    pub fn upper(&self, part: &Part, side: usize, [mut x, mut y]: Point) -> Point {
        let f = self.unit;
        let [cx, cy] = self.center;
        let mut z = 0.;
        if part.role == Role::Torso && y > cy {
            let hem = ((y - cy) / (part.rect.y + part.rect.h - cy))
                .clamp(0., 1.)
                .powi(2);
            let right = (0.5 + (x - cx) / (1.5 * f)).clamp(0., 1.);
            let across = |v: [f64; 2]| v[0] + right * (v[1] - v[0]);
            let lift = across(self.lift);
            x -= hem * self.shift * 0.48;
            y -= hem * f * lift * 0.27;
            z = hem * f * (across(self.step) * 0.26 + lift * 0.42);
        } else if part.role == Role::Arm {
            let reach = ((y - part.anchor[1])
                / (part.rect.y + part.rect.h - part.anchor[1]).max(1.))
            .clamp(0., 1.);
            let swing = if side == 0 { -self.turn } else { self.turn };
            z = f * reach * swing * 0.88;
            y -= f * reach * swing * swing * 0.26;
        }
        self.project([x + self.shift, y - self.rise], z)
    }
    pub fn leg(&self, part: &Part, side: usize) -> LegPose {
        self.solve(
            part.anchor,
            part.ankle_y.unwrap(),
            side,
            self.inset[side],
            self.lift[side],
        )
    }
    pub fn joined(&self, rig: &crate::fit::JoinedLegs) -> [LegPose; 2] {
        let knee = (self.center[1] + rig.ankle) * 0.5;
        std::array::from_fn(|side| {
            // The shoes share a mesh. Limit inward travel to keep their order.
            self.solve(
                [rig.centers[side], knee],
                rig.ankle,
                side,
                self.inset[side].min(0.12),
                self.lift[side] * rig.lift_scale,
            )
        })
    }
    fn solve(&self, [kx, ky]: Point, ay: f64, side: usize, inset: f64, lift: f64) -> LegPose {
        let hip = self.center[1];
        let thigh = ky - hip;
        let shin = ay - ky;
        let foot_z = self.step[side] * self.unit;
        let foot_y = ay - self.unit * lift * 0.58;
        let dy = foot_y - (hip - self.rise);
        let length = dy.hypot(foot_z).max(0.001);
        let along =
            ((thigh * thigh - shin * shin + length * length) / (2. * length)).clamp(0., thigh);
        let bend = (thigh * thigh - along * along).max(0.).sqrt();
        let knee_y = hip - self.rise + (dy * along - foot_z * bend) / length;
        let knee_z = (foot_z * along + dy * bend) / length;
        let inset = (self.center[0] - kx) * inset;
        let inward = (self.center[0] - kx - inset) * 0.21 * lift;
        LegPose {
            anchor: [kx, ky],
            ankle: ay,
            knee: [
                kx + self.shift * 0.46 + inward + inset * 0.68,
                knee_y,
                knee_z,
            ],
            foot: [kx + inward + inset, foot_y, foot_z],
            lift,
        }
    }
}
pub(crate) struct LegPose {
    anchor: Point,
    ankle: f64,
    knee: [f64; 3],
    foot: [f64; 3],
    lift: f64,
}
impl LegPose {
    pub fn vertex(&self, s: &Stride, part: &Part, [x, y]: Point) -> Point {
        let [kx, ky] = self.anchor;
        let ay = self.ankle;
        let [nx, ny, nz] = self.knee;
        let [fx, fy, fz] = self.foot;
        let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
        let (px, py, z) = if y <= ky {
            let t = (y - s.center[1]) / (ky - s.center[1]);
            (
                mix(kx + s.shift, nx, t),
                mix(s.center[1] - s.rise, ny, t),
                nz * t,
            )
        } else if y < ay {
            let t = (y - ky) / (ay - ky);
            (mix(nx, fx, t), mix(ny, fy, t), mix(nz, fz, t))
        } else {
            // Keep planted shoes rigid. Tip the toes down as the heel lifts.
            let t = (y - ay) / (part.rect.y + part.rect.h - ay);
            (
                fx,
                fy + (y - ay) * (1. + 0.12 * self.lift),
                fz - 0.26 * s.unit * self.lift * t,
            )
        };
        s.project([x - kx + px, py], z)
    }
}
