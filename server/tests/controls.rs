mod common;
use shigusa::{animator::Mode, frame::Format, params::DEFAULT, server::Session};
#[test]
fn protocol() {
    let (mut a, path) = common::fixture();
    let mut b = shigusa::avatar::load(&path).unwrap();
    std::fs::remove_dir_all(path).unwrap();
    a.id = "first".into();
    b.id = "second".into();
    let cast = [a, b];
    let mut s = Session::new(&cast[0]);
    assert_eq!((s.format, s.jpeg_quality), (Format::Jpeg, 85));
    for t in [
        r#"{"type":"config","fps":5,"format":"bad"}"#,
        r#"{"type":"config","format":"i420","jpegQuality":false}"#,
        r#"{"type":"config","jpegQuality":0.5}"#,
        r#"{"type":"config","compression":"unknown"}"#,
        r#"{"type":"config","compression":"none","format":"jpeg"}"#,
        "{",
        "null",
        r#"{"type":"bad"}"#,
        r#"{"type":"param","id":"blink","value":1}"#,
        r#"{"type":"config","fps":null}"#,
        r#"{"type":"pointer","y":3}"#,
        r#"{"type":"mode","value":"unknown"}"#,
    ] {
        assert!(s.apply(t, &cast).is_none())
    }
    assert_eq!((s.format, s.jpeg_quality, s.fps), (Format::Jpeg, 85, 30));
    s.apply(r#"{"type":"config","compression":"none"}"#, &cast)
        .unwrap();
    assert_eq!(s.format, Format::I420);
    s.apply(
        r#"{"type":"config","format":"jpeg","jpegQuality":0}"#,
        &cast,
    )
    .unwrap();
    assert_eq!((s.format, s.jpeg_quality), (Format::Jpeg, 1));
    for t in [
        r#"{"type":"config","width":501,"height":333,"fps":1000,"threads":0,"maxError":-5,"simd":false,"format":"i420","jpegQuality":150}"#,
        r#"{"type":"mode","value":"manual"}"#,
        r#"{"type":"pointer","x":-4,"y":77}"#,
        r#"{"type":"expression","id":"wink"}"#,
        r#"{"type":"mouthShape","id":"i"}"#,
        r#"{"type":"param","id":"headYaw","value":5}"#,
        r#"{"type":"motion","autoBlink":false,"sway":false,"breath":false}"#,
        r#"{"type":"view","zoom":10,"panX":-3,"panY":4}"#,
        r#"{"type":"part","id":"hair_back","visible":false}"#,
    ] {
        assert_eq!(s.apply(t, &cast), Some(false))
    }
    assert_eq!(
        (
            s.settings.width,
            s.settings.height,
            s.fps,
            s.settings.threads,
            s.settings.error
        ),
        (500, 332, 120, 1, 0.)
    );
    assert!(!s.settings.simd && !s.visible[0]);
    assert_eq!((s.format, s.jpeg_quality), (Format::I420, 100));
    let v = s.settings.view;
    assert_eq!((v.zoom, v.pan_x, v.pan_y), (4., -2., 2.));
    assert_eq!(s.animator.pointer, [-1., 1.]);
    assert!(!s.animator.sway && !s.animator.breath && !s.animator.auto_blink);
    assert_eq!(
        s.apply(r#"{"type":"character","id":"second"}"#, &cast),
        Some(true)
    );
    assert_eq!(s.index, 1);
    assert_eq!(s.settings.view.pan_x, 0.);
    assert_eq!(s.settings.width, 500);
    assert!(s.animator.mode == Mode::Manual);
    assert_eq!(s.animator.manual[0], 1.);
    assert_eq!(s.apply(r#"{"type":"reset"}"#, &cast), Some(false));
    assert_eq!(s.animator.step(0.05), DEFAULT);
    s.apply(
        r#"{"type":"config","width":1,"height":9000,"threads":99}"#,
        &cast,
    )
    .unwrap();
    assert_eq!(
        (s.settings.width, s.settings.height, s.settings.threads),
        (64, 2048, 32)
    );
}
