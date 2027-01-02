//! The two checksums DMS uses.

/// The CRC of a header or of packed data: CRC-16 with the polynomial `$A001`, from 0.
pub(crate) fn crc(data: &[u8]) -> u16 {
    data.iter().fold(0, |crc, &byte| {
        (0..8).fold(crc ^ u16::from(byte), |crc, _| {
            crc >> 1 ^ if crc & 1 == 1 { 0xA001 } else { 0 }
        })
    })
}

/// The bytes of an unpacked track, added up.
pub(crate) fn sum(data: &[u8]) -> u16 {
    data.iter()
        .fold(0, |sum, &byte| sum.wrapping_add(u16::from(byte)))
}
