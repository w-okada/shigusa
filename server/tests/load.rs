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
    assert_eq!(a.tuning.yaw_degrees, 45.);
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
        ("classicYawHeight", json!(-0.1)),
        ("classicYawHeight", json!(1.1)),
        ("yawDegrees", json!(-1)),
        ("lipLine", json!(1.1)),
        ("lipCurve", json!(-1.1)),
    ] {
        let mut v = data.clone();
        v["tuning"] = json!({field:value});
        invalid(v, field);
    }
    for (requested, effective) in [(0., 0.), (21., 21.), (90., 45.)] {
        let mut v = data.clone();
        v["tuning"] = json!({"yawDegrees": requested});
        std::fs::write(&file, v.to_string()).unwrap();
        assert_eq!(load(&path).unwrap().tuning.yaw_degrees, effective);
    }
    for scale in [-0.01, 1.01] {
        let mut v = data.clone();
        v["tuning"] = json!({"walkInsetScale":scale});
        invalid(v, "walkInsetScale");
    }
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn classic_depth_follows_the_hair_fit_and_respects_explicit_settings() {
    let (avatar, dir) = common::fixture();
    assert_eq!(avatar.tuning.classic_yaw_height, None);
    let file = dir.join("avatar.json");
    let mut data: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let depth = |data: &Value| {
        std::fs::write(&file, data.to_string()).unwrap();
        let t = load(&dir).unwrap().tuning;
        t.classic_yaw_height.unwrap_or(t.yaw_height)
    };
    let parts = data["parts"].as_array_mut().unwrap();
    let fringe = parts
        .iter_mut()
        .find(|p| p["role"] == "hair_front")
        .unwrap();
    fringe["rect"]["h"] = json!(240);
    assert_eq!(depth(&data), 0.45);
    data["tuning"] = json!({"yawHeight":0.55});
    assert_eq!(depth(&data), 0.55);
    data["tuning"]["classicYawHeight"] = json!(0.42);
    assert_eq!(depth(&data), 0.42);
    data["tuning"] = json!({});
    let mut short = data.clone();
    for p in short["parts"].as_array_mut().unwrap() {
        if p["role"] == "hair_side" {
            p["rect"]["h"] = json!(190);
        }
    }
    assert_eq!(depth(&short), 0.55);
    for p in data["parts"].as_array_mut().unwrap() {
        if p["role"] == "ear" {
            p["rect"]["y"] = json!(80);
        }
    }
    assert_eq!(depth(&data), 0.55);
    std::fs::remove_dir_all(dir).unwrap();
}

fn layered_fixture() -> (Avatar, Avatar) {
    let (plain, path) = common::fixture();
    let file = path.join("avatar.json");
    let mut data: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    data["portraitRig"] = json!("layers-v1");
    std::fs::write(&file, data.to_string()).unwrap();
    for (key, role) in [("face", Role::Head), ("torso", Role::Torso)] {
        let p = plain.parts.iter().find(|p| p.role == role).unwrap();
        let (w, h) = (p.levels[0].width, p.levels[0].height);
        for (side, color) in [("left", 0xff0000ff), ("right", 0xff00ff00)] {
            assert!(load(&path).is_err());
            assert!(!load_for_viewer(&path).unwrap().has_portrait_rig());
            // The generator registers the side painting on the frontal alpha mask.
            let pixels: Vec<_> = p.levels[0]
                .pixels
                .chunks_exact(w + 1)
                .take(h)
                .flat_map(|row| &row[..w])
                .map(|&pixel| if pixel == 0 { 0 } else { color })
                .collect();
            save(
                &path.join(format!("parts/turn_{key}_{side}.png")),
                w,
                h,
                &pixels,
            )
            .unwrap();
        }
    }
    let a = load(&path).unwrap();
    std::fs::remove_dir_all(path).unwrap();
    (plain, a)
}

#[test]
fn painted_layers_require_both_pairs_and_follow_independent_angles() {
    use shigusa::{deform::deform, params::*, raster::*, server::Session};
    let (_, a) = layered_fixture();
    let s = Session::new(&a);
    assert!(s.settings.view.painted && a.has_portrait_rig());
    let settings = Settings {
        width: 216,
        height: 288,
        view: View::for_avatar(&a),
        ..Settings::default()
    };
    // Fix the geometry to isolate the texture changes.
    let poses = deform(&a, &DEFAULT);
    let frame = |head, body, painted| {
        let mut params = DEFAULT;
        params[HEAD_YAW] = head;
        params[BODY_YAW] = body;
        let mut settings = settings;
        settings.view.painted = painted;
        render_animated(&a, &params, &poses, &s.visible, settings)
    };
    let front = frame(0., 0., true);
    assert!(front == frame(1., -1., false));
    for (h, b) in [(1., 0.), (0., 1.)] {
        let right = frame(h, b, true);
        let left = frame(-h, -b, true);
        let mid = frame(h * 0.5, b * 0.5, true);
        assert!(front != right && front != left && left != right);
        assert!(mid != right && mid != front);
    }
}

