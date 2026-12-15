use super::*;
// Anchors in the projected canvas (centre, painted width). The intervals
// include the changing visible width of the far eye between the key views.
struct Features {
    eyes: [[f32; 2]; 2],
    // Outward distance from each eye centre to the hair at y=320, 340, 358.
    temple_room: [[f32; 3]; 2],
    mouth: [f32; 2],
}
impl Features {
    fn at(deg: f32) -> Self {
        let t = (deg + 45.) / 11.25;
        let j = (t as usize).min(7);
        let track = |xs: [f32; 9]| mix(xs[j], xs[j + 1], t - j as f32);
        Self {
            eyes: [
                [
                    track([646., 658., 670., 684., 698., 721., 744., 769., 793.]),
                    track([42., 50., 59., 67., 74., 73., 71., 69., 67.]),
                ],
                [
                    track([747., 768., 789., 809., 830., 850., 869., 885., 895.]),
                    track([65., 68., 70., 72., 74., 67., 58., 47., 39.]),
                ],
            ],
            temple_room: [
                [
                    track([22., 25., 26., 25., 21., 21., 20., 24., 25.]),
                    track([20., 27., 32., 36., 38., 45., 46., 47., 46.]),
                    track([17., 24., 27., 38., 44., 54., 55., 58., 62.]),
                ],
                [
                    track([34., 32., 30., 31., 26., 21., 16., 17., 17.]),
                    track([49., 50., 49., 39., 35., 29., 20., 17., 16.]),
                    track([62., 62., 60., 54., 45., 35., 22., 16., 14.]),
                ],
            ],
            mouth: [
                track([691., 709., 727., 746., 765., 789., 812., 833., 852.]),
                track([56., 61., 65., 69., 72., 69., 65., 60., 55.]),
            ],
        }
    }
}

