mod common;
use serde_json::{Value, json};
use shigusa::avatar::*;
#[test]
fn loading() {
    let (a, path) = common::fixture();
    assert_eq!(a.parts.len(), 28);
    for p in &a.parts {
        assert_eq!(p.grid.len(), (p.mesh.cols + 1) * (p.mesh.rows + 1))
    }
    assert_eq!(a.tuning.yaw_degrees, 21.);
    assert_eq!(a.tuning.walk_inset_scale, 1.);
    assert_eq!(a.parts[0].depth, -0.8);
    let head = a.parts.iter().find(|p| p.role == Role::Head).unwrap();
    assert_eq!(head.anchor, [480., 281.]);
    assert_eq!(head.side, Side::None);
    let file = path.join("avatar.json");
    let data: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let invalid = |v: Value, msg: &str| {
        std::fs::write(&file, v.to_string()).unwrap();
        let err = load(&path)
            .err()
            .expect("accepted invalid avatar")
            .to_string();
        assert!(err.contains(msg), "{err} missing {msg}");
    };
    for (field, value) in [
        ("image", json!("../bad")),
        ("image", json!("bad")),
        ("role", json!("bad")),
        ("role", json!("head")),
        ("clip", json!("absent")),
        ("clip", json!("head")),
        ("side", json!("none")),
        ("id", json!("hair_back")),
        ("opacity", json!(2)),
        ("rect", json!({})),
        ("mesh", json!({"cols":0,"rows":2})),
    ] {
        let mut v = data.clone();
        v["parts"][1][field] = value;
        invalid(v, field);
    }
    let mut v = data.clone();
    v["parts"][1].as_object_mut().unwrap().remove("rect");
    invalid(v, "rect");
    let mut v = data.clone();
    v["parts"]
        .as_array_mut()
        .unwrap()
        .retain(|p| p["role"] != "head");
    invalid(v, "head");
    for field in ["version", "format"] {
        let mut v = data.clone();
        v[field] = json!(2);
        invalid(v, field)
    }
    for (field, value) in [
        ("eyeGap", json!([0.6, 0.3])),
        ("mouthGap", json!([0.3, 0.3])),
        ("mouthGap", json!([0.1, 1.1])),
        ("yawHeight", json!(-0.1)),
        ("lipLine", json!(1.1)),
        ("lipCurve", json!(-1.1)),
    ] {
        let mut v = data.clone();
        v["tuning"] = json!({field:value});
        invalid(v, field);
    }
    for scale in [-0.01, 1.01] {
        let mut v = data.clone();
        v["tuning"] = json!({"walkInsetScale":scale});
        invalid(v, "walkInsetScale");
    }
    std::fs::remove_dir_all(path).unwrap();
}
