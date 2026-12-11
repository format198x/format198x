#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_crt as crt;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(cart) = tap!(crt::parse(rest)) {
            probe!(cart.mode());
            if let Ok(bytes) = tap!(crt::encode(&cart)) {
                assert_eq!(crt::parse(&bytes).as_ref(), Ok(&cart));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut chips = Vec::new();
    for _ in 0..args::len(&mut u, 5) {
        let size = if args::len(&mut u, 31) == 0 {
            65_536
        } else {
            args::len(&mut u, 9000)
        };
        chips.push(crt::CrtChip {
            chip_type: args::num(&mut u),
            bank: args::num(&mut u),
            load_address: args::num(&mut u),
            data: args::payload(&mut u, size),
        });
    }
    let cart = crt::CrtCartridge {
        hardware_type: args::num(&mut u),
        exrom: args::flag(&mut u),
        game: args::flag(&mut u),
        name: args::name(&mut u, 36),
        chips,
    };
    match tap!(crt::encode(&cart)) {
        Ok(bytes) => {
            let back = crt::parse(&bytes).expect("the crate's own CRT parses");
            assert_eq!(back.hardware_type, cart.hardware_type);
            assert_eq!((back.exrom, back.game), (cart.exrom, cart.game));
            assert_eq!(back.chips, cart.chips);
            // Documented (encode: "the same cartridge when the name has no trailing
            // whitespace and no NUL"): the field is NUL padded, and the reader stops
            // at the first NUL and trims trailing whitespace.
            // Finding (#222): encode accepts such a name instead of refusing it.
            let expected = cart.name.split('\0').next().unwrap_or_default().trim_end();
            assert_eq!(back.name, expected);
        }
        Err(crt::CrtEncodeError::NameTooLong { actual }) => assert!(actual > 32),
        Err(crt::CrtEncodeError::ChipTooLarge { index }) => {
            assert!(cart.chips[index].data.len() > 65_535)
        }
        Err(crt::CrtEncodeError::NoChips) => assert!(cart.chips.is_empty()),
    }
});
