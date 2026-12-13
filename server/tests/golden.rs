mod common;
use shigusa::{avatar::*, deform::deform, params::*, raster::*};
use std::path::Path;
#[test]
fn snapshots() {
    let (a, dir) = common::fixture();
    std::fs::remove_dir_all(dir).unwrap();
    let mut cases = vec![("front", DEFAULT)];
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
        cases.push((name, p));
    }
    let mut p = DEFAULT;
    p[5] = 0.;
    p[6] = 0.;
    cases.push(("closed", p));
    let mut p = DEFAULT;
    p[EYE_OPEN_L] = 0.2;
    p[EYE_OPEN_R] = 0.2;
    p[MOUTH_OPEN] = 0.08;
    cases.push(("half", p));
    for (name, values) in EXPRESSIONS {
        let mut p = DEFAULT;
        for (i, v) in FACE.into_iter().zip(values) {
            p[i] = v
        }
        cases.push((name, p))
    }
    let settings = Settings {
        width: 432,
        height: 576,
        view: View::for_avatar(&a),
        ..Settings::default()
    };
    for (name, p) in cases {
        let path = Path::new("tests/golden").join(format!("{name}.png"));
        let pixels = render(&a, &deform(&a, &p), &[], settings);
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
