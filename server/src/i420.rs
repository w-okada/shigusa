pub fn convert(rgba: &[u32], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0; w * h * 3 / 2];
    convert_into(rgba, w, h, &mut out);
    out
}

pub(crate) fn convert_into(rgba: &[u32], w: usize, h: usize, out: &mut [u8]) {
    assert!(w.is_multiple_of(2) && h.is_multiple_of(2) && w * h == rgba.len());
    let (y, chroma) = out.split_at_mut(w * h);
    let (u, v) = chroma.split_at_mut(w * h / 4);
    for row in (0..h).step_by(2) {
        for col in (0..w).step_by(2) {
            let i = row * w + col;
            let (mut rs, mut gs, mut bs) = (0, 0, 0);
            for k in [i, i + 1, i + w, i + w + 1] {
                let [r, g, b, _] = rgba[k].to_le_bytes().map(i32::from);
                y[k] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
                rs += r;
                gs += g;
                bs += b;
            }
            let j = row / 2 * (w / 2) + col / 2;
            u[j] = (((-38 * rs - 74 * gs + 112 * bs + 512) >> 10) + 128) as u8;
            v[j] = (((112 * rs - 94 * gs - 18 * bs + 512) >> 10) + 128) as u8;
        }
    }
}

#[test]
fn colors() {
    for (rgb, expected) in [
        (0xffffff, [235, 128, 128]),
        (0, [16, 128, 128]),
        (255, [82, 90, 240]),
        (0xff0000, [41, 240, 110]),
    ] {
        let data = convert(&[rgb; 4], 2, 2);
        for (a, b) in [data[0], data[4], data[5]].into_iter().zip(expected) {
            assert!(a.abs_diff(b) <= 1)
        }
    }
}
