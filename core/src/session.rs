use crate::{
    animator::*,
    avatar::Avatar,
    constants::MAX_YAW_DEGREES,
    deform::{Pose, deform, deform_classic},
    frame::{DEFAULT_QUALITY, Format},
    params::*,
    raster::*,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn size(n: usize) -> usize {
    n.clamp(64, 2048) & !1
}
pub struct Session {
    pub index: usize,
    pub settings: Settings,
    pub animator: Animator,
    painted_params: Params,
    portrait_cache: crate::portrait::Cache,
    pub visible: Vec<bool>,
    pub fps: usize,
    pub format: Format,
    pub jpeg_quality: u8,
}
impl Session {
    pub fn new(a: &Avatar) -> Self {
        let mut animator = Animator::default();
        animator.select_ears(a.cat_ears);
        Self {
            index: 0,
            settings: Settings {
                view: View {
                    painted: a.has_portrait_rig(),
                    ..View::portrait()
                },
                ..Settings::default()
            },
            animator,
            painted_params: DEFAULT,
            portrait_cache: Default::default(),
            visible: a.parts.iter().map(|p| p.visible).collect(),
            fps: 30,
            format: Format::Jpeg,
            jpeg_quality: DEFAULT_QUALITY,
        }
    }
    pub fn step(&mut self, cast: &[Avatar], dt: f64) -> Vec<Pose> {
        let a = &cast[self.index];
        let (p, yaw) = self.animator.sample(dt);
        self.painted_params = p;
        // Keep the heading separate from shoulder swing so planted feet stay still.
        // A keyed head follows the posed neck, including shoulder swing.
        if a.keyed.is_none() {
            self.painted_params[BODY_YAW] = yaw;
        }
        let mut poses = if self.settings.view.painted && a.has_portrait_rig() {
            deform(a, &p)
        } else {
            deform_classic(a, &p)
        };
        if p[WALK_WEIGHT] > 0. && !a.can_walk() {
            // In a portrait only the upper body is visible. Add the weight
            // transfer to the existing arm swing and counter-rotation.
            let f = a.landmarks.face_width;
            let dx = f * 0.12 * p[SHIFT];
            let dy = f * 0.10 * p[WALK_WEIGHT] * (1. - p[KNEE_L].max(p[KNEE_R]));
            for pose in &mut poses {
                for [x, y] in &mut pose.vertices {
                    *x += dx;
                    *y += dy;
                }
            }
        }
        poses
    }

    pub fn render(&self, cast: &[Avatar], poses: &[Pose]) -> Vec<u32> {
        render_with_cache(
            &cast[self.index],
            &self.painted_params,
            poses,
            &self.visible,
            self.settings,
            Some(&self.portrait_cache),
        )
    }

    pub fn hello(&self, cast: &[Avatar], cores: usize) -> Value {
        let a = &cast[self.index];
        let mut s = self.settings;
        let supported = a.has_portrait_rig();
        s.view.painted &= supported;
        let mut params = describe(a.can_walk(), a.cat_ears);
        if s.view.painted {
            params[HEAD_YAW]["maxDegrees"] = json!(a.tuning.yaw_degrees);
            params[BODY_YAW]["maxDegrees"] = json!(MAX_YAW_DEGREES);
        } else {
            // The classic torso shifts and narrows, with no rotation in degrees.
            params[HEAD_YAW]["maxDegrees"] = json!(a.tuning.classic_yaw_degrees());
        }
        let characters: Vec<_> = cast
            .iter()
            .map(|c| json!({"id":c.id,"name":c.name}))
            .collect();
        let parts: Vec<_> = a
            .parts
            .iter()
            .zip(&self.visible)
            .map(|(p, v)| json!({"id":p.id,"visible":v}))
            .collect();
        let config = json!({
            "width": s.width, "height": s.height, "fps": self.fps,
            "threads": s.threads, "simd": s.simd, "maxError": s.error,
            "format": self.format, "jpegQuality": self.jpeg_quality
        });
        let mut hello = json!({
            "type": "hello", "version": env!("CARGO_PKG_VERSION"),
            "character": a.id, "characters": characters, "hasPaintedViews": supported,
            "canvas": [a.canvas.width,a.canvas.height], "params": params,
            "canWalk": a.can_walk(), "canWalkInPlace": a.can_walk_in_place(),
            "expressions": EXPRESSIONS.map(|e|e.0), "mouthShapes": MOUTHS.map(|e|e.0),
            "parts": parts, "config": config, "view": s.view,
            "cores": cores
        });
        if a.cat_ears {
            hello["earPoses"] = EXPRESSIONS
                .iter()
                .map(|(name, _)| (*name, json!(ear_pose(name))))
                .collect();
        }
        hello
    }
    // Some(true) requests a fresh hello. None rejects malformed messages.
    pub fn apply(&mut self, text: &str, cast: &[Avatar]) -> Option<bool> {
        let v = serde_json::from_str::<Value>(text).ok()?;
        let obj = v.as_object()?;
        let num = |k: &str, default: f64| obj.get(k).map_or(Some(default), Value::as_f64);
        let boolean = |k: &str, default: bool| obj.get(k).map_or(Some(default), Value::as_bool);
        let id = || v["id"].as_str();
        let a = &mut self.animator;
        let s = &mut self.settings;
        match v["type"].as_str()? {
            "config" => {
                let next = Settings {
                    width: size(num("width", s.width as f64)? as usize),
                    height: size(num("height", s.height as f64)? as usize),
                    simd: boolean("simd", s.simd)?,
                    threads: num("threads", s.threads as f64)?.clamp(1., 32.) as usize,
                    error: num("maxError", s.error as f64)?.clamp(0., 4.) as f32,
                    ..*s
                };
                let format = match obj.get("format") {
                    Some(value) => Format::deserialize(value).ok()?,
                    None => self.format,
                };
                let quality = match obj.get("jpegQuality") {
                    Some(value) => value.as_i64()?.clamp(1, 100) as u8,
                    None => self.jpeg_quality,
                };
                self.fps = num("fps", self.fps as f64)?.clamp(1., 120.) as usize;
                self.format = format;
                self.jpeg_quality = quality;
                *s = next;
            }
            "view" => {
                let was_painted = s.view.painted;
                let base = match obj.get("preset") {
                    Some(v) => View {
                        preset: Some(ViewPreset::deserialize(v).ok()?),
                        ..View::default()
                    },
                    None => s.view,
                };
                s.view = View {
                    preset: base.preset,
                    painted: boolean("painted", base.painted)?
                        && cast[self.index].has_portrait_rig(),
                    zoom: num("zoom", base.zoom)?.clamp(0.2, 4.),
                    pan_x: num("panX", base.pan_x)?.clamp(-2., 2.),
                    pan_y: num("panY", base.pan_y)?.clamp(-2., 2.),
                };
                return Some(was_painted != s.view.painted);
            }
            "pointer" => {
                a.pointer = [
                    v["x"].as_f64()?.clamp(-1., 1.),
                    v["y"].as_f64()?.clamp(-1., 1.),
                ]
            }
            "mode" => {
                a.mode = match v["value"].as_str()? {
                    "demo" => Mode::Demo,
                    "manual" => Mode::Manual,
                    "pointer" => Mode::Pointer,
                    _ => return None,
                }
            }
            "expression" => a.preset(id()?, false)?,
            "mouthShape" => a.preset(id()?, true)?,
            "param" => {
                let i = index(id()?)?;
                if (i >= LEG_L && !cast[self.index].can_walk())
                    || (matches!(i, EAR_L | EAR_R) && !cast[self.index].cat_ears)
                {
                    return None;
                }
                a.set(id()?, v["value"].as_f64()?)?
            }
            "walk" if cast[self.index].can_walk_in_place() => {
                let action = match obj.get("action") {
                    Some(value) => Some(value.as_str()?),
                    None if obj.contains_key("speed") || obj.contains_key("softness") => None,
                    _ => return None,
                };
                if action == Some("forward") && !cast[self.index].can_walk() {
                    return None;
                }
                let optional = |key: &str| match obj.get(key) {
                    Some(value) => value.as_f64().map(Some),
                    None => Some(None),
                };
                a.walk
                    .configure(action, optional("speed")?, optional("softness")?)?;
                if action == Some("reset") {
                    a.manual[LEG_L..].fill(0.);
                }
            }
            "reset" => a.reset(),
            "character" => {
                let name = id()?;
                self.index = cast.iter().position(|c| c.id == name)?;
                let avatar = &cast[self.index];
                self.visible = avatar.parts.iter().map(|p| p.visible).collect();
                self.painted_params = DEFAULT;
                self.portrait_cache = Default::default();
                s.view = View {
                    painted: avatar.has_portrait_rig(),
                    ..View::portrait()
                };
                a.springs = Springs::default();
                a.select_ears(avatar.cat_ears);
                a.walk = crate::walk::Walk::default();
                a.manual[LEG_L..].fill(0.);
                return Some(true);
            }
            "part" => {
                let name = id()?;
                let i = cast[self.index].parts.iter().position(|p| p.id == name)?;
                self.visible[i] = v["visible"].as_bool()?;
            }
            "motion" => {
                (a.auto_blink, a.breath, a.sway) = (
                    boolean("autoBlink", a.auto_blink)?,
                    boolean("breath", a.breath)?,
                    boolean("sway", a.sway)?,
                )
            }
            _ => return None,
        }
        Some(false)
    }
}
