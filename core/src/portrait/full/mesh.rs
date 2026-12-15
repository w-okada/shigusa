use super::P;
pub type Panel = Vec<Vec<(P, P)>>;
// Paired scan lines in the two original paintings. The columns follow the
// silhouettes, sleeve edges, placket, pleats and wrists through the turn.
fn rows(data: &str) -> Panel {
    data.lines()
        .filter(|s| !s.trim().is_empty() && !s.starts_with('#'))
        .map(|line| {
            let (a, b) = line.split_once('|').unwrap();
            let points = |s: &str| {
                let mut n = s.split_whitespace().map(|s| s.parse::<f32>().unwrap());
                let y = n.next().unwrap();
                n.map(|x| P(x, y)).collect::<Vec<_>>()
            };
            let a = points(a);
            let b = points(b);
            assert_eq!(a.len(), b.len(), "{line}");
            a.into_iter().zip(b).collect()
        })
        .collect()
}
pub fn panels() -> [Panel; 3] {
    let mut body = rows(include_str!("body.txt"));
    for line in &mut body {
        assert_eq!(line.len(), 9);
        line.insert(0, (P(270., line[0].0.1), P(180., line[0].1.1)));
        line.push((P(1260., line[0].0.1), P(765., line[0].1.1)));
    }
    let legs = rows(include_str!("legs.txt"));
    let leg = |side: usize| {
        let mut panel = Vec::new();
        for line in &legs {
            let i = side * 3;
            let (left, outer, inner, right) = (line[i], line[i + 1], line[i + 2], line[i + 3]);
            let at = |t| (outer.0.lerp(inner.0, t), outer.1.lerp(inner.1, t));
            let mut row = vec![left, outer, at(0.25), at(0.5), at(0.75), inner, right];
            for (a, b) in &mut row {
                let t = super::ease((a.1 - 2040.) / 310.);
                b.1 += if side == 0 { 36. * t } else { -13. * t };
            }
            panel.push(row);
        }
        let shoe = if side == 0 {
            include_str!("near.txt")
        } else {
            include_str!("far.txt")
        };
        let mut shoe = rows(shoe);
        // Bind the strap to the same transverse edge in both textures. The
        // near buckle moves inward and the far buckle rotates out of view.
        let (front, right) = if side == 0 {
            (
                [2486., 2487., 2465., 2456., 2462., 2480., 2486.],
                [1559., 1559., 1572., 1576., 1553., 1559., 1559.],
            )
        } else {
            (
                [2486., 2476., 2462., 2456., 2469., 2487., 2486.],
                [1510., 1510., 1528., 1536., 1520., 1510., 1510.],
            )
        };
        for (j, line) in shoe.iter_mut().enumerate() {
            let weight = if j <= 3 {
                j as f32 / 3.
            } else {
                ((7. - j as f32) / 4.).max(0.)
            };
            for (i, (a, b)) in line.iter_mut().enumerate() {
                a.1 += weight * (front[i] - 2486.);
                b.1 += weight * (right[i] - right[0]);
            }
        }
        panel.extend(shoe);
        assert!(panel.iter().all(|r| r.len() == 7));
        panel
    };
    let (near, far) = (leg(0), leg(1));
    // Identical vertices at both seams, even when one knee is lifted.
    for line in &mut body {
        for index in [7, 4] {
            let (a, b) = line[index];
            let (c, d) = line[index + 1];
            line.insert(index + 1, (a.lerp(c, 0.5), b.lerp(d, 0.5)));
        }
    }
    body.push(near[0].iter().chain(&far[0][1..]).copied().collect());
    [body, near, far]
}

// Both turned drawings have the same framing and opposite depth order.
// Reflect control points only. Each angle samples its own painting.
pub fn left_panels() -> [Panel; 3] {
    let mut result = panels();
    for panel in &mut result {
        for line in panel {
            line.reverse();
            for (a, b) in line {
                a.0 = 1530. - a.0;
                b.0 = 941. - b.0;
            }
        }
    }
    result
}
