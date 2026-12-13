//! AVF1 binary frames. Keep the raw I420 layout stable for video consumers.
use crate::i420;
use serde::{Deserialize, Serialize};
use turbojpeg::{Compressor, Image, PixelFormat, Subsamp};

pub const DEFAULT_QUALITY: u8 = 85;
const HEADER: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Format {
    I420 = 0,
    // 1 was used for compressed I420 and must not be reused.
    Jpeg = 2,
}

pub struct Encoder {
    jpeg: Compressor,
}

impl Encoder {
    pub fn new() -> turbojpeg::Result<Self> {
        let mut jpeg = Compressor::new()?;
        jpeg.set_subsamp(Subsamp::Sub2x2)?;
        Ok(Self { jpeg })
    }

    pub fn encode(
        &mut self,
        rgba: &[u32],
        width: usize,
        height: usize,
        format: Format,
        quality: u8,
    ) -> turbojpeg::Result<Vec<u8>> {
        let mut packet = match format {
            Format::I420 => {
                let mut packet = vec![0; HEADER + width * height * 3 / 2];
                i420::convert_into(rgba, width, height, &mut packet[HEADER..]);
                packet
            }
            Format::Jpeg => {
                self.jpeg.set_quality(quality.into())?;
                // Raster pixels are packed as 0xAABBGGRR.
                let image = Image {
                    pixels: bytemuck::cast_slice(rgba),
                    width,
                    height,
                    pitch: width * 4,
                    format: if cfg!(target_endian = "little") {
                        PixelFormat::RGBA
                    } else {
                        PixelFormat::ABGR
                    },
                };
                let data = self.jpeg.compress_to_owned(image)?;
                let mut packet = Vec::with_capacity(HEADER + data.len());
                packet.resize(HEADER, 0);
                packet.extend_from_slice(&data);
                packet
            }
        };
        let size = (packet.len() - HEADER) as u32;
        packet[..4].copy_from_slice(b"AVF1");
        packet[4] = format as u8;
        packet[8..10].copy_from_slice(&(width as u16).to_le_bytes());
        packet[10..12].copy_from_slice(&(height as u16).to_le_bytes());
        packet[12..16].copy_from_slice(&size.to_le_bytes());
        Ok(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_formats_and_quality() {
        let mut encoder = Encoder::new().unwrap();
        for (w, h) in [(64, 64), (500, 332)] {
            let pixels = (0..w * h)
                .map(|i| {
                    if i < w * h / 2 {
                        0xff0000ff
                    } else {
                        0xffff0000
                    }
                })
                .collect::<Vec<_>>();
            let mut first = None;
            for (format, quality) in [(Format::Jpeg, 85), (Format::I420, 85), (Format::Jpeg, 30)] {
                let frame = encoder.encode(&pixels, w, h, format, quality).unwrap();
                assert_eq!(&frame[..4], b"AVF1");
                assert_eq!(&frame[5..8], &[0; 3]);
                assert_eq!(&frame[8..10], &(w as u16).to_le_bytes());
                assert_eq!(&frame[10..12], &(h as u16).to_le_bytes());
                let data = &frame[16..];
                assert_eq!(&frame[12..16], &(data.len() as u32).to_le_bytes());
                if format == Format::I420 {
                    assert_eq!(frame[4], 0);
                    assert_eq!(data, i420::convert(&pixels, w, h));
                } else {
                    assert_eq!(frame[4], 2);
                    let image = turbojpeg::decompress(data, PixelFormat::RGB).unwrap();
                    assert_eq!((image.width, image.height), (w, h));
                    assert!(image.pixels[0] > 230 && image.pixels[2] < 20);
                    assert!(*image.pixels.last().unwrap() > 230);
                    if let Some(prev) = &first {
                        assert_ne!(prev, &frame);
                    } else {
                        first = Some(frame);
                    }
                }
            }
        }
    }
}
