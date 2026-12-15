// The jaw slides over the neck. The front-facing and oblique paintings
// expose different amounts of skin below it. Match neck edges independently
// of the facial triangles, so a texel of skin never fades into hair.
use super::*;

struct Guide {
    // Rows of [height, left edge, right edge] in the source PNG.
    edges: &'static [[f32; 3]],
    // Source coordinates of the jaw, ordered from left to right.
    jaw: &'static [P],
    // Scale and offset of this image near the throat in calibrate.
    top: f32,
    scale: f32,
}

const FRONT: Guide = Guide {
    edges: &[
        [476., 709., 823.],
        [493., 710., 822.],
        [516., 711., 822.],
        [530., 710., 823.],
        [545., 706., 826.],
        [560., 696., 837.],
    ],
    jaw: &[
        P(663., 420.),
        P(684., 452.),
        P(708., 476.),
        P(724., 488.),
        P(740., 499.),
        P(754., 506.),
        P(765., 508.),
        P(776., 506.),
        P(788., 500.),
        P(804., 490.),
        P(820., 477.),
        P(844., 454.),
        P(868., 420.),
    ],
    top: 0.,
    scale: 1.,
};
const LEFT: Guide = Guide {
    edges: &[
        [260., 1433., 1513.],
        [280., 1434., 1512.],
        [302., 1435., 1513.],
        [318., 1437., 1516.],
        [330., 1438., 1519.],
        [345., 1439., 1503.],
        [365., 1439., 1480.],
    ],
    jaw: &[
        P(1392., 282.),
        P(1400., 293.),
        P(1408., 301.),
        P(1416., 305.),
        P(1424., 305.),
        P(1432., 303.),
        P(1440., 300.),
        P(1456., 293.),
        P(1472., 285.),
        P(1490., 273.),
        P(1512., 255.),
    ],
    top: 87.,
    scale: 1.365,
};
const RIGHT: Guide = Guide {
    edges: &[
        [380., 444., 571.],
        [410., 449., 571.],
        [436., 451., 570.],
        [450., 450., 567.],
        [467., 446., 564.],
        [479., 454., 562.],
        [491., 461., 561.],
        [504., 466., 560.],
        [520., 466., 560.],
        [545., 492., 566.],
    ],
    jaw: &[
        P(447., 372.),
        P(466., 391.),
        P(482., 408.),
        P(506., 424.),
        P(530., 435.),
        P(546., 442.),
        P(562., 447.),
        P(578., 451.),
        P(590., 453.),
        P(602., 451.),
        P(612., 442.),
    ],
    top: 98.,
    scale: 0.9,
};

pub(super) fn height(curve: &[P], x: f32) -> f32 {
    let i = curve[1..]
        .iter()
        .position(|p| p.0 >= x)
        .unwrap_or(curve.len() - 2)
        + 1;
    let (a, b) = (curve[i - 1], curve[i]);
    mix(a.1, b.1, ((x - a.0) / (b.0 - a.0)).clamp(0., 1.))
}
impl Guide {
    fn span(&self, y: f32) -> [f32; 2] {
        let i = self.edges[1..]
            .iter()
            .position(|p| p[0] >= y)
            .unwrap_or(self.edges.len() - 2)
            + 1;
        let (a, b) = (self.edges[i - 1], self.edges[i]);
        let t = ((y - a[0]) / (b[0] - a[0])).clamp(0., 1.);
        [mix(a[1], b[1], t), mix(a[2], b[2], t)]
    }
    // The jaw guide and the unwarped source span are shared by a whole
    // output row. Only the shadow depth varies with the column.
    fn sampler(&self, img: &Image, y: f32, [l, r]: [f32; 2]) -> impl Fn(f32, f32) -> [f32; 4] {
        let raw = (y - self.top) / self.scale;
        let blend = ease((y - 482.) / 78.);
        move |u, depth| {
            let chin = height(self.jaw, mix(l, r, u));
            let h = mix(chin + depth / self.scale, raw, blend).max(chin + 5. / self.scale);
            let [l, r] = self.span(h);
            img.get(P(mix(l, r, u), h))
        }
    }
}

