mod common;
use rand::{Rng, SeedableRng, rngs::StdRng};
use shigusa::{animator::*, avatar::*, deform::*, params::DEFAULT, raster::*};
fn fixture() -> Avatar {
    let (a, path) = common::fixture();
    std::fs::remove_dir_all(path).unwrap();
    a
}
fn single(a: &Avatar, p: &[Pose], ids: &[usize], w: usize, h: usize) -> Vec<u32> {
    let visible = (0..a.parts.len())
        .map(|i| ids.contains(&i))
        .collect::<Vec<_>>();
    render(
        a,
        p,
        &visible,
        Settings {
            bg: 0xff000000,
            width: w,
            height: h,
            error: 0.,
            ..Settings::default()
        },
    )
}
#[test]
fn coverage() {
    let mut a = fixture();
    let mut p = deform(&a, &DEFAULT);
    let id = a.parts.iter().position(|q| q.role == Role::Torso).unwrap();
    let color = a.parts[id].levels[0].pixels[0];
    let image = single(&a, &p, &[id], 960, 1280);
    for (i, &v) in image.iter().enumerate() {
        assert_eq!(
            v,
            if (312..648).contains(&(i % 960)) && (476..960).contains(&(i / 960)) {
                color
            } else {
                0xff000000
            }
        );
    }
    let image = single(&a, &p, &[id], 500, 500);
    let points: Vec<_> = image
        .iter()
        .enumerate()
        .filter(|(_, v)| **v == color)
        .map(|(i, _)| i)
        .collect();
    let left = points[0] % 500;
    let right = points.last().unwrap() % 500;
    assert_eq!(left + right, 499);
    assert!(
        ((right - left + 1) as f64 / 336. - (points.len() / (right - left + 1)) as f64 / 484.)
            .abs()
            < 0.004
    );
    for l in &mut a.parts[id].levels {
        l.pixels.fill(0x80808080)
    }
    let mut rng = StdRng::seed_from_u64(1);
    let stride = a.parts[id].mesh.cols + 1;
    let n = p[id].vertices.len();
    for (i, q) in p[id].vertices.iter_mut().enumerate() {
        if i >= stride && i < n - stride && i % stride != 0 && i % stride != stride - 1 {
            for v in q {
                *v += rng.gen_range(-6. ..6.)
            }
        }
    }
    let image = single(&a, &p, &[id], 960, 1280);
    for (i, &v) in image.iter().enumerate() {
        assert_eq!(
            v,
            if (312..648).contains(&(i % 960)) && (476..960).contains(&(i / 960)) {
                0xff808080
            } else {
                0xff000000
            }
        )
    }
    // Fully faded circular mask is still used for clipping.
    let mask = a
        .parts
        .iter()
        .position(|p| p.role == Role::BodyExtra)
        .unwrap();
    a.parts[id].clip = Some(mask);
    p[mask].opacity = 0.;
    let image = single(&a, &p, &[id, mask], 960, 1280);
    for (i, &v) in image.iter().enumerate() {
        let d = ((i % 960) as f64 + 0.5 - 480.).hypot((i / 960) as f64 + 0.5 - 515.);
        if d > 23. {
            assert_eq!(v, 0xff000000)
        }
        if d < 22. {
            assert_eq!(v, 0xff808080)
        }
    }
}
fn demo() -> Animator {
    let mut m = Animator::default();
    m.mode = Mode::Demo;
    m.auto_blink = false;
    m
}
#[test]
fn identical() {
    let a = fixture();
    let mut m = demo();
    for _ in 0..40 {
        let poses = deform(&a, &m.step(1. / 30.));
        let options = Settings {
            width: 500,
            height: 500,
            view: View::for_avatar(&a),
            ..Settings::default()
        };
        let expected = render(&a, &poses, &[], options);
        for (threads, simd, cull) in [
            (1, false, true),
            (1, true, false),
            (2, true, true),
            (3, true, true),
            (8, true, true),
        ] {
            let actual = render(
                &a,
                &poses,
                &[],
                Settings {
                    threads,
                    simd,
                    cull,
                    ..options
                },
            );
            assert!(actual == expected, "{threads} {simd} {cull}");
        }
    }
}
#[test]
fn reduction() {
    let a = fixture();
    for (width, height) in [(432, 576), (500, 500), (864, 1152)] {
        let mut m = demo();
        let mut max = [0f64; 2];
        for _ in 0..60 {
            let poses = deform(&a, &m.step(1. / 30.));
            let options = Settings {
                width,
                height,
                view: View::for_avatar(&a),
                ..Settings::default()
            };
            let expected = render(
                &a,
                &poses,
                &[],
                Settings {
                    error: 0.,
                    ..options
                },
            );
            let actual = render(&a, &poses, &[], options);
            let (mut count, mut sum) = (0, 0);
            for (p, q) in expected.iter().zip(actual) {
                let diff = p
                    .to_le_bytes()
                    .into_iter()
                    .zip(q.to_le_bytes())
                    .map(|(a, b)| a.abs_diff(b))
                    .max()
                    .unwrap();
                count += usize::from(diff > 48);
                sum += diff as usize;
            }
            max[0] = max[0].max(count as f64 / expected.len() as f64);
            max[1] = max[1].max(sum as f64 / expected.len() as f64);
        }
        println!("{width}: {max:?}");
        assert!(max[0] < 0.0005 && max[1] < 1.);
    }
}