impl Portrait {
    pub(super) fn animate(
        &self,
        head: f32,
        params: &Params,
        view: View,
        out: &mut [u8],
    ) -> Option<(usize, Image)> {
        let f = Features::at(head);
        let blink = params[BLINK] as f32;
        let mouth = params[MOUTH_OPEN] as f32;
        let wide = params[MOUTH_WIDE] as f32;
        let smile = params[MOUTH_SMILE] as f32;
        let gaze = P(params[GAZE_X] as f32, params[GAZE_Y] as f32);
        if blink == 0. && params[EYE_OPEN_L..=MOUTH_SMILE] == DEFAULT[EYE_OPEN_L..=MOUTH_SMILE] {
            return None;
        }

        let View {
            origin,
            scale,
            w,
            h,
            ..
        } = view;
        let first = (((275. - origin.1) * scale) as usize).min(h);
        let end = (((494. - origin.1) * scale).ceil() as usize).min(h);
        let original = Image {
            w,
            h: end - first,
            data: out[first * w * 4..end * w * 4].to_vec(),
        };
        let source = |x, y| {
            original.get(P(
                (x - origin.0) * scale - 0.5,
                (y - origin.1) * scale - first as f32 - 0.5,
            ))
        };
        let mut paint = |center: f32,
                         radius: f32,
                         y0: f32,
                         y1: f32,
                         draw: &dyn Fn(f32, f32, [f32; 4]) -> [f32; 4]| {
            let x0 = ((center - radius - origin.0) * scale) as usize;
            let x1 = (((center + radius - origin.0) * scale).ceil() as usize).min(w);
            for row in ((y0 - origin.1) * scale) as usize
                ..(((y1 - origin.1) * scale).ceil() as usize).min(h)
            {
                let y = origin.1 + (row as f32 + 0.5) / scale;
                for col in x0..x1 {
                    let offset = (row * w + col) * 4;
                    let dst = &mut out[offset..offset + 4];
                    let x = origin.0 + (col as f32 + 0.5) / scale;
                    let rgb = draw(x, y, std::array::from_fn(|k| dst[k] as f32));
                    for i in 0..3 {
                        dst[i] = rgb[i].round() as u8;
                    }
                }
            }
        };
        let blend = |a: [f32; 4], b: [f32; 4], t| std::array::from_fn(|k| mix(a[k], b[k], t));
        let over =
            |a: [f32; 4], p: [f32; 4]| std::array::from_fn(|k| a[k] * (1. - p[3] / 255.) + p[k]);
        for (side, [cx, width]) in f.eyes.into_iter().enumerate() {
            let close =
                1. - (1. - blink) * params[EYE_OPEN_L + side] as f32 * (1. - smile.max(0.) * 0.12);
            let lid = &self.lids[side];
            let far = (1. - width / 74.).max(0.);
            let base = if side == 0 { 1. } else { -1. };
            let [top, middle, bottom] = f.temple_room[side];
            // The brows are painted into the same texture as the bangs.
            // Restrict their movement to the warm brow and skin tones.
            let raise = params[BROW_RAISE_L + side] as f32;
            let tilt = params[BROW_TILT_L + side] as f32;
            if raise != 0. || tilt != 0. {
                let cy = 306. + (head / 45.).max(0.) * 9.;
                paint(cx, width * 0.62, cy - 21., cy + 14., &|x, y, rest| {
                    let u = base * (x - cx) / width;
                    let dy = raise * 6. + tilt * u * 10.;
                    let moved = source(x, y + dy);
                    let warm = |c: [f32; 4]| ease((c[0] - c[2] - 8.) / 17.);
                    let amount = ease((0.61 - u.abs()) / 0.15)
                        * ease((top + u * width) / 6.)
                        * ease((y - cy + 21.) / 6.)
                        * ease((cy + 14. - y) / 5.);
                    blend(rest, moved, amount * warm(rest) * warm(moved))
                });
            }
            if close == 0. && gaze.0 == 0. && gaze.1 == 0. {
                continue;
            }
            let room = |y: f32| {
                if y < 340. {
                    mix(top, middle, ((y - 320.) / 20.).max(0.))
                } else {
                    mix(middle, bottom, ((y - 340.) / 18.).min(1.))
                }
            };
            // Keep the inner corner in place and shorten only the part of
            // the lash that would otherwise touch the hair at the far temple.
            let inset = (0.46 * width + 3. - room(355.)).max(0.) / width;
            let tint = source(cx + base * width * 0.30, 374.);
            // The screen-left eye also has a separate diagonal lock above it.
            let tip_y = mix(319.5, 327.5, head / 45.);
            paint(cx, width * 0.69, 319., 378., &|x, y, rest| {
                let u = 2. * (x - cx) / width;
                let d = (u * u * 0.65 + ((y - 346.) / 26.).powi(2)).sqrt();
                // Hair is baked into the portrait. Exclude it at both the
                // destination and the source of the moving eyelid.
                let visible = |row: f32| {
                    let inside = ease((room(row) + base * (x - cx)) / 1.4);
                    if side == 0 {
                        let edge = tip_y + 0.37 * (cx - x).max(0.);
                        inside * ease((row - edge) / 2.)
                    } else {
                        inside
                    }
                };
                let mask = (1. - ease((d - 0.80) / 0.36)) * visible(y);
                if mask == 0. {
                    return rest;
                }
                let seam = 357. + 2.5 * far - 3. * u * u;
                let skin = blend([255., 233., 217., 255.], tint, 0.25);
                let open = (1. - close * close).max(0.05);
                let yy = seam + (y - seam) / open;
                let weight = ease((yy - 321.) / 7.) * ease((370. - yy) / 6.) * visible(yy);
                // Keep both corners fixed while shifting the visible iris.
                let iris = |row: f32| {
                    let amount = ease((0.83 - u.abs()) / 0.40)
                        * ease((row - 336.) / 9.)
                        * ease((364. - row) / 7.);
                    source(
                        x - gaze.0 * width * 0.067 * amount,
                        row + gaze.1 * 3. * amount,
                    )
                };
                let moving = blend(skin, iris(yy.clamp(320., 371.)), weight);
                let lid_u = (u - base * inset) / (1. - inset);
                let eyelash = lid.get(P(
                    (0.5 + 0.445 * lid_u) * lid.w as f32,
                    0.5 * lid.h as f32 + (y - 355.) * 1.1,
                ));
                let shut = over(skin, eyelash);
                let painted = blend(moving, shut, ease((close - 0.64) / 0.20));
                let open_eye = if gaze.0 == 0. && gaze.1 == 0. {
                    rest
                } else {
                    iris(y)
                };
                blend(rest, blend(open_eye, painted, ease(close / 0.12)), mask)
            });
        }
        if mouth == 0. && smile == 0. && wide == 0. {
            return Some((first * w * 4, original));
        }
        let [cx, width] = f.mouth;
        let size = width * (1. + 0.075 * smile + 0.13 * wide);
        let lip_y = 445.;
        paint(cx, width.max(size) * 0.78, 426., 490., &|x, y, rest| {
            let u = 2. * (x - cx) / size;
            let mask = (1. - ease((u.abs() - 1.16) / 0.26))
                * ease((y - 426.) / 11.)
                * ease((488. - y) / 12.);
            if mask == 0. {
                return rest;
            }
            let v = y + smile * (7. * u * u - 1.5);
            let neutral = source(cx + u * width * 0.5, v.clamp(421., 486.));
            let curve = lip_y - 3.5 * u * u;
            let oy = 17. + (v - curve) / (0.32 + 0.55 * mouth);
            let lip = self.lips.get(P((0.5 + u * 0.404) * self.lips.w as f32, oy));
            let skin = blend([255., 232., 213., 255.], source(cx, 473.), 0.2);
            let base = blend(neutral, skin, ease((v - 431.) / 8.) * ease((470. - v) / 8.));
            let talking = over(base, lip);
            blend(rest, blend(neutral, talking, ease(mouth / 0.30)), mask)
        });
        Some((first * w * 4, original))
    }
}