#[test]
fn layered_turn_keeps_the_nose_between_the_eyes_and_preserves_the_jaw() {
    use shigusa::{
        deform::{deform, deform_classic},
        params::*,
        raster::*,
    };
    let (plain, a) = layered_fixture();
    let head = a.parts.iter().position(|p| p.role == Role::Head).unwrap();
    let mut mask = vec![false; a.parts.len()];
    mask[head] = true;
    let settings = Settings {
        width: 960,
        height: 1280,
        bg: 0,
        ..Settings::default()
    };
    let rest = deform(&a, &DEFAULT);
    let front = render(&a, &rest, &mask, settings);
    // At the fixture's native scale, this row crosses both cheeks.
    let y = 281;
    let row = &front[y * 960..][..960];
    let start = row.iter().position(|p| p >> 24 == 255).unwrap();
    let end = row.iter().rposition(|p| p >> 24 == 255).unwrap();
    for yaw in [-1., -0.5, 0.5, 1.] {
        let mut p = DEFAULT;
        p[HEAD_YAW] = yaw;
        let poses = deform(&a, &p);
        let center = |role, side| {
            let i = a
                .parts
                .iter()
                .position(|part| part.role == role && part.side == side)
                .unwrap();
            let points = &poses[i].vertices;
            points[points.len() / 2][0]
        };
        let left = center(Role::EyeWhite, Side::Left);
        let right = center(Role::EyeWhite, Side::Right);
        let nose = center(Role::Nose, Side::None);
        let gap = (right - left) * 0.2;
        assert!(
            left + gap < nose && nose < right - gap,
            "{yaw}: {left} {nose} {right}"
        );
        // Freeze the mesh to isolate changes to the registered skin.
        let texture = render_animated(&a, &p, &rest, &mask, settings);
        let turned = &texture[y * 960..][..960];
        assert_eq!(turned[start], row[start]);
        assert_eq!(turned[end], row[end]);
        assert_ne!(turned[480], row[480]);
        let classic = |av: &Avatar| render(av, &deform_classic(av, &p), &[], settings);
        assert!(classic(&a) == classic(&plain));
    }
}

#[test]
fn keyed_head_uses_a_portable_sheet_and_keeps_facial_controls() {
    use shigusa::{
        deform::{deform, deform_classic},
        params::*,
        raster::*,
        server::Session,
    };
    let (plain, dir) = common::fixture();
    let manifest = dir.join("avatar.json");
    let mut data: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    data["portraitRig"] = json!("keyed-v1");
    data["headTurn"] = json!({
        "scale": 1, "centers": [386, 1154], "top": 0,
        "eyeX": [330,440], "eyeY": 236, "mouthY": 318,
        "eyeBounds": [[[300,360,210,266],[410,470,210,266]],
                      [[1068,1128,210,266],[1178,1238,210,266]]],
        "points": [[150,0,150,0,918,0,0],[610,0,610,0,1378,0,0],
                   [150,460,150,460,918,460,0],[610,460,610,460,1378,460,0]]
    });
    std::fs::write(&manifest, data.to_string()).unwrap();
    let base = &plain
        .parts
        .iter()
        .find(|p| p.role == Role::Torso)
        .unwrap()
        .levels[0];
    for side in ["left", "right"] {
        save(
            &dir.join(format!("parts/turn_torso_{side}.png")),
            base.width,
            base.height,
            &vec![0xff605040; base.width * base.height],
        )
        .unwrap();
    }
    assert!(load(&dir).is_err());
    assert!(!load_for_viewer(&dir).unwrap().has_portrait_rig());
    let row = [vec![0xff115599; 768], vec![0xff2255bb; 768]].concat();
    let mut sheet = row.repeat(1024);
    // The oblique view moves its own painted brow, including at full yaw.
    for line in sheet.chunks_exact_mut(1536).take(194).skip(188) {
        for start in [305, 1073] {
            line[start..start + 50].fill(0xff293e71);
        }
    }
    save(&dir.join("parts/turn_head.png"), 1536, 1024, &sheet).unwrap();
    let a = load(&dir).unwrap();
    assert!(Session::new(&a).settings.view.painted);
    data["headTurn"]["points"][0][2] = json!(800);
    std::fs::write(&manifest, data.to_string()).unwrap();
    assert!(load(&dir).is_err());
    std::fs::remove_dir_all(dir).unwrap();

    let render_pose = |avatar: &Avatar, p: Params, painted, threads| {
        let settings = Settings {
            width: 256,
            height: 320,
            threads,
            view: View {
                painted,
                ..View::portrait()
            },
            ..Settings::default()
        };
        let poses = if painted {
            deform(avatar, &p)
        } else {
            deform_classic(avatar, &p)
        };
        render_animated(avatar, &p, &poses, &[], settings)
    };
    let front = render_pose(&a, DEFAULT, true, 1);
    assert!(front == render_pose(&plain, DEFAULT, true, 1));
    for yaw in [-1., -0.5, 0.5, 1.] {
        let mut p = DEFAULT;
        p[HEAD_YAW] = yaw;
        assert!(render_pose(&a, p, false, 1) == render_pose(&plain, p, false, 1));
        let turned = render_pose(&a, p, true, 1);
        assert!(turned != front);
        assert!(turned == render_pose(&a, p, true, 3));
        if yaw.abs() == 1. {
            assert_eq!(
                turned[65 * 256 + 128],
                if yaw < 0. { 0xff115599 } else { 0xff2255bb }
            );
        }
        for channel in [BLINK, GAZE_X, MOUTH_OPEN, BROW_RAISE_L] {
            let mut q = p;
            q[channel] = 1.;
            assert!(
                turned != render_pose(&a, q, true, 1),
                "channel {channel} at {yaw}"
            );
        }
    }
}
