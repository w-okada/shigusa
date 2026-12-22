use shigusa::{
    animator::Mode,
    avatar::load,
    params::*,
    raster::{self, ViewPreset},
    server::Session,
};
use std::path::Path;

fn ito() -> shigusa::avatar::Avatar {
    load(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5"),
    )
    .unwrap()
}

fn legacy_ito() -> shigusa::avatar::Avatar {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("avatar.json")).unwrap()).unwrap();
    manifest["portraitRig"] = "ito-v1".into();
    shigusa::avatar::load_bytes("legacy", &serde_json::to_vec(&manifest).unwrap(), |file| {
        assert!(!file.starts_with("parts/turn_full_"));
        Ok(std::fs::read(dir.join(file))?)
    })
    .unwrap()
}

#[test]
fn painted_view_selection_and_fallback() {
    let cast = [ito()];
    let mut session = Session::new(&cast[0]);
    session.settings.width = 240;
    session.settings.height = 320;
    let hello = session.hello(&cast, 1);
    assert_eq!(hello["hasPaintedViews"], true);
    assert_eq!(hello["view"]["painted"], true);
    let mut check = |command: &str, painted: bool| {
        session.apply(command, &cast).unwrap();
        let poses = session.step(&cast, 0.05);
        let actual = session.render(&cast, &poses);
        let classic = raster::render(&cast[0], &poses, &session.visible, session.settings);
        assert_eq!(actual != classic, painted, "{command}");
    };
    check(r#"{"type":"mode","value":"manual"}"#, true);
    check(r#"{"type":"view","painted":false}"#, false);
    check(r#"{"type":"view","zoom":1.1}"#, false);
    check(r#"{"type":"view","preset":"face"}"#, true);
    check(
        r#"{"type":"part","id":"hair_front","visible":false}"#,
        false,
    );
    check(r#"{"type":"part","id":"hair_front","visible":true}"#, true);
    check(r#"{"type":"view","preset":"full"}"#, true);
    check(r#"{"type":"view","painted":false}"#, false);
    check(r#"{"type":"view","painted":true}"#, true);
    check(
        r#"{"type":"part","id":"hair_front","visible":false}"#,
        false,
    );
    check(r#"{"type":"part","id":"hair_front","visible":true}"#, true);
    check(r#"{"type":"view","preset":"portrait","zoom":0.4}"#, true);
    check(r#"{"type":"view","preset":"portrait"}"#, true);
    check(r#"{"type":"walk","action":"walk"}"#, true);
    check(r#"{"type":"view","preset":"full"}"#, true);
    check(r#"{"type":"view","preset":"face"}"#, true);
    check(r#"{"type":"walk","action":"forward"}"#, true);
    check(r#"{"type":"view","painted":false}"#, false);
    assert_eq!(session.apply(r#"{"type":"view","painted":1}"#, &cast), None);
}

#[test]
fn classic_ito_fringe_stays_on_the_temple_during_turns() {
    let cast = [ito()];
    let a = &cast[0];
    assert_eq!(a.tuning.classic_yaw_height, Some(0.43));
    assert_eq!(a.tuning.yaw_height, 0.55);
    let mut session = Session::new(a);
    session.animator.mode = Mode::Manual;
    session.animator.auto_blink = false;
    session.animator.breath = false;
    session.animator.sway = false;
    // Center the resting head in a square crop at native texture resolution.
    let [x, y] = a.landmarks.head_center;
    let (cw, ch) = (a.canvas.width as f64, a.canvas.height as f64);
    const SIZE: usize = 512;
    let size = SIZE as f64;
    session.settings = raster::Settings {
        width: SIZE,
        height: SIZE,
        bg: 0,
        view: raster::View {
            preset: None,
            painted: false,
            zoom: cw.max(ch) / size,
            pan_x: (cw - 2. * x) / size,
            pan_y: (2. * y - ch) / size,
        },
        ..Default::default()
    };
    let fringe = a.parts.iter().position(|p| p.id == "hair_front").unwrap();
    for yaw in [-1., -0.5, 0.5, 1.] {
        session.animator.manual[HEAD_YAW] = yaw;
        let poses = session.step(&cast, 0.);
        session.visible[fringe] = true;
        let full = session.render(&cast, &poses);
        session.visible[fringe] = false;
        let under = session.render(&cast, &poses);
        // Compare the outward silhouettes at eye and ear height.
        let edge = |row: &[u32]| {
            let opaque = |pixel: &u32| pixel >> 24 >= 128;
            if yaw < 0. {
                row.iter().position(opaque).unwrap()
            } else {
                row.iter().rev().position(opaque).unwrap()
            }
        };
        for y in 220..292 {
            let row = y * SIZE..(y + 1) * SIZE;
            assert!(
                edge(&full[row.clone()]) + 2 >= edge(&under[row]),
                "yaw={yaw} row={y}"
            );
        }
    }
}

#[test]
fn full_view_keeps_the_painted_head_and_the_walking_mesh_joined() {
    for (cast, legacy) in [([ito()], false), ([legacy_ito()], true)] {
        let (width, height) = (270, 480);
        for (yaw, action) in [(-1., "walk"), (0., "walk"), (1., "forward")] {
            let mut s = Session::new(&cast[0]);
            s.settings.width = width;
            s.settings.height = height;
            s.settings.view.preset = Some(ViewPreset::Full);
            s.animator.mode = Mode::Manual;
            s.animator.manual[HEAD_YAW] = yaw;
            s.animator.manual[BODY_YAW] = yaw;
            s.animator.walk.configure(Some(action), None, None).unwrap();
            for dt in [0., 0.32, 0.29, 0.28, 0.28] {
                let poses = s.step(&cast, dt);
                let frame = s.render(&cast, &poses);
                let classic = raster::render(&cast[0], &poses, &s.visible, s.settings);
                let halfway = width * height / 2;
                assert!(frame[..halfway] != classic[..halfway]);
                assert_eq!(frame[halfway..] == classic[halfway..], legacy && yaw == 0.);
                // The solid centre of the blouse and skirt crosses the join, even
                // when the avatar is farthest away during a forward stride.
                for row in height / 3..height / 2 {
                    let center = row * width + width / 2;
                    assert!(
                        !frame[center - 4..=center + 4].contains(&s.settings.bg),
                        "{action} gap at row {row}"
                    );
                }
                s.settings.threads = 4;
                assert!(frame == s.render(&cast, &poses));
                s.settings.threads = 1;
            }
        }
    }
}

#[test]
fn both_shoes_follow_the_body_independently_of_the_face() {
    for (cast, legacy) in [([ito()], false), ([legacy_ito()], true)] {
        let mut s = Session::new(&cast[0]);
        let (width, height) = (540, 960);
        s.settings.width = width;
        s.settings.height = height;
        s.settings.view.preset = Some(ViewPreset::Full);
        s.animator.mode = Mode::Manual;
        s.animator.breath = false;
        s.animator.sway = false;
        let bg = s.settings.bg;
        let mut frame = |head, body| {
            s.animator.manual[HEAD_YAW] = head;
            s.animator.manual[BODY_YAW] = body;
            let poses = s.step(&cast, 0.);
            s.render(&cast, &poses)
        };
        let front = frame(0., 0.);
        let lower = width * height / 2;
        assert!(front[lower..] == frame(1., 0.)[lower..]);
        // Scan across both ankles and the toe boxes, above the nearer sole.
        let edges = |image: &[u32], y| {
            let row = &image[y * width..(y + 1) * width];
            [
                row.iter().position(|&p| p != bg).unwrap() as i32,
                row.iter().rposition(|&p| p != bg).unwrap() as i32,
            ]
        };
        let offsets = |image: &[u32]| {
            let ankles = edges(image, 826);
            let toes = edges(image, 888);
            [toes[0] - ankles[0], toes[1] - ankles[1]]
        };
        // The two depth offsets cancel when counting both shoes below the
        // ankles. Shearing the toe boxes used to shrink this area on a turn.
        let shoe_area = |image: &[u32]| {
            image[826 * width..]
                .iter()
                .filter(|&&pixel| pixel != bg)
                .count()
        };
        let area = shoe_area(&front);
        let neutral = offsets(&front);
        for yaw in [-1., -0.5, 0.5, 1.] {
            let turned = frame(-yaw, yaw);
            let turned_area = shoe_area(&turned);
            if legacy {
                assert!(
                    turned_area.abs_diff(area) * 100 < 5 * area,
                    "{yaw} area {turned_area} vs {area}"
                );
            } else if yaw.abs() == 1. {
                // In the painted three-quarter views both sidewalls and heels
                // are visible. The legacy toe rotation cannot create this area.
                assert!(
                    (area * 12 / 10..area * 16 / 10).contains(&turned_area),
                    "{yaw} area {turned_area} vs {area}"
                );
            }
            let mut toe = offsets(&turned);
            let mut reference = neutral;
            if !legacy {
                // At the near shoe, y=888 cuts the heel. Follow the lower
                // toe box at y=913, where the far shoe has ended.
                let near = usize::from(yaw < 0.);
                let soles = edges(&turned, 913);
                let row =
                    &turned[826 * width + near * width / 2..826 * width + (near + 1) * width / 2];
                let ankle = (row.iter().position(|&p| p != bg).unwrap()
                    + row.iter().rposition(|&p| p != bg).unwrap()
                    + near * width)
                    / 2;
                toe[near] = (soles[0] + soles[1]) / 2 - ankle as i32;
                reference[near] = 0;
            }
            for side in 0..2 {
                assert!(
                    (toe[side] - reference[side]) as f64 / yaw > 12.,
                    "{yaw} {toe:?} {neutral:?}"
                );
            }
            assert!(turned[lower..] == frame(yaw, yaw)[lower..]);
        }
    }
}

#[test]
fn walking_keeps_the_painted_face_in_frame_and_returns_to_rest() {
    let cast = [ito()];
    let (width, height) = (216, 288);
    for (preset, yaw) in [(ViewPreset::Portrait, -1.), (ViewPreset::Face, 1.)] {
        let mut s = Session::new(&cast[0]);
        s.settings.width = width;
        s.settings.height = height;
        s.settings.view.preset = Some(preset);
        s.animator.mode = Mode::Manual;
        s.animator.breath = false;
        s.animator.auto_blink = false;
        s.animator.sway = false;
        s.animator.manual[HEAD_YAW] = yaw;
        s.animator.manual[BODY_YAW] = yaw;
        let frame = |s: &mut Session, dt| {
            let poses = s.step(&cast, dt);
            s.render(&cast, &poses)
        };
        let rest = frame(&mut s, 0.);
        for action in ["walk", "forward"] {
            s.animator.walk.configure(Some(action), None, None).unwrap();
            let first = frame(&mut s, 0.001);
            // A stride starts at zero velocity. A texture switch here would
            // change the entire face before either foot has moved.
            let delta: usize = first
                .iter()
                .zip(&rest)
                .map(|(a, b)| (a & 255).abs_diff(b & 255) as usize)
                .sum();
            assert!(
                delta < rest.len(),
                "{preset:?} {action} start delta {delta}"
            );
            let moving = frame(&mut s, 0.65);
            assert!(moving != rest);
            if action == "forward" {
                // At maximum distance the face must still be in the close-up.
                let top = moving.iter().position(|&p| p != s.settings.bg).unwrap() / width;
                assert!(
                    (height / 10..height / 3).contains(&top),
                    "{preset:?} top {top}"
                );
                for _ in 0..6 {
                    s.step(&cast, 0.56);
                }
            } else {
                s.animator.walk.configure(Some("stop"), None, None).unwrap();
            }
            assert!(frame(&mut s, 0.3) == rest);
        }
    }
}

#[test]
fn painted_blink_preserves_the_hair_and_supports_winking() {
    let cast = [ito()];
    let mut s = Session::new(&cast[0]);
    s.animator.mode = Mode::Manual;
    s.animator.breath = false;
    s.animator.auto_blink = false;
    s.animator.sway = false;
    s.settings.width = 500;
    s.settings.height = 650;
    s.settings.view.preset = Some(ViewPreset::Face);
    // Ito's face crop spans canvas y=69.2..690.5 at this aspect ratio.
    let pixel = |x: f64, y: f64| {
        let scale = 650. / 621.3;
        ((y - 69.2) * scale) as usize * 500 + (250. + (x - 764.) * scale) as usize
    };
    for (head, hair, iris) in [
        (
            0.,
            [(680., 323.), (659., 335.), (866., 334.), (871., 342.)],
            (701., 349.),
        ),
        (
            1.,
            [(758., 336.), (770., 330.), (781., 324.), (808., 324.)],
            (804., 349.),
        ),
    ] {
        s.animator.manual = DEFAULT;
        s.animator.manual[HEAD_YAW] = head;
        s.animator.manual[BODY_YAW] = -head;
        let poses = s.step(&cast, 0.);
        let open = s.render(&cast, &poses);
        for eye in [0.65, 0.3, 0.] {
            s.animator.manual[EYE_OPEN_L] = eye;
            s.animator.manual[EYE_OPEN_R] = eye;
            let poses = s.step(&cast, 0.);
            let closed = s.render(&cast, &poses);
            for (x, y) in hair {
                let i = pixel(x, y);
                assert_eq!(open[i], closed[i], "head={head} eye={eye} ({x},{y})");
            }
            if eye == 0. {
                let i = pixel(iris.0, iris.1);
                assert!(open[i].to_le_bytes()[0] < 160 && closed[i].to_le_bytes()[0] > 200);
                s.settings.threads = 4;
                assert!(closed == s.render(&cast, &poses));
                s.settings.threads = 1;
            }
        }
        s.animator.manual[EYE_OPEN_R] = 1.;
        let poses = s.step(&cast, 0.);
        let wink = s.render(&cast, &poses);
        let x = pixel(iris.0, iris.1);
        assert_ne!(wink[x], open[x]);
        for (a, b) in open.chunks_exact(500).zip(wink.chunks_exact(500)) {
            assert_eq!(&a[333..], &b[333..]);
        }
    }
}

#[test]
fn cached_motion_matches_fresh_render_across_expressions_and_crops() {
    let cast = [ito()];
    let mut s = Session::new(&cast[0]);
    s.animator.mode = Mode::Manual;
    s.animator.breath = false;
    s.animator.sway = false;
    s.animator.auto_blink = false;
    s.settings.threads = 4;
    s.settings.bg = 0x7f312313;
    for (preset, width, pan, zoom, head, body) in [
        (ViewPreset::Portrait, 254, 0., 1., 0.47, -0.3),
        (ViewPreset::Portrait, 254, 0., 1., -0.4, -0.3),
        (ViewPreset::Portrait, 254, 0., 1., -0.4, 0.2),
        (ViewPreset::Portrait, 254, 0.31, 1., -0.4, 0.2),
        (ViewPreset::Face, 320, -0.24, 1.5, 0., 0.),
        (ViewPreset::Full, 326, 0., 1., -1., 1.),
        (ViewPreset::Full, 320, 0., 2., 1., 1.),
    ] {
        s.settings.width = width;
        s.settings.height = 396;
        s.settings.view.preset = Some(preset);
        s.settings.view.pan_x = pan;
        s.settings.view.zoom = zoom;
        let p = &mut s.animator.manual;
        p[HEAD_YAW] = head;
        p[BODY_YAW] = body;
        p[HEAD_ROLL] = -0.42;
        p[BODY_ROLL] = 0.19;
        p[HEAD_PITCH] = 0.2;
        p[ARM_R] = 0.31;
        for (blink, mouth) in [(0., 0.), (1., 0.), (0.3, 0.85), (0., 0.)] {
            s.animator.manual[BLINK] = blink;
            s.animator.manual[MOUTH_OPEN] = mouth;
            let poses = s.step(&cast, 1. / 30.);
            let actual = s.render(&cast, &poses);
            let mut reference = s.settings;
            reference.simd = false;
            reference.cull = false;
            reference.threads = 1;
            let expected = raster::render_animated(
                &cast[0],
                &s.animator.manual,
                &poses,
                &s.visible,
                reference,
            );
            assert!(
                actual == expected,
                "{preset:?} {head} {body} {blink} {mouth}"
            );
        }
    }
}

#[test]
fn continuous_turn_matches_unculled_scalar_pixels() {
    let cast = [ito()];
    let mut fast = Session::new(&cast[0]);
    let mut reference = Session::new(&cast[0]);
    reference.settings.cull = false;
    reference.settings.simd = false;
    for i in 0..36 {
        let t = i as f64 * 0.23;
        for s in [&mut fast, &mut reference] {
            s.animator.auto_blink = false;
            s.animator.pointer = [0.96 * t.cos(), 0.4 * t.sin()];
            s.settings.width = 246 + 2 * (i % 4);
            s.settings.height = 338;
            s.settings.view.preset =
                Some([ViewPreset::Full, ViewPreset::Portrait, ViewPreset::Face][i % 3]);
            s.settings.view.pan_y = 0.2 * t.sin();
            s.settings.view.pan_x = 0.6 * t.cos();
            s.settings.bg = if i % 2 == 0 { 0 } else { 0xff130f07 };
        }
        let a = fast.step(&cast, 1. / 30.);
        let b = reference.step(&cast, 1. / 30.);
        assert!(
            fast.render(&cast, &a) == reference.render(&cast, &b),
            "turn frame {i}"
        );
    }
}

#[test]
fn keyed_cat_ears_remain_independent_at_every_turn() {
    for id in [
        "generated-8c655b4b616ca31983bf7d0c5443fa26", // こと
        "generated-44d7429358c55794764c442b7c56cd37", // ジン
    ] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(id);
        let cast = [load(&dir).unwrap()];
        let a = &cast[0];
        assert!(a.cat_ears && a.can_walk());
        let mut session = Session::new(a);
        let hello = session.hello(&cast, 1);
        assert_eq!(hello["hasPaintedViews"], true);
        assert_eq!(hello["view"]["painted"], true);
        session.settings.width = 384;
        session.settings.height = 460;
        session.settings.view = raster::View::portrait();
        session.animator.mode = Mode::Manual;
        session.animator.breath = false;
        session.animator.auto_blink = false;
        session.animator.sway = false;
        let mut render = |p| {
            session.animator.manual = p;
            let poses = session.step(&cast, 0.);
            session.render(&cast, &poses)
        };
        for yaw in [-1., -0.5, 0., 0.5, 1.] {
            let mut p = DEFAULT;
            p[HEAD_YAW] = yaw;
            let rest = render(p);
            for ear in [EAR_L, EAR_R] {
                let mut moved = p;
                moved[ear] = -1.;
                let frame = render(moved);
                let start = if ear == EAR_L { 0 } else { 192 };
                let changed = rest
                    .chunks_exact(384)
                    .zip(frame.chunks_exact(384))
                    .take(100)
                    .any(|(a, b)| a[start..start + 192] != b[start..start + 192]);
                assert!(changed, "{id} yaw={yaw} ear={ear}");
                assert!(rest[384 * 115..] == frame[384 * 115..]);
            }
            p[BLINK] = 1.;
            let blink = render(p);
            assert!(rest[384 * 120..384 * 160] != blink[384 * 120..384 * 160]);
            p[MOUTH_OPEN] = 0.8;
            assert!(blink[384 * 165..384 * 210] != render(p)[384 * 165..384 * 210]);
        }
    }
}

#[test]
fn keyed_motion_with_reused_layers_matches_fresh_scalar_pixels() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe");
    let cast = [load(&dir).unwrap()];
    let mut s = Session::new(&cast[0]);
    s.animator.mode = Mode::Manual;
    s.animator.auto_blink = false;
    s.animator.breath = false;
    s.animator.sway = false;
    s.settings.width = 324;
    s.settings.height = 432;
    // Hold the body while the head turns, then return to earlier angles.
    // Scrolling to the feet needs texture rows that the portrait skipped.
    for (i, (preset, head, body)) in [
        (ViewPreset::Portrait, 0.5, 0.3),
        (ViewPreset::Portrait, -0.2, 0.3),
        (ViewPreset::Full, -0.6, 0.3),
        (ViewPreset::Face, 0.9, -0.3),
        (ViewPreset::Portrait, 0.4, 1.),
        (ViewPreset::Full, 0.4, -0.3),
    ]
    .into_iter()
    .enumerate()
    {
        s.settings.view.preset = Some(preset);
        s.settings.threads = 1 + i % 3;
        let mut p = DEFAULT;
        p[HEAD_YAW] = head;
        p[BODY_YAW] = body;
        p[BODY_ROLL] = 0.2;
        for (id, value) in [
            (HEAD_ROLL, 0.),
            (MOUTH_OPEN, 0.8),
            (BROW_RAISE_L, 0.7),
            (BLINK, 0.6),
            (MOUTH_OPEN, 0.),
            (GAZE_X, -0.5),
        ] {
            p[id] = value;
            s.animator.manual = p;
            let poses = s.step(&cast, 0.);
            let mut reference = s.settings;
            reference.simd = false;
            reference.cull = false;
            reference.threads = 1;
            let expected = raster::render_animated(&cast[0], &p, &poses, &s.visible, reference);
            assert!(
                s.render(&cast, &poses) == expected,
                "{preset:?} {head} {body} {id}={value}"
            );
        }
    }
}
