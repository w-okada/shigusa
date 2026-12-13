use serde_json::{Value, json};
pub type Params = [f64; 36];
// Paired channels are contiguous, with the screen-left value first.
pub const HEAD_YAW: usize = 0;
pub const HEAD_PITCH: usize = 1;
pub const HEAD_ROLL: usize = 2;
pub const BODY_YAW: usize = 3;
pub const BODY_ROLL: usize = 4;
pub const EYE_OPEN_L: usize = 5;
pub const EYE_OPEN_R: usize = 6;
pub const GAZE_X: usize = 7;
pub const GAZE_Y: usize = 8;
pub const BROW_RAISE_L: usize = 9;
pub const BROW_RAISE_R: usize = 10;
pub const BROW_TILT_L: usize = 11;
pub const BROW_TILT_R: usize = 12;
pub const MOUTH_OPEN: usize = 13;
pub const MOUTH_WIDE: usize = 14;
pub const MOUTH_SMILE: usize = 15;
pub const ARM_L: usize = 16;
pub const ARM_R: usize = 17;
pub const BREATH: usize = 18;
pub const SWAY_FRONT: usize = 19;
pub const SWAY_SIDE: usize = 20;
pub const SWAY_BACK: usize = 21;
pub const SWAY_EXTRA: usize = 22;
pub const BLINK: usize = 23;
pub const EAR_L: usize = 24;
pub const EAR_R: usize = 25;
pub const LEG_L: usize = 26;
pub const LEG_R: usize = 27;
pub const KNEE_L: usize = 28;
pub const KNEE_R: usize = 29;
pub const DISTANCE: usize = 30;
pub const SHIFT: usize = 31;
pub const WALK_WEIGHT: usize = 32;
pub const WALK_TURN: usize = 33;
pub const INSET_L: usize = 34;
pub const INSET_R: usize = 35;
pub const IDS: [&str; KNEE_R + 1] = [
    "headYaw",
    "headPitch",
    "headRoll",
    "bodyYaw",
    "bodyRoll",
    "eyeOpenL",
    "eyeOpenR",
    "gazeX",
    "gazeY",
    "browRaiseL",
    "browRaiseR",
    "browTiltL",
    "browTiltR",
    "mouthOpen",
    "mouthWide",
    "mouthSmile",
    "armL",
    "armR",
    "breath",
    "swayFront",
    "swaySide",
    "swayBack",
    "swayExtra",
    "blink",
    "earL",
    "earR",
    "legL",
    "legR",
    "kneeL",
    "kneeR",
];
pub const DEFAULT: Params = [
    0., 0., 0., 0., 0., 1., 1., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.5, 0., 0., 0., 0.,
    0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
];
pub const EXPRESSIONS: [(&str, [f64; 9]); 7] = [
    ("neutral", [1., 1., 0., 0., 0., 0., 0., 0., 0.]),
    ("smile", [0.8, 0.8, 0.3, 0.3, -0.2, -0.2, 0.15, 0.4, 0.9]),
    ("surprised", [1., 1., 0.9, 0.9, 0., 0., 0.6, -0.3, 0.]),
    ("angry", [0.85, 0.85, -0.5, -0.5, 0.9, 0.9, 0., 0.1, -0.6]),
    ("sad", [0.7, 0.7, 0.2, 0.2, -0.8, -0.8, 0., -0.1, -0.7]),
    ("sleepy", [0.25, 0.25, -0.2, -0.2, -0.3, -0.3, 0.1, 0., 0.]),
    ("wink", [0., 1., -0.2, 0.4, 0., 0., 0.1, 0.3, 0.7]),
];
pub fn ear_pose(id: &str) -> [f64; 2] {
    match id {
        "smile" => [0.65; 2],
        "surprised" => [1.; 2],
        "angry" => [-0.85; 2],
        "sad" => [-0.7; 2],
        "sleepy" => [-0.45; 2],
        "wink" => [-0.25, 0.6],
        _ => [0.; 2],
    }
}
pub const MOUTHS: [(&str, [f64; 3]); 6] = [
    ("rest", [0., 0., 0.]),
    ("a", [0.9, 0.2, 0.]),
    ("i", [0.25, 0.9, 0.3]),
    ("u", [0.3, -0.9, 0.]),
    ("e", [0.5, 0.5, 0.1]),
    ("o", [0.7, -0.6, 0.]),
];
pub const FACE: [usize; 9] = [
    EYE_OPEN_L,
    EYE_OPEN_R,
    BROW_RAISE_L,
    BROW_RAISE_R,
    BROW_TILT_L,
    BROW_TILT_R,
    MOUTH_OPEN,
    MOUTH_WIDE,
    MOUTH_SMILE,
];
pub fn min(i: usize) -> f64 {
    if matches!(
        i,
        EYE_OPEN_L | EYE_OPEN_R | MOUTH_OPEN | BREATH | BLINK | KNEE_L | KNEE_R
    ) {
        0.
    } else {
        -1.
    }
}
pub fn index(id: &str) -> Option<usize> {
    IDS.iter()
        .position(|x| *x == id)
        .filter(|&i| !(SWAY_FRONT..=BLINK).contains(&i))
}
pub fn describe(legs: bool, ears: bool) -> Vec<Value> {
    (0..SWAY_FRONT)
        .chain(EAR_L..if ears { LEG_L } else { EAR_L })
        .chain(LEG_L..if legs { IDS.len() } else { LEG_L })
        .map(|i| json!({"id":IDS[i],"min":min(i),"max":1,"default":DEFAULT[i]}))
        .collect()
}
