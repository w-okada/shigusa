mod common;
use rand::{Rng, SeedableRng, rngs::StdRng};
use shigusa::{animator::*, avatar::*, deform::*, params::*};
fn manual() -> Animator {
    let mut a = Animator::default();
    a.mode = Mode::Manual;
    a.auto_blink = false;
    a
}
#[test]
fn transitions() {
    let mut a = manual();
    a.preset("smile", false).unwrap();
    let mut last = DEFAULT;
    for _ in 0..60 {
        let p = a.step(1. / 30.);
        for (i, v) in FACE.into_iter().zip(EXPRESSIONS[1].1) {
            assert!((v - p[i]).abs() <= (v - last[i]).abs());
        }
        last = p;
    }
    assert_eq!(FACE.map(|i| last[i]), EXPRESSIONS[1].1);
    let mut a = Animator::default();
    let mut count = 0;
    let mut prev = 0.;
    for _ in 0..7200 {
        let b = a.step(1. / 120.)[23];
        assert!((0. ..=1.).contains(&b));
        if b == 1. && prev < 1. {
            count += 1
        }
        prev = b;
    }
    assert!((9..=24).contains(&count));
}
#[test]
fn springs() {
    let mut a = manual();
    for n in 0..1000 {
        a.manual[0] = if n % 2 == 0 { 1. } else { -1. };
        assert!(a.step(0.05)[19..23].iter().all(|x| x.abs() <= 1.))
    }
    let mut a = manual();
    a.step(0.);
    a.manual[0] = 1.;
    for n in 0..150 {
        let p = a.step(1. / 30.);
        for &x in &p[19..23] {
            if n == 0 {
                assert!(x < 0.)
            }
            if n == 149 {
                assert!(x.abs() < 0.01)
            }
        }
    }
    let mut a = manual();
    let mut b = manual();
    for n in 0..=240 {
        b.manual[0] = (std::f64::consts::PI * n as f64 / 60.).sin();
        let p = b.step(1. / 60.);
        if n % 2 == 0 {
            a.manual[0] = b.manual[0];
            let q = a.step(1. / 30.);
            for i in 19..23 {
                assert!((p[i] - q[i]).abs() < 0.05)
            }
        }
    }
}
fn avatar() -> Avatar {
    let (a, path) = common::fixture();
    std::fs::remove_dir_all(path).unwrap();
    a
}
fn close(a: Point, b: Point, eps: f64) {
    assert!((a[0] - b[0]).hypot(a[1] - b[1]) < eps, "{a:?} {b:?}")
}
#[test]
fn symmetry_continuity() {
    let a = avatar();
    let mut rng = StdRng::seed_from_u64(42);
    for (p, part) in deform(&a, &DEFAULT).iter().zip(&a.parts) {
        if part.role != Role::MouthOpen {
            for (&q, &r) in p.vertices.iter().zip(&part.grid) {
                close(q, r, 1e-6)
            }
        }
    }
    for _ in 0..20 {
        let p: Params = std::array::from_fn(|i| rng.gen_range(min(i)..1.));
        let poses = deform(&a, &p);
        let mut mirror = p;
        for i in [0, 2, 3, 4, 7, 19, 20, 21, 22] {
            mirror[i] *= -1.
        }
        for i in [5, 9, 11, 16] {
            mirror.swap(i, i + 1)
        }
        let flipped = deform(&a, &mirror);
        for (part, pose) in a.parts.iter().zip(&poses) {
            let j = a
                .parts
                .iter()
                .position(|b| {
                    b.role == part.role && (part.side == Side::None || b.side != part.side)
                })
                .unwrap();
            let stride = part.mesh.cols + 1;
            for (i, &[x, y]) in pose.vertices.iter().enumerate() {
                close(
                    [960. - x, y],
                    flipped[j].vertices[(i / stride + 1) * stride - 1 - i % stride],
                    1e-4,
                );
            }
        }
        for i in 0..24 {
            let mut q = p;
            q[i] += 0.001;
            for (p, q) in poses.iter().zip(deform(&a, &q)) {
                for (&a, b) in p.vertices.iter().zip(q.vertices) {
                    close(a, b, 2.4)
                }
            }
        }
    }
}
#[test]
fn extrema() {
    // Exhaustive per part: discard axes that never enter its equations.
    use Role::*;
    let mut a = avatar();
    let grids: Vec<_> = a
        .parts
        .iter_mut()
        .map(|p| std::mem::take(&mut p.grid))
        .collect();
    for (idx, grid) in grids.into_iter().enumerate() {
        a.parts[idx].grid = grid;
        let part = &a.parts[idx];
        let mut inputs = vec![3, 4, 18];
        if !matches!(part.role, Arm | BodyExtra | Torso) {
            inputs.extend([0, 1, 2])
        }
        let s = (part.side == Side::Right) as usize;
        match part.role {
            Head => inputs.push(13),
            Arm => inputs.push(16 + s),
            Brow => inputs.extend([9 + s, 11 + s]),
            Iris | EyeWhite | EyeLine | EyeClosed => {
                inputs.extend([5 + s, 23]);
                if part.role == Iris {
                    inputs.extend([7, 8])
                }
            }
            MouthClosed | MouthOpen => inputs.extend([13, 14, 15]),
            _ => {}
        }
        if let Some(sw) = part.sway {
            inputs.push(19 + sw.channel as usize)
        }

        for mask in 0..1 << inputs.len() {
            let mut p = DEFAULT;
            for (j, &i) in inputs.iter().enumerate() {
                p[i] = if mask & (1 << j) == 0 { min(i) } else { 1. }
            }
            for pose in deform(&a, &p) {
                assert!((0. ..=1.).contains(&pose.opacity));
                for [x, y] in pose.vertices {
                    assert!((-480. ..1440.).contains(&x) && (-480. ..1760.).contains(&y))
                }
            }
        }
        a.parts[idx].grid.clear();
    }
}
#[test]
fn visibility_depth_neck() {
    use Role::*;
    let a = avatar();
    let id = |r| a.parts.iter().position(|x| x.role == r).unwrap();
    let mut p = DEFAULT;
    let mut prev = deform(&a, &p);
    for n in 0..=100 {
        p[13] = n as f64 / 100.;
        p[5] = 1. - p[13];
        let now = deform(&a, &p);
        for (r, s) in [
            (EyeWhite, EyeClosed),
            (EyeLine, EyeClosed),
            (Iris, EyeClosed),
            (MouthClosed, MouthOpen),
        ] {
            let (i, j) = (id(r), id(s));
            assert!(
                now[i].opacity <= prev[i].opacity
                    && now[j].opacity >= prev[j].opacity
                    && (now[i].opacity > 0.) != (now[j].opacity > 0.)
            );
        }
        prev = now;
    }
    p = DEFAULT;
    p[0] = 1.;
    let poses = deform(&a, &p);
    let shift = |r| {
        let i = id(r);
        let j = a.parts[i].grid.len() / 2;
        poses[i].vertices[j][0] - a.parts[i].grid[j][0]
    };
    assert!(shift(Nose) > shift(EyeWhite) && shift(EyeWhite) > shift(Head) && shift(Head) > 0.);
    assert!(poses[id(HairBack)].vertices[16][0] < a.parts[id(HairBack)].grid[16][0]);
    p = DEFAULT;
    p[2] = 1.;
    p[4] = -1.;
    let poses = deform(&a, &p);
    let body = |[x, y]: Point| {
        let (s, c) = (-4f64).to_radians().sin_cos();
        [
            480. + (x - 480.) * c - (y - 1076.) * s,
            1076. + (x - 480.) * s + (y - 1076.) * c,
        ]
    };
    let [hx, hy] = body([480., 430.]);
    let (s, c) = 5f64.to_radians().sin_cos();
    for (&q, &[x, y]) in poses[id(Neck)].vertices.iter().zip(&a.parts[id(Neck)].grid) {
        if y == 376. {
            close(
                q,
                [
                    hx + (x - 480.) * c - (y - 430.) * s,
                    hy + (x - 480.) * s + (y - 430.) * c,
                ],
                1e-6,
            )
        }
        if y == 526. {
            close(q, body([x, y]), 1e-6)
        }
    }
}

