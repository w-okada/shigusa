// An approach starts and ends with feet together.
use crate::params::*;
use std::f64::consts::PI;

const STEPS: f64 = 6.;
// Leave room for the ankle to trail the moving hip just after toe-off
// without hitting the leg channel limit and breaking velocity continuity.
const HALF_STEP: f64 = 0.90;
const STEP_TIME: f64 = 0.56;
const SETUP: f64 = 0.65;
const SETTLE: f64 = 0.28;

#[derive(Default, Clone, Copy, PartialEq)]
enum Action {
    #[default]
    Stand,
    Walk,
    Forward,
}

pub struct Walk {
    action: Action,
    phase: f64,
    speed: f64,
    softness: f64,
    target_softness: f64,
    half_step: f64,
    // Lateral landing positions stay fixed while each shoe carries weight.
    planted: [f64; 2],
    distance: f64,
    start_distance: f64,
    // Keep the previous pose when interrupting a step, including during a blend.
    previous: [f64; 9],
    offset: [f64; 9],
    transition: f64,
}
impl Default for Walk {
    fn default() -> Self {
        Self {
            action: Action::Stand,
            phase: 0.,
            speed: 1.,
            softness: 0.,
            target_softness: 0.,
            half_step: HALF_STEP,
            planted: [0.; 2],
            distance: 0.,
            start_distance: 0.,
            offset: [0.; 9],
            previous: [0.; 9],
            transition: 0.,
        }
    }
}

