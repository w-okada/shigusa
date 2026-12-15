use crate::params::*;
// Chapters 4 and 5: shared coefficients. Angles in degrees, times in seconds.
pub const PRESET_TIME: f64 = 0.10;
pub const DONE: f64 = 0.005;
pub const POINTER_TIME: f64 = 0.12;
pub const POINTER: [f64; 7] = [0.85, 0.70, 0.20, 0.50, 0.25, 0.90, 0.80];
pub const DEMO: [(usize, f64, f64, f64); 10] = [
    (HEAD_YAW, 0.60, 7., 0.),
    (HEAD_YAW, 0.15, 2.9, 0.),
    (HEAD_PITCH, 0.35, 5.3, 0.),
    (HEAD_ROLL, 0.30, 8.1, 1.),
    (BODY_YAW, 0.40, 7., -0.5),
    (BODY_ROLL, 0.30, 8.1, 0.6),
    (GAZE_X, 0.60, 4.1, 0.),
    (GAZE_Y, 0.30, 6.3, 0.),
    (ARM_L, 0.30, 5., 0.),
    (ARM_R, 0.30, 5., 0.8),
];
pub const SPEECH: [f64; 8] = [7., 4., 3.1, 0.6, 0.4, 0.7, 0.6, 1.3];
pub const BREATH_PERIOD: f64 = 3.6;
pub const BLINK_TIMES: [f64; 5] = [2.5, 6., 0.07, 0.03, 0.12];
pub const MAX_DT: f64 = 0.05;
pub const SPRING_HZ: f64 = 120.;
pub const SPRING_INPUT: [f64; 2] = [0.5, 0.6];
pub const ACCEL: f64 = 60.;
pub const SPRINGS: [(f64, f64, f64); 4] = [
    (14., 0.45, 0.70),
    (9., 0.30, 0.70),
    (6.5, 0.25, 0.60),
    (11., 0.35, 0.65),
];
pub const HIP: f64 = 2.5;
pub const WEIGHT_MAX: f64 = 1.4;
pub const BODY_ANGLE: f64 = 4.;
pub const MAX_YAW_DEGREES: f64 = 45.;
pub const CLASSIC_YAW_DEGREES: f64 = 21.;
pub const CLASSIC_BODY_NARROW: f64 = 0.03;
pub const CLASSIC_BODY_SHIFT: f64 = 0.06;
pub const DEFAULT_YAW_HEIGHT: f64 = 0.55;
pub const BODY_SHIFT: f64 = 0.04;
pub const BREATH_RISE: f64 = 0.012;
pub const BREATH_WIDTH: f64 = 0.02;
pub const ARM_SWING: f64 = 8.;
pub const TIP_LIFT: f64 = 0.15;
pub const HEAD_SHIFT: [f64; 2] = [0.03, 0.02];
pub const DOME: [f64; 3] = [0.62, 0.80, 0.40];
pub const DEPTH: f64 = 0.22;
pub const EYE_MIN: f64 = 0.10;
pub const IRIS_FOLLOW: f64 = 0.5;
pub const LID_CURVE: f64 = 0.10;
pub const LID: f64 = 0.6;
pub const EYE_SWITCH: f64 = 0.09;
pub const BROW_ROT: f64 = 12.;
pub const BROW_RISE: f64 = 0.05;
pub const SPEECH_OPEN: f64 = 0.5;
pub const MOUTH_SWITCH: f64 = 0.05;
pub const MOUTH_WIDTH: [f64; 2] = [0.10, 0.12];
pub const SMILE: f64 = 0.035;

pub const COLLAR_LIFT: f64 = 2.;
pub const NECK: [f64; 2] = [0.2, 0.8];
pub const HAIR: [f64; 2] = [0.1, 1.3];
