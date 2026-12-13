mod common;
use serde_json::{Value, json};
use shigusa::{avatar::*, deform::deform, params::*, server::Session};

fn cast() -> [Avatar; 2] {
    let (mut human, dir) = common::fixture();
    let path = dir.join("avatar.json");
    let mut data: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for part in data["parts"].as_array_mut().unwrap() {
        if part["role"] == "ear" {
            part["rect"]["y"] = json!(80);
        }
    }
    std::fs::write(&path, data.to_string()).unwrap();
    let mut cat = load(&dir).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    human.id = "human".into();
    cat.id = "cat".into();
    [cat, human]
}

#[test]
fn ear_tips_move_independently_while_roots_stay_attached() {
    let [cat, human] = cast();
    assert!(cat.cat_ears && !human.cat_ears);
    let rest = deform(&cat, &DEFAULT);
    for (side, channel, direction) in [(Side::Left, EAR_L, 1.), (Side::Right, EAR_R, -1.)] {
        let index = cat
            .parts
            .iter()
            .position(|part| part.role == Role::Ear && part.side == side)
            .unwrap();
        let tip = if side == Side::Left {
            0
        } else {
            cat.parts[index].mesh.cols
        };
        let root = rest[index].vertices.len() - 1 - tip;
        for lift in [-1., 1.] {
            let mut p = DEFAULT;
            p[channel] = lift;
            let posed = deform(&cat, &p);
            let dx = posed[index].vertices[tip][0] - rest[index].vertices[tip][0];
            assert!(direction * lift * dx > 5.);
            assert_eq!(rest[index].vertices[root], posed[index].vertices[root]);
            for (i, other) in posed.iter().enumerate() {
                if i != index {
                    assert_eq!(other.vertices, rest[i].vertices);
                }
            }
            assert_eq!(
                deform(&human, &p)[index].vertices,
                deform(&human, &DEFAULT)[index].vertices
            );
        }
        let mut p = DEFAULT;
        p[SWAY_EXTRA] = 0.5;
        assert!(deform(&cat, &p)[index].vertices[tip][0] > rest[index].vertices[tip][0]);
    }
}

#[test]
fn ears_do_not_fold_over_at_maximum_sway() {
    let [cat, _] = cast();
    for yaw in [-1., 0., 1.] {
        for lift in [-1., 1.] {
            for sway in [-1., 1.] {
                let mut p = DEFAULT;
                p[HEAD_YAW] = yaw;
                p[EAR_L..=EAR_R].fill(lift);
                p[SWAY_EXTRA] = sway;
                for (part, pose) in cat.parts.iter().zip(deform(&cat, &p)) {
                    if part.role != Role::Ear {
                        continue;
                    }
                    let w = part.mesh.cols + 1;
                    for row in 0..part.mesh.rows {
                        for col in 0..part.mesh.cols {
                            let i = row * w + col;
                            let quad = [i, i + 1, i + 1 + w, i + w].map(|j| pose.vertices[j]);
                            for j in 0..4 {
                                let [x, y] = quad[j];
                                let [u, v] = quad[(j + 1) % 4];
                                let [a, b] = quad[(j + 2) % 4];
                                assert!((u - x) * (b - y) > (v - y) * (a - x));
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ears_follow_expressions_and_ignore_speech_and_walk_reset() {
    let cast = cast();
    let mut s = Session::new(&cast[0]);
    let hello = s.hello(&cast, 1);
    assert_eq!(hello["earPoses"]["wink"], json!([-0.25, 0.6]));
    assert_eq!(
        hello["params"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["id"] == "earL" || p["id"] == "earR")
            .count(),
        2
    );
    s.apply(r#"{"type":"motion","sway":false}"#, &cast).unwrap();
    for name in ["sad", "smile", "wink", "neutral"] {
        s.animator.preset(name, false).unwrap();
        for _ in 0..30 {
            s.animator.step(0.04);
        }
        assert_eq!(s.animator.manual[EAR_L..=EAR_R], ear_pose(name));
    }
    let cmd = r#"{"type":"param","id":"earL","value":0.8}"#;
    s.apply(cmd, &cast).unwrap();
    s.apply(r#"{"type":"mouthShape","id":"a"}"#, &cast).unwrap();
    s.apply(r#"{"type":"walk","action":"reset"}"#, &cast)
        .unwrap();
    for _ in 0..240 {
        assert_eq!(s.animator.step(0.04)[EAR_L..=EAR_R], [0.8, 0.]);
    }
    s.apply(r#"{"type":"character","id":"human"}"#, &cast)
        .unwrap();
    let hello = s.hello(&cast, 1);
    assert!(hello.get("earPoses").is_none());
    assert!(
        !hello["params"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == "earL" || p["id"] == "earR")
    );
    assert!(s.apply(cmd, &cast).is_none());
    s.apply(r#"{"type":"character","id":"cat"}"#, &cast)
        .unwrap();
    assert_eq!(s.animator.step(0.)[EAR_L..=EAR_R], [0., 0.]);
}

#[test]
fn idle_flick_is_brief_and_one_sided() {
    let cast = cast();
    let mut s = Session::new(&cast[0]);
    let mut seen = false;
    for _ in 0..210 {
        let p = s.animator.step(1. / 30.);
        assert!(p[EAR_L] == 0. || p[EAR_R] == 0.);
        if p[EAR_L].abs() + p[EAR_R].abs() > 0.1 {
            seen = true;
            for _ in 0..12 {
                s.animator.step(1. / 30.);
            }
            assert_eq!(s.animator.step(0.)[EAR_L..=EAR_R], [0., 0.]);
            break;
        }
    }
    assert!(seen);
}
