//! Bind the bottom of Ito's three-view mesh to the posed blouse and sleeves.
//! The front painting and the rig use the same canvas coordinates.
use super::{P, ease};
use crate::{
    avatar::{Avatar, Part, Role, Side},
    deform::Pose,
    params::Params,
    stride::Stride,
};

pub(super) struct Surface<'a> {
    pub(super) part: &'a Part,
    pub(super) pose: &'a Pose,
}

impl Surface<'_> {
    // Sample displacement, not position: outlying silhouette guides can
    // extend beyond the cropped texture without folding over its border.
    pub(super) fn displacement(&self, p: P) -> P {
        let rect = self.part.rect;
        let mesh = self.part.mesh;
        let uv = |x: f32, origin: f64, length: f64, count: usize| {
            let t = ((x as f64 - origin) / length).clamp(0., 1.) * count as f64;
            let i = (t as usize).min(count - 1);
            (i, (t - i as f64) as f32)
        };
        let (x, u) = uv(p.0, rect.x, rect.w, mesh.cols);
        let (y, v) = uv(p.1, rect.y, rect.h, mesh.rows);
        let delta = |index: usize| {
            let [x, y] = self.part.grid[index];
            let [a, b] = self.pose.vertices[index];
            P((a - x) as f32, (b - y) as f32)
        };
        let row = |j| {
            let i = j * (mesh.cols + 1) + x;
            delta(i) * (1. - u) + delta(i + 1) * u
        };
        row(y) * (1. - v) + row(y + 1) * v
    }
}

pub(super) struct Body<'a> {
    pub(super) torso: Surface<'a>,
    arms: [Surface<'a>; 2],
    pub(super) offset: P,
    pub(super) depth: f32,
}

impl<'a> Body<'a> {
    // All heights are in Ito's front canvas. Finish matching the moving
    // blouse before cross-fading into the articulated waist and forearms.
    pub const CHEST: f32 = 570.;
    pub const JOIN: f32 = 930.;
    pub const WAIST: f32 = 1000.;

    pub fn new(avatar: &'a Avatar, poses: &'a [Pose], p: &Params) -> Option<Self> {
        let surface = |role, side| {
            let (part, pose) = avatar
                .parts
                .iter()
                .zip(poses)
                .find(|(part, _)| part.role == role && part.side == side)?;
            Some(Surface { part, pose })
        };
        let (k, [dx, dy]) = Stride::new(avatar, p).map_or((1., [0., 0.]), |s| s.upper_motion());
        let [x, y] = Stride::hip(avatar);
        Some(Self {
            torso: surface(Role::Torso, Side::None)?,
            arms: [
                surface(Role::Arm, Side::Left)?,
                surface(Role::Arm, Side::Right)?,
            ],
            offset: P(
                (x * (1. - k) + dx * k) as f32,
                (y * (1. - k) + dy * k) as f32,
            ),
            depth: k as f32,
        })
    }
    pub fn legs(&self, p: &Params) -> Option<crate::raster::Split<'a>> {
        super::legs::split(&self.torso, p)
    }
    pub fn projection(&self, (scale, tx, ty): (f64, f64, f64)) -> (f64, f64, f64) {
        (
            scale * self.depth as f64,
            tx + scale * self.offset.0 as f64,
            ty + scale * self.offset.1 as f64,
        )
    }
    pub fn bind(&self, front: P, turned: P) -> P {
        let amount = Self::weight(front.1);
        if amount == 0. {
            return turned;
        }
        let arm = &self.arms[usize::from(front.0 > 764.)];
        let sleeve = ease(((front.0 - 764.).abs() - 166.) / 34.);
        let delta =
            self.torso.displacement(front) * (1. - sleeve) + arm.displacement(front) * sleeve;
        // Positions in the articulated model already include the step. Undo
        // that global transform here, as the portrait camera applies it once.
        let target = (front + delta - self.offset) * (1. / self.depth);
        turned * (1. - amount) + target * amount
    }
    pub fn weight(y: f32) -> f32 {
        ease((y - Self::CHEST) / (Self::JOIN - Self::CHEST))
    }
}