#[test]
fn sleeves_follow_torso_at_seam_and_swing_at_edge() {
    let mut a = avatar();
    for part in &mut a.parts {
        if part.role == Role::Arm {
            let r = part.rect;
            let seam = if part.side == Side::Left {
                r.x + r.w * 0.85
            } else {
                r.x + r.w * 0.15
            };
            part.seam_x = Some(seam);
            let outer = if part.side == Side::Left {
                r.x
            } else {
                r.x + r.w
            };
            part.grid = vec![[seam, r.y + r.h], [outer, r.y + r.h]];
        }
    }
    let points: Vec<_> = a
        .parts
        .iter()
        .filter(|p| p.role == Role::Arm)
        .map(|p| p.grid[0])
        .collect();
    let torso = a.parts.iter().position(|p| p.role == Role::Torso).unwrap();
    a.parts[torso].grid = points;
    for breath in [0., 0.5, 1.] {
        let mut p = DEFAULT;
        p[BREATH] = breath;
        for swing in [-1., 0., 1.] {
            p[ARM_L] = swing;
            p[ARM_R] = swing;
            let poses = deform(&a, &p);
            for (part, pose) in a.parts.iter().zip(&poses) {
                if part.role != Role::Arm {
                    continue;
                }
                let index = a.parts[torso]
                    .grid
                    .iter()
                    .position(|p| *p == part.grid[0])
                    .unwrap();
                close(pose.vertices[0], poses[torso].vertices[index], 1e-6);
                let base = 480. + (part.grid[1][0] - 480.) * (1. + 0.02 * (breath - 0.5));
                let direction = if part.side == Side::Left { -1. } else { 1. };
                let shift = (pose.vertices[1][0] - base) * direction;
                if swing == 0. {
                    assert!(shift.abs() < 1e-6)
                } else {
                    assert!(shift * swing > 10.)
                }
            }
        }
    }
}

