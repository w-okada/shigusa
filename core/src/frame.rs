//! Shared AVF1 wire format.
use serde::{Deserialize, Serialize};
pub const DEFAULT_QUALITY: u8 = 85;
pub const HEADER: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Format {
    I420 = 0,
    Jpeg = 1,
}

impl std::str::FromStr for Format {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "jpeg" => Ok(Self::Jpeg),
            "i420" => Ok(Self::I420),
            _ => Err("expected jpeg or i420".into()),
        }
    }
}

pub fn write_header(
    packet: &mut [u8],
    width: usize,
    height: usize,
    format: Format,
    frame_id: u64,
    timestamp_us: u64,
) {
    let size = (packet.len() - HEADER) as u32;
    packet[..4].copy_from_slice(b"AVF1");
    packet[4] = format as u8;
    packet[5] = HEADER as u8;
    packet[6..8].fill(0);
    packet[8..10].copy_from_slice(&(width as u16).to_le_bytes());
    packet[10..12].copy_from_slice(&(height as u16).to_le_bytes());
    packet[12..16].copy_from_slice(&size.to_le_bytes());
    packet[16..24].copy_from_slice(&frame_id.to_le_bytes());
    packet[24..32].copy_from_slice(&timestamp_us.to_le_bytes());
}
