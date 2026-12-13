pub fn convert(rgba: &[u32], w: usize, h: usize) -> Vec<u8> {
    assert!(w.is_multiple_of(2) && h.is_multiple_of(2) && w * h == rgba.len());
    let mut out = vec![0; w * h * 3 / 2];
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
    out
}
pub fn pack(data: &[u8], width: usize, height: usize, lz4: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(16 + data.len());
    bytes.extend(b"AVF1");
    bytes.extend([lz4 as u8, 0, 0, 0]);
    bytes.extend((width as u16).to_le_bytes());
    bytes.extend((height as u16).to_le_bytes());
    bytes.extend((data.len() as u32).to_le_bytes());
    if lz4 {
        bytes.extend(lz4_flex::block::compress(data))
    } else {
        bytes.extend(data)
    }
    bytes
}
#[test]
fn colors_sizes_roundtrip() {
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
    for (w, h) in [(64, 64), (500, 300)] {
        let data = convert(&(0..(w * h) as u32).collect::<Vec<_>>(), w, h);
        assert_eq!(data.len(), w * h * 3 / 2);
        for compressed in [false, true] {
            let bytes = pack(&data, w, h, compressed);
            assert_eq!(&bytes[..4], b"AVF1");
            assert_eq!(bytes[4], compressed as u8);
            assert_eq!(
                u16::from_le_bytes(bytes[8..10].try_into().unwrap()) as usize,
                w
            );
            assert_eq!(
                u16::from_le_bytes(bytes[10..12].try_into().unwrap()) as usize,
                h
            );
            let size = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            assert_eq!(size, data.len());
            if compressed {
                assert_eq!(
                    lz4_flex::block::decompress(&bytes[16..], size).unwrap(),
                    data
                )
            } else {
                assert_eq!(&bytes[16..], &data)
            }
        }
    }
}