#[test]
fn standing_avatar_keeps_feet_planted_and_shoulders_attached() {
    let a = common::full();
    let torso = a
        .parts
        .iter()
        .position(|part| part.role == Role::Torso)
        .unwrap();
    let fixed = a.tuning.fixed_from_y.unwrap();
    assert!(a.parts[torso].grid.last().unwrap()[1] > fixed);
    for dir in [-1., 1.] {
        let mut p = DEFAULT;
        p[BODY_ROLL] = dir;
        p[BODY_YAW] = dir;
        p[BREATH] = 0.5 + dir * 0.5;
        let still = deform(&a, &p);
        p[ARM_L] = dir;
        p[ARM_R] = -dir;
        let moved = deform(&a, &p);
        let body = &moved[torso].vertices;
        assert_ne!(body[0], a.parts[torso].grid[0]);
        for (&rest, &position) in a.parts[torso].grid.iter().zip(body) {
            if rest[1] >= fixed {
                close(rest, position, 1e-8);
            }
        }
        for side in [Side::Left, Side::Right] {
            let i = a
                .parts
                .iter()
                .position(|part| part.role == Role::Arm && part.side == side)
                .unwrap();
            let seam = a.parts[i].seam_y.unwrap();
            for (j, point) in a.parts[i].grid.iter().enumerate() {
                if point[1] <= seam {
                    close(still[i].vertices[j], moved[i].vertices[j], 1e-8);
                }
            }
            let hand = a.parts[i].grid.len() - 1;
            assert!((moved[i].vertices[hand][0] - still[i].vertices[hand][0]).abs() > 30.);
        }
    }
}

fn face_cases() -> [Avatar; 2] {
    let ito = load(std::path::Path::new(
        "assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5",
    ))
    .unwrap();
    [ito, common::full()]
}

#[test]
fn faces_turn_relative_to_the_outline() {
    for a in face_cases() {
        let name = &a.name;
        let head = a
            .parts
            .iter()
            .position(|part| part.role == Role::Head)
            .unwrap();
        let last = a.parts[head].mesh.cols;
        let row = (last + 1) * (a.parts[head].mesh.rows / 2);
        for yaw in [-1., 1.] {
            let mut p = DEFAULT;
            p[HEAD_YAW] = yaw;
            let poses = deform(&a, &p);
            let dx = |i: usize, j: usize| poses[i].vertices[j][0] - a.parts[i].grid[j][0];
            let outline = (dx(head, row) + dx(head, row + last)) / 2.;
            let eyes: Vec<_> = a
                .parts
                .iter()
                .enumerate()
                .filter(|(_, part)| part.role == Role::EyeWhite)
                .map(|(i, part)| dx(i, part.grid.len() / 2))
                .collect();
            assert_eq!(eyes.len(), 2);
            let relative = yaw * ((eyes[0] + eyes[1]) / 2. - outline) / a.landmarks.face_width;
            assert!(
                (0.10..0.25).contains(&relative),
                "{name} yaw={yaw} relative={relative}"
            );
        }
    }
}

