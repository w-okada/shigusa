use serde_json::{Value, json};
use shigusa::avatar::{Avatar, load, save};
use std::path::{Path, PathBuf};

pub fn generate(dir: &Path) {
    generate_shapes(dir, false);
}

fn generate_shapes(dir: &Path, full: bool) {
    std::fs::create_dir_all(dir.join("parts")).unwrap();
    let mut parts = vec![];
    // Left-hand shapes are reflected about x=480, including anchors.
    let mut shape = |role: &str,
                     rect: [usize; 4],
                     color: u32,
                     ellipse: bool,
                     pair: bool,
                     mesh: [usize; 2],
                     extra: Value| {
        let [x, y, w, h] = rect;
        for right in 0..=pair as usize {
            let side = if !pair {
                "none"
            } else if right == 1 {
                "right"
            } else {
                "left"
            };
            let id = if pair {
                format!("{role}_{side}")
            } else {
                role.to_string()
            };
            let image = format!("parts/{id}.png");
            let x = if right == 0 { x } else { 960 - x - w };
            let mut part = json!({"id":id,"role":role,"image":image,"rect":{"x":x,"y":y,"w":w,"h":h},"mesh":{"cols":mesh[0],"rows":mesh[1]}});
            if pair {
                part["side"] = json!(side)
            }
            if role == "iris" {
                part["clip"] = json!(format!("eye_white_{side}"))
            }
            if let Some(extra) = extra.as_object() {
                part.as_object_mut().unwrap().extend(extra.clone());
            }
            if right == 1 && part.get("anchor").is_some() {
                part["anchor"][0] = json!(960. - part["anchor"][0].as_f64().unwrap())
            }
            let rgb = (color << 8 | 255).swap_bytes();
            let pixels = (0..w * h)
                .map(|i| {
                    let dx = (2 * (i % w) + 1) as f64 / w as f64 - 1.;
                    let dy = (2 * (i / w) + 1) as f64 / h as f64 - 1.;
                    if ellipse && dx * dx + dy * dy > 1. {
                        0
                    } else {
                        rgb
                    }
                })
                .collect::<Vec<_>>();
            save(&dir.join(&image), w, h, &pixels).unwrap();
            parts.push(part);
        }
    };
    if full {
        shape(
            "leg",
            [260, 1400, 200, 960],
            0x455487,
            false,
            true,
            [8, 32],
            json!({"anchor":[360,1720],"ankleY":2160}),
        );
    }
    let skin = 0xffdbb4;
    let ink = 0x281c35;
    shape(
        "hair_back",
        [308, 88, 344, 600],
        ink,
        true,
        false,
        [16, 14],
        json!({"anchor":[480,368],"sway":{"channel":"back","amount":0.06}}),
    );
    shape(
        "arm",
        [240, 486, 105, 474],
        0x456487,
        false,
        true,
        [10, 14],
        json!({"anchor":[307,501]}),
    );
    shape(
        "neck",
        [432, 376, 96, 150],
        0xe9aa91,
        false,
        false,
        [8, 8],
        Value::Null,
    );
    shape(
        "torso",
        [312, 476, 336, if full { 1080 } else { 484 }],
        0x4a94aa,
        false,
        false,
        [14, 12],
        Value::Null,
    );
    shape(
        "body_extra",
        [457, 492, 46, 46],
        0xffcc62,
        true,
        false,
        [4, 4],
        Value::Null,
    );
    shape(
        "ear",
        [338, 272, 52, 70],
        skin,
        true,
        true,
        [4, 4],
        Value::Null,
    );
    shape(
        "head",
        [360, 122, 240, 318],
        skin,
        true,
        false,
        [14, 14],
        Value::Null,
    );
    shape(
        "nose",
        [474, 322, 12, 10],
        0xcd7d69,
        true,
        false,
        [2, 2],
        Value::Null,
    );
    shape(
        "eye_white",
        [394, 262, 68, 38],
        0xffffff,
        true,
        true,
        [8, 4],
        Value::Null,
    );
    shape(
        "iris",
        [411, 264, 34, 34],
        0x080808,
        true,
        true,
        [6, 6],
        Value::Null,
    );
    shape(
        "eye_line",
        [395, 260, 66, 5],
        ink,
        true,
        true,
        [8, 4],
        Value::Null,
    );
    shape(
        "eye_closed",
        [395, 286, 66, 6],
        ink,
        true,
        true,
        [8, 4],
        Value::Null,
    );
    shape(
        "mouth_open",
        [445, 358, 70, 46],
        0x9f3852,
        true,
        false,
        [8, 6],
        Value::Null,
    );
    shape(
        "mouth_closed",
        [445, 365, 70, 6],
        0x9f3852,
        true,
        false,
        [8, 4],
        Value::Null,
    );
    shape(
        "brow",
        [394, 230, 64, 8],
        ink,
        true,
        true,
        [8, 2],
        Value::Null,
    );
    shape(
        "face_extra",
        [397, 322, 30, 13],
        0xffae9b,
        true,
        true,
        [4, 2],
        Value::Null,
    );
    shape(
        "hair_side",
        [330, 172, 52, 468],
        0x503353,
        true,
        true,
        [10, 14],
        json!({"anchor":[366,212],"sway":{"channel":"side","amount":0.07}}),
    );
    shape(
        "hair_front",
        [348, 95, 264, 119],
        0x503353,
        true,
        false,
        [14, 12],
        json!({"anchor":[480,130],"sway":{"channel":"front","amount":0.025}}),
    );
    shape(
        "head_extra",
        [468, 48, 24, 90],
        0xffcc62,
        true,
        false,
        [4, 8],
        json!({"anchor":[480,122],"sway":{"channel":"extra","direction":"up"}}),
    );
    let mut data = json!({"format":"cpu-avatar","version":1,"name":"Test","canvas":{"width":960,"height":1280},"content":{"top":48,"bottom":960,"cut":true},"landmarks":{"faceWidth":240,"headCenter":[480,305],"headPivot":[480,430],"bodyPivot":[480,476],"chin":[480,440],"mouth":[480,368]},"parts":parts});
    if full {
        data["canvas"]["height"] = json!(2560);
        data["content"] = json!({"top":48,"bottom":2360,"cut":false});
        data["tuning"] = json!({"fixedFromY":1450});
        for part in data["parts"].as_array_mut().unwrap() {
            if part["role"] == "arm" {
                part["seamY"] = json!(540);
            }
        }
    }
    std::fs::write(
        dir.join("avatar.json"),
        serde_json::to_vec_pretty(&data).unwrap(),
    )
    .unwrap();
}
fn fixture_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "shigusa-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ))
}

#[allow(dead_code)]
pub fn full() -> Avatar {
    let path = fixture_path();
    generate_shapes(&path, true);
    let mut avatar = load(&path).unwrap();
    std::fs::remove_dir_all(path).unwrap();
    avatar.id = "full".into();
    avatar
}

pub fn fixture() -> (Avatar, PathBuf) {
    let path = fixture_path();
    generate(&path);
    (load(&path).unwrap(), path)
}
