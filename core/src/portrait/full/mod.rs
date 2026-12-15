//! Ito v2. The standing key drawings share a front-view mesh. Each leg
//! has its own UVs below the hem and follows the existing walking pose.
mod mesh;
use super::{Body, Image, P, cross, ease, mix};
use crate::{
    params::*,
    raster::{self, Settings},
    stride::perspective,
};

const CX: f32 = 764.;
pub(super) const JOIN: f32 = 794.;
pub(super) const END: f32 = 864.;

pub(super) struct Full {
    sides: [Image; 2],
    panels: [[mesh::Panel; 3]; 2],
}

struct Step {
    offset: P,
    lean: f32,
    breath: f32,
    sway: f32,
    arms: [f32; 2],
    walk: f32,
    yaw: f32,
    depth: f32,
    swing: f32,
    lift: [f32; 2],
    knee: [P; 2],
    ankle: [P; 2],
    foot_scale: [f32; 2],
}
impl Step {
    fn new(body: &Body, p: &Params) -> Self {
        let sample = |y| [690., 840.].map(|x| body.torso.displacement(P(x, y)));
        Self {
            offset: body.offset,
            depth: body.depth,
            lean: (p[BODY_ROLL] * crate::constants::BODY_ANGLE).to_radians() as f32,
            breath: p[BREATH] as f32 - 0.5,
            sway: (p[SWAY_SIDE] + p[SWAY_BACK] + p[SWAY_FRONT]) as f32 * 2.,
            arms: [p[ARM_L] as f32, p[ARM_R] as f32],
            walk: p[WALK_WEIGHT] as f32,
            yaw: p[BODY_YAW].clamp(-1., 1.) as f32,
            swing: p[WALK_TURN] as f32,
            lift: [p[KNEE_L] as f32, p[KNEE_R] as f32],
            knee: sample(1930.),
            ankle: sample(2485.),
            foot_scale: [LEG_L, LEG_R].map(|leg| perspective(p[DISTANCE] - p[leg]) as f32),
        }
    }
    // Match the portrait's post-processing at the join and damp the
    // secondary motion towards the hips, leaving planted feet fixed.
    fn upper(&self, mut p: P) -> P {
        let w = 1. - ease((p.1 - 860.) / 525.);
        let x = p.0 - CX;
        let arm = self.arms[usize::from(x > 0.)]
            * ease((x.abs() - 125.) / 138.)
            * ease((p.1 - 650.) / 530.)
            * 36.;
        p.0 += w * (self.sway - self.lean * (p.1 - 1120.) + x * self.breath * 0.02 - arm);
        p.1 += w * (self.lean * x - 3. * self.breath);
        p * self.depth + self.offset
    }
    fn vertex(&self, a: P, b: P, leg: Option<usize>) -> Vertex {
        let t = self.yaw.abs();
        // Match the shoulder contours of the two separately painted portraits.
        let collar = 1. - ease((a.1 - 800.) / 265.);
        let x = if self.yaw < 0. {
            let placket = 1. - ease((a.0 - 764.).abs() / 225.);
            CX + (b.0 - 480.) * 1.59
                + collar * (7. + 32. * placket - 31. * ease((a.0 - 845.) / 190.))
        } else {
            CX + (b.0 - 461.) * 1.59 - 11. * collar * (1. - ease((a.0 - 530.) / 180.))
        };
        let side = P(x, 1065. + (b.1 - 635.) * 1.55);
        let rest = a.lerp(side, t);
        let top = self.upper(rest);
        let hip_weight = ease((a.0 - 610.) / 310.);
        let right = leg.map_or(hip_weight, |i| {
            mix(hip_weight, i as f32, ease((a.1 - 1828.) / 120.))
        });
        let (l, r) = (self.lift[0], self.lift[1]);
        let across = |values: [P; 2]| values[0].lerp(values[1], right);
        let knee = rest + across(self.knee) + P(51. * self.depth * self.yaw * mix(l, r, right), 0.);
        let hip = top.lerp(knee, 0.50);
        let knee = hip.lerp(knee, ease((a.1 - 1780.) / 190.));
        let mut dest = top.lerp(knee, ease((a.1 - 1420.) / 510.));
        if a.1 > 1930. {
            let i = leg.unwrap();
            let center = P([690., 840.][i], 2485.);
            let foot = center + self.ankle[i] + (rest - center) * self.foot_scale[i];
            dest = knee.lerp(foot, ((a.1 - 1930.) / 490.).clamp(0., 1.));
        }
        // The near hand covers the skirt in this key drawing. Move the nearby
        // folds along with the sleeve to keep the occlusion intact.
        let arm = ease(((a.0 - CX).abs() - 154.) / 164.)
            * ease((a.1 - 900.) / 610.)
            * (1. - ease((a.1 - 1530.) / 200.));
        let manual = self.arms[usize::from(a.0 > CX)] * (1. - self.walk) * 24.;
        dest.0 += arm * self.depth * (self.swing * (10. + 11. * t) - manual);
        dest.1 += arm * self.swing * self.depth * 10. * (1. - 2. * right);
        Vertex { a, b, dest }
    }
}