#[test]
fn neck_stays_in_the_shirt_when_turning() {
    use shigusa::params::{HEAD_PITCH, HEAD_ROLL, HEAD_YAW};
    let mut a = fixture();
    let neck = a.parts.iter().position(|p| p.role == Role::Neck).unwrap();
    // Align the collar with the middle mesh row and isolate the neck so
    // neither the chin nor the hair can hide a protruding edge.
    let rect = a.parts[neck].rect;
    let seam = rect.y + rect.h / 2.;
    a.parts[neck].seam_y = Some(seam);
    let rest = single(&a, &deform(&a, &DEFAULT), &[neck], 960, 1280);
    for yaw in [-1., -0.8, 0.8, 1.] {
        for (pitch, roll) in [(0., 0.), (1., 1.), (-1., -1.), (1., -1.), (-1., 1.)] {
            let mut p = DEFAULT;
            p[HEAD_YAW] = yaw;
            p[HEAD_PITCH] = pitch;
            p[HEAD_ROLL] = roll;
            let turned = single(&a, &deform(&a, &p), &[neck], 960, 1280);
            let collar = seam as usize * 960..(rect.y + rect.h) as usize * 960;
            assert!(
                rest[collar.clone()] == turned[collar],
                "neck moved in collar: {yaw} {pitch} {roll}"
            );
        }
    }
}

#[test]
fn framing_presets_keep_the_face_in_view_at_different_aspect_ratios() {
    let a = common::full();
    let poses = deform(&a, &DEFAULT);
    let visible: Vec<_> = a.parts.iter().map(|p| p.role == Role::Head).collect();
    for (width, height) in [(324, 432), (300, 300), (432, 243), (243, 432)] {
        let mut previous = 0;
        for preset in [ViewPreset::Full, ViewPreset::Portrait, ViewPreset::Face] {
            let pixels = render(
                &a,
                &poses,
                &visible,
                Settings {
                    width,
                    height,
                    bg: 0,
                    view: View {
                        preset: Some(preset),
                        ..View::default()
                    },
                    ..Settings::default()
                },
            );
            let area = pixels.iter().filter(|&&v| v != 0).count();
            assert!(area > previous, "{preset:?} at {width}x{height}");
            assert!(
                pixels[..width]
                    .iter()
                    .chain(&pixels[pixels.len() - width..])
                    .all(|&v| v == 0)
            );
            assert!(
                pixels
                    .chunks_exact(width)
                    .all(|row| row[0] == 0 && row[width - 1] == 0)
            );
            previous = area;
        }
    }
}
