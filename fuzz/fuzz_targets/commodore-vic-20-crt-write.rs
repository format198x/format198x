#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_vic_20_crt as vic;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(cart) = tap!(vic::parse(rest)) {
            probe!(cart.is_autostart());
            if let Ok(bytes) = tap!(vic::encode(&cart)) {
                assert_eq!(vic::parse(&bytes).as_ref(), Ok(&cart));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    for _ in 0..args::len(&mut u, 4) {
        let load_address = match args::len(&mut u, 6) {
            0 => args::num(&mut u),
            1 => 0x7FFF,
            2 => 0xBFFF,
            3 => 0x2000,
            _ => 0xA000,
        };
        let size = match args::len(&mut u, 6) {
            0 => args::len(&mut u, 70_000),
            1 => 0x2000,
            _ => args::len(&mut u, 0x2100),
        };
        let mut block = vic::CartridgeBlock {
            load_address,
            data: args::payload(&mut u, size),
        };
        // Sometimes plant the autostart signature at $A004.
        if args::len(&mut u, 3) == 0 && load_address == 0xA000 && block.data.len() >= 9 {
            block.data[4..9].copy_from_slice(&[0x41, 0x30, 0xC3, 0xC2, 0xCD]);
        }
        blocks.push(block);
    }
    let cart = vic::Cartridge {
        hardware_type: if args::len(&mut u, 9) == 0 {
            args::num(&mut u)
        } else {
            0
        },
        name: args::name(&mut u, 36),
        blocks,
    };
    if let Ok(bytes) = tap!(vic::encode(&cart)) {
        let back = vic::parse(&bytes).expect("the crate's own VIC-20 CRT parses");
        assert_eq!(back.hardware_type, cart.hardware_type);
        assert_eq!(back.blocks, cart.blocks);
        assert_eq!(back.is_autostart(), cart.is_autostart());
        // Documented (Cartridge::name): the field is padded with NUL or space and the reader
        // strips a trailing run of either.
        assert_eq!(back.name, cart.name.trim_end_matches(['\0', ' ']));
    }
});
