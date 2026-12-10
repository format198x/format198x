#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_koala as koala;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(koala::decode(rest)) {
            // Documented: bytes are preserved verbatim in both directions.
            assert_eq!(koala::encode(&image).as_deref(), Ok(rest));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut image = koala::Koala {
        bitmap: args::exact(&mut u, koala::BITMAP_LEN),
        screen_ram: args::exact(&mut u, koala::SCREEN_RAM_LEN),
        color_ram: args::exact(&mut u, koala::COLOR_RAM_LEN),
        background: args::num(&mut u),
    };
    // Sometimes break one buffer's length.
    match args::len(&mut u, 15) {
        0 => {
            image.bitmap.pop();
        }
        1 => image.screen_ram.push(0),
        2 => {
            image.color_ram.pop();
        }
        _ => {}
    }
    let intact = image.bitmap.len() == koala::BITMAP_LEN
        && image.screen_ram.len() == koala::SCREEN_RAM_LEN
        && image.color_ram.len() == koala::COLOR_RAM_LEN;
    match tap!(koala::encode(&image)) {
        Ok(bytes) => {
            assert!(intact);
            assert_eq!(bytes.len(), koala::FILE_LEN);
            let back = koala::decode(&bytes).expect("the crate's own Koala decodes");
            assert_eq!(back, image);
            // The accessors agree with the file layout.
            for _ in 0..8 {
                let (x, y) = (args::len(&mut u, 165), args::len(&mut u, 205));
                assert_eq!(back.bit_pair(x, y), image.bit_pair(x, y));
                assert_eq!(back.color_index(x, y), image.color_index(x, y));
                if let Some(at) = koala::bitmap_offset(x, y) {
                    assert_eq!(bytes[2 + at], image.bitmap[at]);
                }
            }
        }
        Err(_) => assert!(!intact),
    }
});