// Locate the contour by the frontal coordinates in front-left.txt and
// points.txt. Reuse the face mesh's exact arc, including its near/far weights.
fn projected_jaw(segment: &Segment, angle: f32) -> Vec<P> {
    let anchors: &[(f32, f32)] = if segment.left {
        &[
            (663., 420.),
            (689., 457.),
            (730., 496.),
            (765., 509.),
            (796., 497.),
            (842., 461.),
            (868., 420.),
        ]
    } else {
        &[
            (666., 424.),
            (686., 456.),
            (708., 478.),
            (735., 496.),
            (765., 509.),
            (789., 500.),
            (822., 477.),
            (846., 456.),
            (865., 418.),
        ]
    };
    anchors
        .iter()
        .map(|&point| {
            let mark = segment
                .marks
                .iter()
                .find(|m| (m.a.0, m.a.1) == point)
                .expect("Ito jaw landmark");
            mark.pose(angle)
        })
        .collect()
}

fn guide(deg: f32) -> &'static Guide {
    if deg < 0. { &LEFT } else { &RIGHT }
}

pub(super) fn draw(rig: &Portrait, head: f32, body: f32, view: View, out: &mut [u8]) {
    let angle = head.abs() / 45.;
    // Keep the three original paintings untouched. Fade in only when the
    // render mixes views or joins a head and a torso in different poses.
    let strength = ease((angle.min(1. - angle) * 8.).max((head - body).abs() / 9.));
    if strength == 0. {
        return;
    }

    let View {
        w,
        h,
        scale,
        origin,
        ..
    } = view;
    let upper = &rig.turns[usize::from(head < 0.)];
    let lower = &rig.turns[usize::from(body < 0.)];
    let jaw = projected_jaw(upper, angle);
    let x0 = ((650. - origin.0) * scale) as usize;
    let x1 = (((880. - origin.0) * scale) as usize).min(w);
    let columns: Vec<_> = (x0..x1)
        .map(|col| {
            let x = origin.0 + (col as f32 + 0.5) / scale;
            // The two meshes have slightly different jaw vertices. Both
            // must converge to the same contour as the head crosses zero.
            (
                x,
                mix(height(FRONT.jaw, x), height(&jaw, x), ease(angle * 6.)),
            )
        })
        .collect();

    let turn = body.abs() / 45.;
    let relative = ease((head - body).abs() / 30.);
    let head_weight = ease(angle);
    let body_weight = ease(turn);
    let shoulder = guide(body);
    let cheek = guide(head);
    let start = ((435. - origin.1) * scale) as usize;
    let end = (((587. - origin.1) * scale) as usize).min(h);
    for row in start..end {
        let y = origin.1 + (row as f32 + 0.5) / scale;
        // Keep the neck inside the opening in the blouse even when the
        // head turns the other way. The edges are in the torso's frame.
        let a = FRONT.span(y);
        let b = shoulder.span((y - shoulder.top) / shoulder.scale);
        let c = cheek.span((y - cheek.top) / cheek.scale);
        let front_sample = FRONT.sampler(&upper.front, y, a);
        let cheek_sample = cheek.sampler(&upper.side, y, c);
        let shoulder_sample = shoulder.sampler(&lower.side, y, b);
        let [l, r] = [0, 1].map(|i| mix(a[i], calibrate(lower.left, P(b[i], 0.)).0, turn));
        for (j, &(x, chin)) in columns.iter().enumerate() {
            let depth = y - chin;
            let edge = (l - x).max(x - r);
            if depth <= 1.5 || edge >= 30. {
                continue;
            }
            // Follow the V of the collar. The shadow extends lower in the
            // centre than at the sides. Do not touch the painted jawline.
            let collar = mix(586., 565., ease((edge + 42.) / 48.));
            let opacity = strength
                * ease((depth - 1.5) / 4.)
                * ease((y - 435.) / 20.)
                * ease((collar - y) / 25.)
                * ease((30. - edge) / 19.);
            if opacity == 0. {
                continue;
            }
            let u = (x - l) / (r - l);
            let front = front_sample(u, depth);
            let turned = cheek_sample(u, depth);
            let transition = ease((y - 490.) / 42.) * ease((edge + 30.) / 23.);
            let base = if transition == 0. || head == body {
                turned
            } else {
                shoulder_sample(u, mix(depth, y - 500., relative))
            };
            let idx = (row * w + x0 + j) * 4;
            for k in 0..3 {
                let shadow = mix(front[k], turned[k], head_weight);
                let blouse = mix(front[k], base[k], body_weight);
                out[idx + k] = mix(
                    out[idx + k] as f32,
                    mix(shadow, blouse, transition),
                    opacity,
                )
                .round() as u8;
            }
        }
    }
}
