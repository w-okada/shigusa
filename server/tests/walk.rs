mod common;
use common::full;
use shigusa::{avatar::*, deform::deform, params::*, server::Session};

fn leg(a: &Avatar, side: Side) -> usize {
    a.parts
        .iter()
        .position(|p| p.role == Role::Leg && p.side == side)
        .unwrap()
}
fn near(a: Point, b: Point) {
    assert!(
        (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-7,
        "{a:?} differs from {b:?}"
    );
}
#[test]
fn manual_legs_are_independent() {
    let a = full();
    for (i, side, other) in [(0, Side::Left, Side::Right), (1, Side::Right, Side::Left)] {
        let moving = leg(&a, side);
        let fixed = leg(&a, other);
        for (ch, value) in [(LEG_L + i, -1.), (LEG_L + i, 1.), (KNEE_L + i, 1.)] {
            let mut p = DEFAULT;
            p[ch] = value;
            let poses = deform(&a, &p);
            for (&q, &q0) in poses[fixed].vertices.iter().zip(&a.parts[fixed].grid) {
                near(q, q0);
            }
            let sole = poses[moving].vertices.last().unwrap()[1];
            let rest = a.parts[moving].grid.last().unwrap()[1];
            assert!((sole - rest).abs() > 50.);
        }
    }
}

#[test]
fn narrow_gait_keeps_room_between_shoes() {
    let mut a = full();
    a.tuning.walk_inset_scale = 0.36;
    let left = leg(&a, Side::Left);
    let right = leg(&a, Side::Right);
    for action in ["walk", "forward"] {
        let mut anim = Session::new(&a).animator;
        anim.walk.configure(Some(action), None, Some(1.)).unwrap();
        for _ in 0..132 {
            let p = anim.step(1. / 30.);
            let poses = deform(&a, &p);
            // Sample one column inside each shoe on the bottom mesh row.
            let sole = |i: usize, col: usize| {
                let mesh = a.parts[i].mesh;
                poses[i].vertices[mesh.rows * (mesh.cols + 1) + col][0]
            };
            assert!(sole(left, 7) < sole(right, 1));
        }
    }
}
#[test]
fn stance_shoe_stays_fixed_during_each_step() {
    let a = full();
    for action in ["forward", "walk"] {
        let mut anim = Session::new(&a).animator;
        anim.walk.configure(Some(action), Some(1.), None).unwrap();
        if action == "forward" {
            anim.step(0.65);
        }
        let mut previous_distance = 10.;
        for step in 0..6 {
            let side = step % 2;
            let stance = leg(&a, if side == 0 { Side::Right } else { Side::Left });
            let mut first = None;
            for n in 1..=28 {
                let p = anim.step(0.02);
                if n == 14 {
                    assert!(p[KNEE_L + side] > 0.99);
                    assert!(p[KNEE_R - side] < 1e-8);
                }
                assert!(p[DISTANCE] <= previous_distance + 1e-8);
                previous_distance = p[DISTANCE];
                let poses = deform(&a, &p);
                let sole = *poses[stance].vertices.last().unwrap();
                near(sole, *first.get_or_insert(sole));
                if action == "walk" {
                    near(sole, *a.parts[stance].grid.last().unwrap());
                }
                for part in &poses {
                    assert!(part.vertices.iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        let p = anim.step(0.02);
        if action == "forward" {
            assert_eq!(anim.walk.action(), "stop");
            assert_eq!(p[LEG_L..], DEFAULT[LEG_L..]);
        } else {
            assert_eq!(anim.walk.action(), "walk");
        }
    }
}
#[test]
fn walk_controls_are_local_to_the_full_avatar() {
    let (mut bust, path) = common::fixture();
    std::fs::remove_dir_all(path).unwrap();
    bust.id = "bust".into();
    let cast = [bust, full()];
    let mut s = Session::new(&cast[0]);
    let go = r#"{"type":"walk","action":"forward","speed":1.8}"#;
    assert_eq!(s.apply(go, &cast), None);
    assert_eq!(
        s.apply(r#"{"type":"character","id":"full"}"#, &cast),
        Some(true)
    );
    for bad in [
        r#"{"type":"walk","action":"bad"}"#,
        r#"{"type":"walk","speed":false}"#,
        r#"{"type":"walk","softness":false}"#,
        r#"{"type":"walk"}"#,
    ] {
        assert_eq!(s.apply(bad, &cast), None);
    }
    let mut second = Session::new(&cast[1]);
    assert_eq!(s.apply(go, &cast), Some(false));
    for _ in 0..15 {
        s.animator.step(0.1);
    }
    let distance = s.animator.step(0.)[DISTANCE];
    assert!(distance > 0. && distance < 10.);
    assert_eq!(second.animator.step(0.1)[DISTANCE], 0.);
    s.apply(r#"{"type":"walk","action":"stop"}"#, &cast)
        .unwrap();
    let p = s.animator.step(0.3);
    assert_eq!(p[DISTANCE], distance);
    assert_eq!(&p[LEG_L..=KNEE_R], &[0.; 4]);
    s.apply(r#"{"type":"param","id":"kneeR","value":1}"#, &cast)
        .unwrap();
    s.apply(r#"{"type":"walk","action":"reset"}"#, &cast)
        .unwrap();
    assert_eq!(s.animator.step(0.1)[LEG_L..], DEFAULT[LEG_L..]);
    s.apply(go, &cast).unwrap();
    s.animator.step(0.4);
    s.apply(r#"{"type":"character","id":"bust"}"#, &cast)
        .unwrap();
    assert_eq!(s.animator.step(0.2)[LEG_L..], DEFAULT[LEG_L..]);
}

#[test]
fn footfalls_preserve_positions_and_velocities() {
    // Sample immediately around each contact, independent of the display FPS.
    // A stationary stance shoe alone doesn't catch jumps at the handoff.
    const H: f64 = 0.0001;
    for (action, style) in [("forward", 0.), ("walk", 0.), ("forward", 1.), ("walk", 1.)] {
        let sample = |time: f64| {
            let mut walk = shigusa::walk::Walk::default();
            walk.configure(Some(action), None, Some(style)).unwrap();
            let mut p = DEFAULT;
            let setup = if action == "forward" { 0.65 } else { 0. };
            walk.step((setup + time).max(0.), &mut p);
            p
        };
        for contact in 0..=6 {
            let t = contact as f64 * 0.56;
            let before = sample(t - H);
            let at = sample(t);
            let after = sample(t + H);
            for i in (LEG_L..at.len()).chain([ARM_L, ARM_R, BODY_ROLL, BODY_YAW]) {
                let left = (at[i] - before[i]) / H;
                let right = (after[i] - at[i]) / H;
                assert!(
                    (right - left).abs() < 0.02,
                    "{action} step {contact} channel {i}: {left} -> {right}"
                );
            }
        }
    }
}

#[test]
fn softer_gait_narrows_footprints_and_reduces_arm_swing() {
    let sample = |style: Option<f64>| {
        let mut walk = shigusa::walk::Walk::default();
        walk.configure(Some("forward"), None, style).unwrap();
        let mut p = DEFAULT;
        walk.step(0.65 + 2. * 0.56, &mut p);
        p
    };
    let standard = sample(None);
    assert_eq!(standard, sample(Some(0.)));
    let mid = sample(Some(0.5));
    let soft = sample(Some(1.));
    for ch in [INSET_L, INSET_R] {
        assert!(standard[ch] < mid[ch] && mid[ch] < soft[ch]);
    }
    for ch in [DISTANCE, WALK_TURN, LEG_L, LEG_R] {
        assert!(standard[ch].abs() > mid[ch].abs() && mid[ch].abs() > soft[ch].abs());
    }
    assert!((soft[ARM_L] - soft[ARM_R]).abs() < (standard[ARM_L] - standard[ARM_R]).abs());
}

#[test]
fn changing_style_mid_step_keeps_the_supporting_shoe_planted() {
    let cast = [full()];
    for action in ["walk", "forward"] {
        let mut s = Session::new(&cast[0]);
        s.apply(
            &format!(r#"{{"type":"walk","action":"{action}","softness":1}}"#),
            &cast,
        )
        .unwrap();
        if action == "forward" {
            s.animator.step(0.65);
        }
        for step in 0..6 {
            let stance = leg(
                &cast[0],
                if step % 2 == 0 {
                    Side::Right
                } else {
                    Side::Left
                },
            );
            let mut first = None;
            for n in 0..28 {
                if n == 10 {
                    s.apply(
                        &format!(r#"{{"type":"walk","softness":{}}}"#, step % 2),
                        &cast,
                    )
                    .unwrap();
                }
                let pose = deform(&cast[0], &s.animator.step(0.02));
                let sole = *pose[stance].vertices.last().unwrap();
                near(sole, *first.get_or_insert(sole));
            }
        }
        if action == "forward" {
            assert_eq!(s.animator.step(0.01)[LEG_L..], DEFAULT[LEG_L..]);
        }
    }
}

#[test]
fn interrupted_steps_blend_from_the_current_pose() {
    let mut walk = shigusa::walk::Walk::default();
    let mut previous = DEFAULT;
    for (action, dt) in [
        ("forward", 1.49),
        ("walk", 0.12),
        ("stop", 0.05),
        ("walk", 0.6),
        ("forward", 0.1),
        ("stop", 0.3),
    ] {
        walk.configure(Some(action), None, None).unwrap();
        let mut current = DEFAULT;
        walk.step(0., &mut current);
        for (a, b) in current.into_iter().zip(previous) {
            assert!(
                (a - b).abs() < 1e-8,
                "{action} changed position: {a} vs {b}"
            );
        }
        previous = DEFAULT;
        walk.step(dt, &mut previous);
    }
    assert_eq!(&previous[LEG_L..=KNEE_R], &[0.; 4]);
}

#[test]
fn portrait_offers_in_place_motion_without_leg_controls() {
    let (bust, path) = common::fixture();
    std::fs::remove_dir_all(path).unwrap();
    let cast = [bust];
    let mut s = Session::new(&cast[0]);
    let hello = s.hello(&cast, 1);
    assert_eq!(hello["canWalk"], false);
    assert_eq!(hello["canWalkInPlace"], true);
    assert_eq!(
        s.apply(r#"{"type":"walk","action":"forward"}"#, &cast),
        None
    );
    assert_eq!(
        s.apply(r#"{"type":"param","id":"legR","value":1}"#, &cast),
        None
    );
    s.animator.breath = false;
    s.animator.sway = false;
    let rest = s.step(&cast, 0.);
    s.apply(r#"{"type":"walk","action":"walk"}"#, &cast)
        .unwrap();
    let moving = s.step(&cast, 0.28);
    assert_ne!(rest[0].vertices, moving[0].vertices);
    s.apply(r#"{"type":"walk","action":"stop"}"#, &cast)
        .unwrap();
    assert_eq!(s.step(&cast, 0.4)[0].vertices, rest[0].vertices);
}

fn combined_artwork(split_height: usize, cut: bool) -> Avatar {
    let (_, path) = common::fixture();
    let file = path.join("avatar.json");
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    data["canvas"]["height"] = 2400.into();
    data["content"] = serde_json::json!({"top":48,"bottom":2300,"cut":cut});
    data["tuning"] = serde_json::json!({"fixedFromY":1250});
    let torso = data["parts"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["role"] == "torso")
        .unwrap();
    torso["rect"] = serde_json::json!({"x":280,"y":476,"w":400,"h":1824});
    std::fs::write(file, data.to_string()).unwrap();
    let image = path.join("parts/torso.png");
    let mut pixels = vec![0xffffffff; 400 * 1824];
    for row in pixels.chunks_exact_mut(400).rev().take(split_height) {
        row[160..240].fill(0);
    }
    save(&image, 400, 1824, &pixels).unwrap();
    let a = load(&path).unwrap();
    std::fs::remove_dir_all(path).unwrap();
    a
}

#[test]
fn combined_artwork_needs_two_separated_legs() {
    assert!(!combined_artwork(0, false).can_walk());
    assert!(!combined_artwork(180, false).can_walk());
    let cropped = combined_artwork(264, true);
    assert!(!cropped.can_walk());
    assert!(cropped.can_walk_in_place());
    let a = combined_artwork(724, false);
    assert!(a.can_walk());
    let i = a.parts.iter().position(|p| p.role == Role::Torso).unwrap();
    let torso = &a.parts[i];
    for side in [0, 1] {
        let mut p = DEFAULT;
        p[KNEE_L + side] = 1.;
        let pose = deform(&a, &p);
        for (j, q) in torso.grid.iter().enumerate().filter(|(_, q)| q[1] > 2290.) {
            if usize::from(q[0] >= 480.) == side {
                assert!(pose[i].vertices[j][1] < q[1] - 90.);
            } else {
                near(pose[i].vertices[j], *q);
            }
        }
    }
}

#[test]
fn long_skirt_allows_short_steps_with_independent_feet() {
    // 1.1 face widths of separated artwork below the hem, including the shoes.
    let a = combined_artwork(264, false);
    let i = a.parts.iter().position(|p| p.role == Role::Torso).unwrap();
    let torso = &a.parts[i];
    let mut session = Session::new(&a);
    let cast = std::slice::from_ref(&a);
    for action in ["walk", "forward", "reset"] {
        let message = serde_json::json!({"type":"walk", "action":action});
        assert_eq!(session.apply(&message.to_string(), cast), Some(false));
    }
    for side in [0, 1] {
        let mut p = DEFAULT;
        p[KNEE_L + side] = 1.;
        let pose = deform(&a, &p);
        // The fabric follows the knee above the hem. No row should fold
        // over the next as the exposed shin shortens.
        let vertices = &pose[i].vertices;
        for (a, b) in vertices.iter().zip(&vertices[torso.mesh.cols + 1..]) {
            assert!(a[1] < b[1]);
        }
        for (&q, &v) in torso.grid.iter().zip(vertices) {
            if q[1] > 2290. {
                if usize::from(q[0] >= 480.) == side {
                    assert!((40.0..90.0).contains(&(q[1] - v[1])));
                } else {
                    near(v, q);
                }
            }
        }
    }
}