impl Full {
    pub(super) fn new(sides: [Image; 2]) -> Self {
        Self {
            sides,
            panels: [mesh::panels(), mesh::left_panels()],
        }
    }
    pub(super) fn render(
        &self,
        front: &Image,
        body: &Body,
        p: &Params,
        (scale, tx, ty): (f64, f64, f64),
        settings: Settings,
    ) -> Vec<u32> {
        let step = Step::new(body, p);
        let mut frame = vec![settings.bg; settings.width * settings.height];
        let near_index = usize::from(step.yaw < 0.);
        let [torso, near, far] = &self.panels[near_index];
        let mut triangles = Vec::new();
        let project = |mut v: Vertex| {
            v.dest = v.dest * scale as f32 + P(tx as f32, ty as f32);
            v
        };
        for (panel, leg) in [
            (far, Some(1 - near_index)),
            (near, Some(near_index)),
            (torso, None),
        ] {
            let cols = panel[0].len();
            let vertices: Vec<_> = panel
                .iter()
                .flatten()
                .map(|&(a, b)| project(step.vertex(a, b, leg)))
                .collect();
            for pair in vertices.windows(2 * cols).step_by(cols) {
                for i in 1..cols {
                    let (a, b, c, d) = (pair[i - 1], pair[i], pair[cols + i - 1], pair[cols + i]);
                    triangles.extend([[a, b, c], [b, d, c]]);
                }
            }
        }
        raster::bands(&mut frame, settings.width, settings.threads, |top, band| {
            let mut painter = Painter {
                textures: [front, &self.sides[near_index]],
                frame: band,
                t: step.yaw.abs(),
                top,
                width: settings.width,
            };
            for &triangle in &triangles {
                painter.triangle(triangle);
            }
        });
        frame
    }
}
#[derive(Clone, Copy)]
struct Vertex {
    a: P,
    b: P,
    dest: P,
}
struct Painter<'a> {
    textures: [&'a Image; 2],
    frame: &'a mut [u32],
    t: f32,
    width: usize,
    top: usize,
}
impl Painter<'_> {
    fn triangle(&mut self, [a, b, c]: [Vertex; 3]) {
        let e = b.dest - a.dest;
        let f = c.dest - a.dest;
        let area = cross(e, f);
        if area < 0.00001 {
            return;
        }
        let first = |x: f32| (x - 0.5).ceil() as usize;
        let x0 = first(a.dest.0.min(b.dest.0).min(c.dest.0));
        let y0 = first(a.dest.1.min(b.dest.1).min(c.dest.1)).max(self.top);
        let x1 = first(a.dest.0.max(b.dest.0).max(c.dest.0)).min(self.width);
        let y1 = first(a.dest.1.max(b.dest.1).max(c.dest.1))
            .min(self.top + self.frame.len() / self.width);
        for y in y0..y1 {
            for x in x0..x1 {
                let d = P(x as f32 + 0.5, y as f32 + 0.5) - a.dest;
                let u = cross(d, f) / area;
                let v = cross(e, d) / area;
                if u < -0.00001 || v < -0.00001 || u + v > 1.00001 {
                    continue;
                }
                let front = a.a + (b.a - a.a) * u + (c.a - a.a) * v;
                let turned = a.b + (b.b - a.b) * u + (c.b - a.b) * v;

                // The shoe straps and creases change direction in this view.
                // Bring them in early to avoid doubling their outlines.
                let detail = ease((front.1 - 2310.) / 140.)
                    .max(ease((front.1 - 810.) / 140.) * (1. - ease((front.1 - 1810.) / 110.)));
                let t = mix(ease(self.t), ease((self.t - 0.12) / 0.47), detail);
                let l = if t == 1. {
                    [0.; 4]
                } else {
                    self.textures[0].get(front - P(0.5, 0.5))
                };
                let r = if t == 0. {
                    [0.; 4]
                } else {
                    self.textures[1].get(turned - P(0.5, 0.5))
                };
                let alpha = mix(l[3], r[3], t);
                if alpha < 1. {
                    continue;
                }
                let coverage = mix(alpha / 255., ease((alpha - 55.) / 145.), 4. * t * (1. - t));
                let dst = &mut self.frame[(y - self.top) * self.width + x];
                let bg = dst.to_le_bytes();
                let ch = |i| {
                    mix(bg[i] as f32, mix(l[i], r[i], t) * 255. / alpha, coverage).round() as u8
                };
                *dst = u32::from_le_bytes([
                    ch(0),
                    ch(1),
                    ch(2),
                    mix(bg[3] as f32, 255., coverage).round() as u8,
                ]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        animator::{Animator, Mode},
        avatar,
        deform::deform,
    };
    use std::path::Path;
    #[test]
    fn continuous_legs_through_turn_and_stride() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5");
        let avatar = avatar::load(&dir).unwrap();
        for (side, panels) in [mesh::panels(), mesh::left_panels()].iter().enumerate() {
            let mut anim = Animator::default();
            anim.mode = Mode::Manual;
            anim.sway = false;
            anim.breath = false;
            for i in 0..200 {
                if i == 15 {
                    anim.walk.configure(Some("walk"), None, None).unwrap();
                }
                if i == 65 {
                    anim.walk
                        .configure(Some("forward"), None, Some(0.85))
                        .unwrap();
                }
                let mut p = anim.step(1. / 30.);
                for t in [0., 0.25, 0.5, 0.75, 1.] {
                    p[BODY_YAW] = if side == 0 { t } else { -t };
                    let poses = deform(&avatar, &p);
                    let body = Body::new(&avatar, &poses, &p).unwrap();
                    let step = Step::new(&body, &p);
                    let mut edge: Vec<P> = Vec::new();
                    for (panel, n) in panels.iter().zip([None, Some(side), Some(1 - side)]) {
                        let at = |(a, b)| step.vertex(a, b, n).dest;
                        for pair in panel.windows(2) {
                            for j in 1..pair[0].len() {
                                let [a, b, c, d] =
                                    [pair[0][j - 1], pair[0][j], pair[1][j - 1], pair[1][j]]
                                        .map(at);
                                assert!(
                                    cross(b - a, c - a) > 0. && cross(d - b, c - b) > 0.,
                                    "folded panel {n:?} at {i} yaw {} {:?} {a:?} {b:?} {c:?} {d:?}",
                                    p[BODY_YAW],
                                    pair[0][j - 1]
                                );
                            }
                        }
                        if let Some(leg) = n {
                            let start = 6 * leg;
                            for (k, v) in panel[0].iter().copied().map(at).enumerate() {
                                let diff = v - edge[start + k];
                                assert!(diff.0.abs() + diff.1.abs() < 0.001);
                            }
                        } else {
                            edge.extend(panel.last().unwrap().iter().copied().map(at));
                        }
                    }
                }
            }
        }
    }
}