#[test]
fn faces_show_one_variant_throughout_blinks_and_speech() {
    use Role::*;
    for a in face_cases() {
        let name = &a.name;
        for n in 0..=100 {
            let mut p = DEFAULT;
            p[MOUTH_OPEN] = n as f64 / 100.;
            p[HEAD_YAW] = 2. * p[MOUTH_OPEN] - 1.;
            p[BODY_YAW] = -p[HEAD_YAW];
            p[EYE_OPEN_L] = p[MOUTH_OPEN];
            p[BLINK] = 1. - p[MOUTH_OPEN];
            let poses = deform(&a, &p);
            let visible = |role, side| {
                let i = a
                    .parts
                    .iter()
                    .position(|part| part.role == role && part.side == side)
                    .unwrap();
                assert!(poses[i].opacity == 0. || poses[i].opacity == a.parts[i].opacity);
                poses[i].opacity > 0.
            };
            for side in [Side::Left, Side::Right] {
                let closed = visible(EyeClosed, side);
                for role in [EyeWhite, Iris, EyeLine] {
                    assert_ne!(visible(role, side), closed, "{name} {role:?} {side:?} {n}");
                }
                if n == 20 {
                    assert_eq!(closed, side == Side::Left);
                }
            }
            assert_ne!(
                visible(MouthClosed, Side::None),
                visible(MouthOpen, Side::None)
            );
            if n == 8 {
                assert!(visible(MouthOpen, Side::None));
            }
        }
    }
}

#[test]
fn exposed_cheeks_stay_next_to_the_near_ear() {
    let mut a = avatar();
    a.parts.retain(|p| p.role != Role::HairSide);
    let head = a.parts.iter().position(|p| p.role == Role::Head).unwrap();
    let mesh = a.parts[head].mesh;
    let row = (mesh.cols + 1) * (mesh.rows / 2);
    for (side, col, sign) in [(Side::Left, 0, 1.), (Side::Right, mesh.cols, -1.)] {
        let ear = a
            .parts
            .iter()
            .position(|p| p.role == Role::Ear && p.side == side)
            .unwrap();
        for yaw in [0.25, 0.5, 0.75, 1.] {
            let mut p = DEFAULT;
            p[HEAD_YAW] = yaw * sign;
            let poses = deform(&a, &p);
            let dx = |i: usize, j: usize| poses[i].vertices[j][0] - a.parts[i].grid[j][0];
            let edge = dx(head, row + col);
            let ear_shift = dx(ear, a.parts[ear].grid.len() / 2);
            assert!((edge - ear_shift).abs() < 0.04 * a.landmarks.face_width);
            assert!(sign * (dx(head, row + mesh.cols / 2) - edge) > 0.);
        }
    }
}

#[test]
fn high_collar_anchors_sides_but_leaves_room_for_the_jaw() {
    use serde_json::{Value, json};
    let (_, dir) = common::fixture();
    let file = dir.join("avatar.json");
    let mut data: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    for part in data["parts"].as_array_mut().unwrap() {
        if part["role"] == "neck" {
            part["rect"] = json!({"x":360,"y":360,"w":240,"h":160});
        }
        if part["role"] == "torso" {
            // The sides reach y=400, the opening at the center reaches y=480.
            part["rect"] = json!({"x":360,"y":400,"w":240,"h":240});
            let mut shirt = vec![0xffffffff; 240 * 240];
            for row in shirt.chunks_mut(240).take(80) {
                row[60..180].fill(0);
            }
            save(&dir.join("parts/torso.png"), 240, 240, &shirt).unwrap();
        }
    }
    std::fs::write(&file, data.to_string()).unwrap();
    let a = load(&dir).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    let neck = a.parts.iter().position(|p| p.role == Role::Neck).unwrap();
    let rest = deform(&a, &DEFAULT);
    for yaw in [-1., -0.5, 0.5, 1.] {
        let mut p = DEFAULT;
        p[HEAD_YAW] = yaw;
        let turned = deform(&a, &p);
        for (i, &[x, y]) in a.parts[neck].grid.iter().enumerate() {
            let q = turned[neck].vertices[i];
            if y >= 480. || (y >= 400. && (x - 480.).abs() > 60.) {
                close(q, rest[neck].vertices[i], 1e-8);
            }
            if x == 480. && y == 440. {
                assert!(q[1] < y - 5.);
            }
        }
    }
}

#[test]
fn painted_neck_stays_in_the_collar_while_the_head_turns() {
    let [a, _] = face_cases();
    let index = |role| a.parts.iter().position(|p| p.role == role).unwrap();
    let neck = index(Role::Neck);
    let collar = a.parts[index(Role::Torso)].rect.y;
    let mut p = DEFAULT;
    p[BREATH] = 1.;
    p[BODY_YAW] = 0.4;
    p[BODY_ROLL] = -0.2;
    let rest = deform(&a, &p);
    for yaw in [-1., -0.5, 0.5, 1.] {
        p[HEAD_YAW] = yaw;
        p[HEAD_ROLL] = yaw * 0.2;
        p[HEAD_PITCH] = 0.7;
        let turned = deform(&a, &p);
        assert_ne!(turned[neck].vertices[0], rest[neck].vertices[0]);
        for (i, q) in a.parts[neck].grid.iter().enumerate() {
            if q[1] >= collar {
                close(turned[neck].vertices[i], rest[neck].vertices[i], 1e-8);
            }
        }
    }
}

