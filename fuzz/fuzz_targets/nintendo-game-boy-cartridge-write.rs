#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_nintendo_game_boy_cartridge as gb;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(header) = tap!(gb::CartridgeHeader::parse(rest)) {
            probe!(header.cgb_support());
            probe!(header.cart_type.has_battery());
            // A ROM that parsed has the right header checksum; fixing the checksums must
            // keep the header the same except for the global checksum.
            let mut copy = rest.to_vec();
            let sums = gb::set_checksums(&mut copy).expect("a parsed ROM is long enough");
            assert_eq!(sums.header, header.header_checksum);
            assert_eq!(copy[..0x14E], rest[..0x14E]);
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // Mostly ROMs that match their own size code, so the parser accepts the result.
    let code = args::len(&mut u, 5);
    let size = match args::len(&mut u, 5) {
        0 => args::len(&mut u, 0x9000),
        _ => 0x8000 << code,
    };
    let mut rom = args::exact(&mut u, size);
    if rom.len() > 0x150 {
        rom[0x147] = [0, 1, 2, 3, 5, 6, 0x10, 0x13, 0x19, 0x1B][args::len(&mut u, 9)];
        rom[0x148] = code as u8;
        rom[0x149] = args::len(&mut u, 5) as u8;
    }
    let before = rom.clone();
    match tap!(gb::set_checksums(&mut rom)) {
        Ok(sums) => {
            assert!(before.len() >= 0x8000);
            assert_eq!(rom[0x14D], sums.header, "header checksum byte");
            assert_eq!(
                u16::from_be_bytes([rom[0x14E], rom[0x14F]]),
                sums.global,
                "global checksum word"
            );
            assert_eq!(
                sums.global,
                gb::global_checksum(&rom),
                "global checksum covers the finished ROM"
            );
            // The header checksum: x = x - byte - 1 over $0134..=$014C.
            let expected = rom[0x134..=0x14C]
                .iter()
                .fold(0u8, |x, &b| x.wrapping_sub(b).wrapping_sub(1));
            assert_eq!(sums.header, expected);
            // Documented: a ROM whose checksums were already right is left unchanged.
            let once = rom.clone();
            assert_eq!(gb::set_checksums(&mut rom), Ok(sums));
            assert_eq!(rom, once);
            // Only the three checksum bytes may differ from what went in.
            for (i, (a, b)) in rom.iter().zip(&before).enumerate() {
                assert!(a == b || matches!(i, 0x14D..=0x14F), "byte {i:#x} changed");
            }
            if let Ok(header) = gb::CartridgeHeader::parse(&rom) {
                assert_eq!(header.header_checksum, sums.header);
                assert_eq!(header.global_checksum, sums.global);
            }
        }
        Err(_) => {
            assert!(before.len() < 0x8000);
            assert_eq!(rom, before);
        }
    }
});
