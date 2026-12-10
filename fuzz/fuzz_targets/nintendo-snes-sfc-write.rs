#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_nintendo_snes_sfc as sfc;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(sfc::parse(rest)) {
            assert_eq!(
                image.to_bytes(),
                rest,
                "parse then to_bytes changed the file"
            );
            probe!(image.header.video_standard());
            probe!(image.header.chipset.coprocessor_name());
            probe!(sfc::compute_checksum(image.rom));
            // Patch the checksum on a copy and read it back through the parser.
            let mut copy = rest.to_vec();
            let skip = image.copier_header.map_or(0, <[u8]>::len);
            if let Ok(sum) = tap!(sfc::set_checksum(&mut copy[skip..], image.header.map)) {
                if let Ok(again) = sfc::parse(&copy) {
                    if again.header.map == image.header.map {
                        assert_eq!(again.header.checksum, sum);
                        assert!(again.header.checksum_pair_valid());
                    }
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let size = match args::len(&mut u, 6) {
        0 => args::len(&mut u, 0x200),
        1 => 0x7FC0 + args::len(&mut u, 0x80),
        2 => 0x40_FFC0 + args::len(&mut u, 0x80),
        3 => args::len(&mut u, 0x4_0000),
        _ => 0x8000 + args::len(&mut u, 0x1_8000),
    };
    let mut rom = args::exact(&mut u, size);
    let map = [
        sfc::MapMode::LoRom,
        sfc::MapMode::HiRom,
        sfc::MapMode::ExHiRom,
    ][args::len(&mut u, 2)];
    // The sum must be defined for every length, empty included.
    probe!(sfc::compute_checksum(&rom));
    let before = rom.clone();
    let result = tap!(sfc::set_checksum(&mut rom, map));
    let at = map.header_offset() + 0x1C;
    match result {
        Ok(sum) => {
            assert!(rom.len() >= at + 4);
            let complement = u16::from_le_bytes([rom[at], rom[at + 1]]);
            let stored = u16::from_le_bytes([rom[at + 2], rom[at + 3]]);
            assert_eq!(stored, sum, "stored checksum");
            assert_eq!(complement, !sum, "stored complement");
            // The pair adds to the same bytes however it is set, so the sum of the finished
            // ROM is the checksum it carries.
            assert_eq!(
                sfc::compute_checksum(&rom),
                sum,
                "checksum of the finished ROM"
            );
            // Nothing outside the four bytes changes, and doing it twice changes nothing more.
            assert_eq!(rom[..at], before[..at]);
            assert_eq!(rom[at + 4..], before[at + 4..]);
            let once = rom.clone();
            assert_eq!(sfc::set_checksum(&mut rom, map), Ok(sum));
            assert_eq!(rom, once, "set_checksum is idempotent");
            // A parsed file reads the same pair back.
            if let Ok(image) = sfc::parse(&rom) {
                if image.header.map == map && image.copier_header.is_none() {
                    assert_eq!(image.header.checksum, sum);
                    assert!(image.header.checksum_pair_valid());
                }
            }
        }
        Err(_) => {
            assert!(rom.len() < at + 4);
            assert_eq!(rom, before, "a failed call left the ROM untouched");
        }
    }
});
