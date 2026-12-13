//! Shigusa AVF1 frames. Multibyte fields are little-endian.
use crate::i420;
use serde::{Deserialize, Serialize};
use turbojpeg::{Compressor, Image, PixelFormat, Subsamp};

pub const DEFAULT_QUALITY: u8 = 85;
pub const HEADER: usize = 32;

/// Sample at the start of rendering. Unix processes in the same clock domain
/// can compare this value directly with their own CLOCK_MONOTONIC readings.
#[cfg(unix)]
pub fn monotonic_us() -> std::io::Result<u64> {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: ts is a valid writable timespec.
    if unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1_000)
}

/// A shared process-relative origin for targets without POSIX clocks.
#[cfg(not(unix))]
pub fn monotonic_us() -> std::io::Result<u64> {
    use std::{sync::OnceLock, time::Instant};
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    Ok(ORIGIN.get_or_init(Instant::now).elapsed().as_micros() as u64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Format {
    I420 = 0,
    Jpeg = 1,
}

pub struct Encoder {
    jpeg: Compressor,
    frame_id: u64,
}

impl Encoder {
    pub fn new() -> turbojpeg::Result<Self> {
        let mut jpeg = Compressor::new()?;
        jpeg.set_subsamp(Subsamp::Sub2x2)?;
        Ok(Self { jpeg, frame_id: 0 })
    }

    pub fn encode(
        &mut self,
        rgba: &[u32],
        width: usize,
        height: usize,
        format: Format,
        quality: u8,
        timestamp_us: u64,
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
        packet[5] = HEADER as u8;
        // Bytes 6..8 are reserved flags, initialized to zero.
        packet[8..10].copy_from_slice(&(width as u16).to_le_bytes());
        packet[10..12].copy_from_slice(&(height as u16).to_le_bytes());
        packet[12..16].copy_from_slice(&size.to_le_bytes());
        // Assign before queueing, so dropped frames leave visible gaps.
        self.frame_id += 1;
        packet[16..24].copy_from_slice(&self.frame_id.to_le_bytes());
        packet[24..32].copy_from_slice(&timestamp_us.to_le_bytes());
        Ok(packet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_formats_and_quality() {
        let mut encoder = Encoder::new().unwrap();
        let mut id = 0u64;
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
                id += 1;
                let timestamp = (1u64 << 54) + id * 33_333;
                let frame = encoder
                    .encode(&pixels, w, h, format, quality, timestamp)
                    .unwrap();
                assert_eq!(&frame[..4], b"AVF1");
                assert_eq!(&frame[5..8], &[32, 0, 0]);
                assert_eq!(&frame[8..10], &(w as u16).to_le_bytes());
                assert_eq!(&frame[10..12], &(h as u16).to_le_bytes());
                assert_eq!(&frame[16..24], &id.to_le_bytes());
                assert_eq!(&frame[24..32], &timestamp.to_le_bytes());
                let data = &frame[32..];
                assert_eq!(&frame[12..16], &(data.len() as u32).to_le_bytes());
                if format == Format::I420 {
                    assert_eq!(frame[4], 0);
                    assert_eq!(data, i420::convert(&pixels, w, h));
                } else {
                    assert_eq!(frame[4], 1);
                    let image = turbojpeg::decompress(data, PixelFormat::RGB).unwrap();
                    assert_eq!((image.width, image.height), (w, h));
                    assert!(image.pixels[0] > 230 && image.pixels[2] < 20);
                    assert!(*image.pixels.last().unwrap() > 230);
                    if let Some(prev) = &first {
                        assert_ne!(prev, data);
                    } else {
                        first = Some(data.to_vec());
                    }
                }
            }
        }
    }
}