impl Walk {
    pub fn action(&self) -> &'static str {
        match self.action {
            Action::Stand => "stop",
            Action::Walk => "walk",
            Action::Forward => "forward",
        }
    }
    pub fn configure(
        &mut self,
        action: Option<&str>,
        speed: Option<f64>,
        softness: Option<f64>,
    ) -> Option<()> {
        let target = softness.unwrap_or(self.target_softness).clamp(0., 1.);
        if let Some(name) = action.filter(|&name| name != self.action() || name == "forward") {
            self.action = match name {
                "stop" => Action::Stand,
                "walk" => Action::Walk,
                "forward" => Action::Forward,
                "reset" => {
                    self.distance = 0.;
                    self.offset = [0.; 9];
                    Action::Stand
                }
                _ => return None,
            };
            self.start_distance = self.distance;
            // Fix the route at departure so a live adjustment cannot change
            // camera distance or the depth of an already planted shoe.
            self.half_step = HALF_STEP * (1. - 0.22 * target);
            self.planted = [0.; 2];
            self.phase = if self.action == Action::Forward {
                -SETUP
            } else {
                0.
            };
            self.previous = self.offset;
            self.transition = if self.previous == [0.; 9] { 0. } else { SETTLE };
        }
        if let Some(v) = speed {
            self.speed = v.clamp(0.5, 1.8);
        }
        self.target_softness = target;
        if self.offset == [0.; 9] {
            self.softness = target;
        }
        Some(())
    }
    pub fn step(&mut self, mut dt: f64, p: &mut Params) {
        let forward = self.action == Action::Forward;
        self.softness += (self.target_softness - self.softness) * (1. - (-dt / 0.14).exp());
        let soft = self.softness;
        let route = 2. * (STEPS - 1.) * self.half_step;
        self.transition = (self.transition - dt).max(0.);
        self.offset = [0.; 9];
        if forward && self.phase < 0. {
            let elapsed = self.phase + dt;
            self.phase = elapsed.min(0.);
            dt = elapsed.max(0.);
            let t = ease(1. + self.phase / SETUP);
            self.distance = self.start_distance + (route - self.start_distance) * t;
        }
        if self.action != Action::Stand && self.phase >= 0. {
            let prior = self.phase.floor() as usize;
            self.phase += dt * self.speed / STEP_TIME;
            if forward && self.phase >= STEPS {
                self.action = Action::Stand;
                self.distance = 0.;
            } else {
                let step = self.phase.floor();
                let u = self.phase - step;
                let first = step == 0.;
                let last = forward && step == STEPS - 1.;
                // Stance foot is fixed in world space. Start and finish at zero velocity.
                let travel = if first {
                    u * u
                } else if last {
                    u * (2. - u)
                } else {
                    2. * u
                };
                let stance = (if first { 0. } else { 1. } - travel) * self.half_step;
                // Measure the swing relative to the planted shoe. At each
                // handoff the next step starts with exactly the same two
                // footprints, with their roles reversed.
                let behind = if first { 0. } else { -1. };
                let ahead = if last { 0. } else { 1. };
                let turn = behind + (ahead - behind) * ease(u);
                let swing = stance + 2. * self.half_step * turn;
                if forward {
                    self.distance = route - ((2. * step - 1.).max(0.) + travel) * self.half_step;
                }
                let left = step % 2. == 0.;
                // Land the final pair back at the original stance. Only
                // interpolate the shoe that is in the air.
                let landing = |n: usize| {
                    if forward && n >= STEPS as usize - 2 {
                        0.
                    } else {
                        soft * 0.46
                    }
                };
                let n = step as usize;
                for completed in prior.max(n.saturating_sub(2))..n {
                    self.planted[completed % 2] = landing(completed);
                }
                let mut inset = self.planted;
                inset[n % 2] += (landing(n) - inset[n % 2]) * ease(u);
                let wave = (PI * u).sin();
                let lift = wave * wave * (1. - 0.42 * soft);
                let weight = if first {
                    ease(u)
                } else if last {
                    ease(1. - u)
                } else {
                    1.
                };
                // Bring lateral velocity to zero at rest, preserving it
                // across every internal footfall.
                let envelope = if first {
                    u * (2. - u)
                } else if last {
                    1. - u * u
                } else {
                    1.
                };
                let shift = if left { wave } else { -wave } * envelope;
                // Marching in place leaves the supporting shoe at rest.
                let (swing, stance) = if forward {
                    (swing, stance)
                } else {
                    (lift * 0.26, 0.)
                };
                self.offset = if left {
                    [
                        swing, stance, lift, 0., shift, weight, turn, inset[0], inset[1],
                    ]
                } else {
                    [
                        stance, swing, 0., lift, shift, weight, -turn, inset[0], inset[1],
                    ]
                };
            }
        }
        p[DISTANCE] = self.distance;
        if self.transition > 0. {
            let blend = ease(self.transition / SETTLE);
            for (v, from) in self.offset.iter_mut().zip(self.previous) {
                *v += (from - *v) * blend;
            }
        }
        if self.offset == [0.; 9] {
            return;
        }
        let [l, r, kl, kr, shift, w, turn, inset_l, inset_r] = self.offset;
        for (i, value) in [(LEG_L, l), (LEG_R, r), (KNEE_L, kl), (KNEE_R, kr)] {
            p[i] = (value + p[i] * (1. - w)).clamp(min(i), 1.);
        }
        p[INSET_L] = inset_l;
        p[INSET_R] = inset_r;
        p[SHIFT] = shift * (1. - 0.28 * soft);
        p[WALK_WEIGHT] = w * (1. - 0.4 * soft);
        p[WALK_TURN] = turn * (1. - 0.32 * soft);
        let arms = turn * (0.52 - 0.28 * soft);
        let tuck = 0.18 * soft * w;
        for (i, v) in [
            (ARM_L, arms - tuck),
            (ARM_R, -arms - tuck),
            (BODY_YAW, turn * (0.27 - 0.1 * soft)),
            // Counterbalance the hips so the head travels less than the waist.
            (BODY_ROLL, shift * (0.32 - 0.66 * soft)),
        ] {
            p[i] = (p[i] * (1. - 0.75 * w) + v).clamp(-1., 1.);
        }
    }
}
fn ease(t: f64) -> f64 {
    t * t * (3. - 2. * t)
}
