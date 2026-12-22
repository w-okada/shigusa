pub fn convert(rgba: &[u32], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0; w * h * 3 / 2];
    convert_into(rgba, w, h, &mut out);
    out
}

pub fn convert_into(rgba: &[u32], w: usize, h: usize, out: &mut [u8]) {
    assert!(w.is_multiple_of(2) && h.is_multiple_of(2) && w * h == rgba.len());
    assert!(w > 0 && out.len() >= w * h * 3 / 2);
    #[cfg(target_arch = "x86_64")]
    {
        // The same integer operations, vectorized by the compiler.
        #[target_feature(enable = "avx2")]
        fn wide(rgba: &[u32], w: usize, h: usize, out: &mut [u8]) {
            planes(rgba, w, h, out);
        }
        if is_x86_feature_detected!("avx2") {
            // SAFETY: checked AVX2 support above.
            return unsafe { wide(rgba, w, h, out) };
        }
    }
    planes(rgba, w, h, out);
}

// Independent passes over whole rows let the compiler use wide registers.
#[inline(always)]
fn planes(rgba: &[u32], w: usize, h: usize, out: &mut [u8]) {
    let (y, chroma) = out.split_at_mut(w * h);
    let (u, v) = chroma.split_at_mut(w * h / 4);
    for (y, p) in y.iter_mut().zip(rgba) {
        let [r, g, b] = [0, 8, 16].map(|shift| (p >> shift) & 255);
        *y = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
    }
    let chroma = u.chunks_exact_mut(w / 2).zip(v.chunks_exact_mut(w / 2));
    for (rows, (u, v)) in rgba.chunks_exact(2 * w).zip(chroma) {
        let (top, bottom) = rows.split_at(w);
        let blocks = top.chunks_exact(2).zip(bottom.chunks_exact(2));
        for ((a, b), (u, v)) in blocks.zip(u.iter_mut().zip(v)) {
            let sum = |shift: u32| {
                let get = |p: u32| (p >> shift) & 255;
                (get(a[0]) + get(a[1]) + get(b[0]) + get(b[1])) as i32
            };
            let (r, g, b) = (sum(0), sum(8), sum(16));
            *u = (((-38 * r - 74 * g + 112 * b + 512) >> 10) + 128) as u8;
            *v = (((112 * r - 94 * g - 18 * b + 512) >> 10) + 128) as u8;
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
