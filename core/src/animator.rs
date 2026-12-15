use crate::{constants::*, params::*};
#[cfg(not(target_arch = "wasm32"))]
use rand::Rng;
use std::f64::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Pointer,
    Demo,
    Manual,
}
#[derive(Default)]
pub struct Springs {
    last: Option<f64>,
    velocity: f64,
    state: [(f64, f64); 4],
}
impl Springs {
    fn step(&mut self, dt: f64, p: &mut Params) {
        let u = p[HEAD_YAW] + SPRING_INPUT[0] * p[BODY_YAW] + SPRING_INPUT[1] * p[HEAD_ROLL];
        let start = self.last.unwrap_or(u);
        let steps = (dt * SPRING_HZ).ceil() as usize;
        if steps > 0 {
            let h = dt / steps as f64;
            let mut prev = start;
            for i in 1..=steps {
                let sample = start + (u - start) * i as f64 / steps as f64;
                let velocity = (sample - prev) / h;
                let acc = ((velocity - self.velocity) / h).clamp(-ACCEL, ACCEL);
                self.velocity = velocity;
                prev = sample;
                for ((x, v), (omega, zeta, gain)) in self.state.iter_mut().zip(SPRINGS) {
                    *v += (-omega * omega * *x - 2. * zeta * omega * *v - gain * acc) * h;
                    *x += *v * h;
                    if x.abs() > 1. {
                        *x = x.signum();
                        *v = 0.;
                    }
                }
            }
        }
        self.last = Some(u);
        for (i, (x, _)) in self.state.iter().enumerate() {
            p[SWAY_FRONT + i] = *x
        }
    }
}
#[cfg(target_arch = "wasm32")]
fn interval(low: f64, high: f64) -> f64 {
    // Per-instance intervals without an OS entropy source.
    use std::cell::Cell;
    thread_local! { static SEED: Cell<u32> = const { Cell::new(0x7451a98b) }; }
    let n = SEED.with(|seed| {
        let n = seed.get().wrapping_mul(1664525).wrapping_add(1013904223);
        seed.set(n);
        n
    });
    low + (high - low) * f64::from(n) / 4294967296.
}

#[cfg(not(target_arch = "wasm32"))]
fn interval(low: f64, high: f64) -> f64 {
    rand::thread_rng().gen_range(low..high)
}
fn wait() -> f64 {
    interval(BLINK_TIMES[0], BLINK_TIMES[1])
}