#[test]
fn painted_lips_keep_their_thickness_during_small_openings() {
    use shigusa::raster::{Settings, render};
    let [a, _] = face_cases();
    let lips: Vec<_> = a
        .parts
        .iter()
        .map(|p| matches!(p.role, Role::MouthClosed | Role::MouthOpen))
        .collect();
    let settings = Settings {
        width: a.canvas.width as usize,
        height: a.canvas.height as usize,
        bg: 0,
        ..Settings::default()
    };
    let thickness = |p: &Params| {
        let pixels = render(&a, &deform(&a, p), &lips, settings);
        let x = a.landmarks.mouth[0] as usize;
        pixels
            .chunks_exact(settings.width)
            .filter(|row| row[x] >> 24 >= 128)
            .count()
    };
    let rest = thickness(&DEFAULT);
    assert!(rest > 12);
    for open in [0.049, 0.051, 0.08, 0.1, 0.15] {
        let mut p = DEFAULT;
        p[MOUTH_OPEN] = open;
        let h = thickness(&p);
        assert!(
            (rest * 3 / 4..=rest * 3 / 2).contains(&h),
            "opening={open} height={h} rest={rest}"
        );
    }
}

#[test]
fn head_and_chest_turn_independently_at_the_limits() {
    use Role::*;
    let a = avatar();
    let index = |r, side| {
        a.parts
            .iter()
            .position(|p| p.role == r && p.side == side)
            .unwrap()
    };
    let torso = index(Torso, Side::None);
    let width = |p: &Pose, i: usize| p.vertices[a.parts[i].mesh.cols][0] - p.vertices[0][0];
    for sign in [-1., 1.] {
        let mut p = DEFAULT;
        p[BODY_YAW] = -sign;
        let chest = deform(&a, &p);
        assert!(width(&chest[torso], torso) < 0.9 * a.parts[torso].rect.w);
        p[HEAD_YAW] = sign;
        let both = deform(&a, &p);
        assert_eq!(both[torso].vertices, chest[torso].vertices);
        for side in [Side::Left, Side::Right] {
            let far = (side == Side::Right) == (sign > 0.);
            for role in [EyeWhite, EyeClosed, Iris, EyeLine, Brow] {
                let i = index(role, side);
                let ratio = width(&both[i], i) / width(&chest[i], i);
                let range = if far { 0.4..0.7 } else { 0.85..1. };
                assert!(range.contains(&ratio), "{role:?} {side:?} {ratio}");
            }
        }
        p[HEAD_YAW] *= 2.;
        p[BODY_YAW] *= 2.;
        for (pose, limited) in deform(&a, &p).iter().zip(&both) {
            assert_eq!(pose.vertices, limited.vertices);
        }
    }
}

#[test]
fn detached_shadow_does_not_pull_the_lower_lip_down() {
    let (_, dir) = common::fixture();
    let file = dir.join("avatar.json");
    let mut data: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let parts = data["parts"].as_array_mut().unwrap();
    let closed = parts
        .iter_mut()
        .find(|p| p["role"] == "mouth_closed")
        .unwrap();
    closed["rect"]["h"] = serde_json::json!(38);
    std::fs::write(&file, data.to_string()).unwrap();
    let open_vertices = |thickness: usize, shadow: bool| {
        let mut image = vec![0; 70 * 38];
        for y in 5..5 + thickness {
            image[y * 70 + 5..y * 70 + 65].fill(0xff375281);
        }
        if shadow {
            for y in 24..33 {
                image[y * 70 + 23..y * 70 + 47].fill(0xa0283851);
            }
        }
        save(&dir.join("parts/mouth_closed.png"), 70, 38, &image).unwrap();
        let a = load(&dir).unwrap();
        let open = a
            .parts
            .iter()
            .position(|part| part.role == Role::MouthOpen)
            .unwrap();
        let mut p = DEFAULT;
        p[MOUTH_OPEN] = 0.15;
        deform(&a, &p).swap_remove(open).vertices
    };
    // Thin ink line (Ten) and painted lip (Haru).
    for height in [3, 16] {
        assert!(open_vertices(height, true) == open_vertices(height, false));
    }
    std::fs::remove_dir_all(dir).unwrap();
}
