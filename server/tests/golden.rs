mod common;
use shigusa::{animator::Mode, avatar::*, params::*, raster::*, server::Session};
use std::path::Path;
#[test]
fn snapshots() {
    let (a, dir) = common::fixture();
    std::fs::remove_dir_all(dir).unwrap();
    let mut cases = vec![("front", DEFAULT, true)];
    for (name, i, v) in [
        ("left", 0, -1.),
        ("right", 0, 1.),
        ("up", 1, 1.),
        ("down", 1, -1.),
        ("roll", 2, 1.),
        ("open", 13, 1.),
    ] {
        let mut p = DEFAULT;
        p[i] = v;
        cases.push((name, p, true));
        // Preserve both pre-45° snapshots from 694a7d0.
        if i == HEAD_YAW {
            cases.push((
                if v < 0. {
                    "classic_left"
                } else {
                    "classic_right"
                },
                p,
                false,
            ));
        }
    }
    let mut p = DEFAULT;
    p[5] = 0.;
    p[6] = 0.;
    cases.push(("closed", p, true));
    let mut p = DEFAULT;
    p[EYE_OPEN_L] = 0.2;
    p[EYE_OPEN_R] = 0.2;
    p[MOUTH_OPEN] = 0.08;
    cases.push(("half", p, true));
    for (name, values) in EXPRESSIONS {
        let mut p = DEFAULT;
        for (i, v) in FACE.into_iter().zip(values) {
            p[i] = v
        }
        cases.push((name, p, true))
    }
    let mut session = Session::new(&a);
    session.settings = Settings {
        width: 432,
        height: 576,
        view: View::for_avatar(&a),
        ..Settings::default()
    };
    let cast = [a];
    session.animator.mode = Mode::Manual;
    session.animator.auto_blink = false;
    session.animator.breath = false;
    session.animator.sway = false;
    for (name, p, painted) in cases {
        let path = Path::new("tests/golden").join(format!("{name}.png"));
        session.animator.manual = p;
        // The fixture has no side artwork. Exercise the wide mesh independently
        // of the session capability check, keeping both sets of reference pixels.
        let poses = if painted {
            shigusa::deform::deform(&cast[0], &session.animator.step(0.))
        } else {
            session.step(&cast, 0.)
        };
        let pixels = session.render(&cast, &poses);
        if std::env::var_os("UPDATE_SHIGUSA_GOLDEN").is_some() {
            save(&path, 432, 576, &pixels).unwrap()
        }
        let mut decoder = png::Decoder::new(std::fs::File::open(path).unwrap())
            .read_info()
            .unwrap();
        let mut buf = vec![0; decoder.output_buffer_size()];
        let info = decoder.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (432, 576));
        assert!(
            buf.into_iter()
                .eq(pixels.into_iter().flat_map(u32::to_le_bytes)),
            "{name} changed"
        );
    }
}
