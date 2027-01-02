#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

/// Writes the checksums the archive should have, so that changes to it reach the
/// unpacking.
fn reseal(archive: &mut [u8]) {
    let crc = |data: &[u8]| {
        data.iter().fold(0_u16, |crc, &byte| {
            (0..8).fold(crc ^ u16::from(byte), |crc, _| {
                (crc >> 1) ^ if crc & 1 == 1 { 0xA001 } else { 0 }
            })
        })
    };
    if archive.len() < 56 {
        return;
    }
    let sum = crc(&archive[4..54]);
    archive[54..56].copy_from_slice(&sum.to_be_bytes());
    let mut at = 56;
    while archive[at..].starts_with(b"TR") && archive.len() >= at + 20 {
        let length = usize::from(u16::from_be_bytes([archive[at + 6], archive[at + 7]]));
        let Some(packed) = archive.get(at + 20..at + 20 + length) else {
            return;
        };
        let sum = crc(packed);
        archive[at + 16..at + 18].copy_from_slice(&sum.to_be_bytes());
        let sum = crc(&archive[at..at + 18]);
        archive[at + 18..at + 20].copy_from_slice(&sum.to_be_bytes());
        at += 20 + length;
    }
}

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_dms as dms;
    probe!(dms::is_dms(data));
    let mut archive = data.to_vec();
    reseal(&mut archive);
    for bytes in [data, &archive] {
        if let Ok(read) = tap!(dms::Archive::read_with_password(bytes, b"Amiga500")) {
            assert_eq!(read.disk.len() % (80 * 512), 0);
            assert!(read.disk.len() <= 80 * 32_000);
            assert!(read.missing.len() < 80);
        }
    }
});