struct Twitch {
    time: f64,
    side: usize,
}
impl Twitch {
    fn new() -> Self {
        Self {
            time: -interval(2.5, 6.5),
            side: usize::from(interval(0., 1.) > 0.5),
        }
    }
    fn step(&mut self, dt: f64, p: &mut Params) {
        self.time += dt;
        if self.time >= 0.32 {
            *self = Self::new();
        } else if self.time > 0. {
            // A quick outward flick and a smaller rebound, even at rest.
            let t = self.time / 0.32;
            let flick = -(TAU * t).sin() * (1. - t).powi(2);
            let ear = &mut p[EAR_L + self.side];
            *ear = (*ear + 0.64 * flick).clamp(-1., 1.);
        }
    }
}
pub struct Animator {
    pub manual: Params,
    targets: [Option<f64>; IDS.len()],
    pub mode: Mode,
    pub pointer: [f64; 2],
    smooth: [f64; 2],
    pub auto_blink: bool,
    pub breath: bool,
    pub sway: bool,
    pub springs: Springs,
    pub walk: crate::walk::Walk,
    time: f64,
    blink_time: f64,
    ear_pose: [f64; 2],
    twitch: Option<Twitch>,
}
impl Default for Animator {
    fn default() -> Self {
        Self {
            manual: DEFAULT,
            targets: [None; IDS.len()],
            mode: Mode::Pointer,
            pointer: [0.; 2],
            smooth: [0.; 2],
            auto_blink: true,
            breath: true,
            sway: true,
            springs: Springs::default(),
            walk: crate::walk::Walk::default(),
            time: 0.,
            blink_time: -wait(),
            ear_pose: [0.; 2],
            twitch: None,
        }
    }
}
impl Animator {
    pub(crate) fn select_ears(&mut self, enabled: bool) {
        self.twitch = enabled.then(Twitch::new);
        self.manual[EAR_L..=EAR_R].copy_from_slice(if enabled { &self.ear_pose } else { &[0.; 2] });
        self.targets[EAR_L..=EAR_R].fill(None);
    }
    pub fn reset(&mut self) {
        self.manual = DEFAULT;
        self.walk = crate::walk::Walk::default();
        self.targets.fill(None);
        self.ear_pose = [0.; 2];
        self.select_ears(self.twitch.is_some());
    }
    pub fn set(&mut self, id: &str, value: f64) -> Option<()> {
        let i = index(id)?;
        self.manual[i] = value.clamp(min(i), 1.);
        self.targets[i] = None;
        Some(())
    }
    pub fn preset(&mut self, id: &str, mouth: bool) -> Option<()> {
        if mouth {
            let (_, values) = MOUTHS.iter().find(|(name, _)| *name == id)?;
            for (i, v) in values.iter().enumerate() {
                self.targets[MOUTH_OPEN + i] = Some(*v)
            }
        } else {
            let (_, values) = EXPRESSIONS.iter().find(|(name, _)| *name == id)?;
            for (i, v) in FACE.into_iter().zip(values) {
                self.targets[i] = Some(*v)
            }
            self.ear_pose = ear_pose(id);
            if self.twitch.is_some() {
                for (side, value) in self.ear_pose.into_iter().enumerate() {
                    self.targets[EAR_L + side] = Some(value);
                }
            }
        }
        Some(())
    }
    fn transition(&mut self, dt: f64) {
        let a = 1. - (-dt / PRESET_TIME).exp();
        let mut done = true;
        for (p, target) in self.manual.iter_mut().zip(self.targets) {
            if let Some(v) = target {
                *p += (v - *p) * a;
                done &= (v - *p).abs() < DONE;
            }
        }
        if done {
            for (p, target) in self.manual.iter_mut().zip(&mut self.targets) {
                if let Some(v) = target.take() {
                    *p = v
                }
            }
        }
    }
    fn blink(&mut self, dt: f64) -> f64 {
        let [_, _, close, hold, open] = BLINK_TIMES;
        self.blink_time += dt;
        let t = self.blink_time;
        if t < 0. {
            0.
        } else if t < close {
            t / close
        } else if t < close + hold {
            1.
        } else if t < close + hold + open {
            1. - (t - close - hold) / open
        } else {
            self.blink_time = t - close - hold - open - wait();
            0.
        }
    }
    pub fn step(&mut self, dt: f64) -> Params {
        self.sample(dt).0
    }

    /// The full-body gait turns the chest towards the planted feet. Retain
    /// the requested orientation for portraits that can turn independently.
    pub(crate) fn sample(&mut self, dt: f64) -> (Params, f64) {
        let elapsed = dt.clamp(0., 1.);
        let dt = dt.clamp(0., MAX_DT);
        self.transition(dt);
        self.time += dt;
        let t = self.time;
        let mut p = self.manual;
        match self.mode {
            Mode::Pointer => {
                let a = 1. - (-dt / POINTER_TIME).exp();
                for (s, v) in self.smooth.iter_mut().zip(self.pointer) {
                    *s += (v - *s) * a;
                }
                for (i, k) in [
                    HEAD_YAW, HEAD_PITCH, HEAD_ROLL, BODY_YAW, BODY_ROLL, GAZE_X, GAZE_Y,
                ]
                .into_iter()
                .zip(POINTER)
                {
                    p[i] = k * self.smooth[usize::from(i == HEAD_PITCH || i == GAZE_Y)]
                }
            }
            Mode::Demo => {
                for (i, _, _, _) in DEMO {
                    p[i] = 0.
                }
                for (i, amp, period, phase) in DEMO {
                    p[i] += amp * (TAU * t / period + phase).sin()
                }
                let [period, talk, hz, base, gain, stress, open, wide] = SPEECH;
                if t % period < talk {
                    p[MOUTH_OPEN] = p[MOUTH_OPEN].max(
                        open * (TAU * hz * t).sin().abs()
                            * (base + gain * (TAU * stress * t).sin()),
                    );
                    p[MOUTH_WIDE] = gain * (TAU * wide * t).sin();
                }
            }
            Mode::Manual => {}
        }
        let body_yaw = p[BODY_YAW];
        self.walk.step(elapsed, &mut p);
        if self.auto_blink {
            p[BLINK] = self.blink(dt)
        }
        if self.breath {
            p[BREATH] = 0.5 + 0.5 * (TAU * t / BREATH_PERIOD).sin()
        }
        if self.sway {
            self.springs.step(dt, &mut p);
            if let Some(twitch) = &mut self.twitch {
                twitch.step(dt, &mut p);
            }
        } else {
            self.springs = Springs::default()
        }
        (p, body_yaw)
    }
}
