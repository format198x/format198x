#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_art_studio as art;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(art::decode(rest)) {
            // Documented: encode always emits the canonical 9,009 bytes with a zero pad, and
            // decode ignores whatever trailed the screen RAM.
            let bytes = art::encode(&image).expect("a decoded image encodes");
            assert_eq!(bytes.len(), art::FILE_LEN);
            assert_eq!(bytes[..art::MIN_FILE_LEN], rest[..art::MIN_FILE_LEN]);
            assert!(bytes[art::MIN_FILE_LEN..].iter().all(|&b| b == 0));
            assert_eq!(art::decode(&bytes).as_ref(), Ok(&image));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut image = art::ArtStudio {
        bitmap: args::exact(&mut u, art::BITMAP_LEN),
        screen_ram: args::exact(&mut u, art::SCREEN_RAM_LEN),
    };
    match args::len(&mut u, 11) {
        0 => {
            image.bitmap.push(0);
        }
        1 => {
            image.screen_ram.pop();
        }
        _ => {}
    }
    let intact =
        image.bitmap.len() == art::BITMAP_LEN && image.screen_ram.len() == art::SCREEN_RAM_LEN;
    match tap!(art::encode(&image)) {
        Ok(bytes) => {
            assert!(intact);
            assert_eq!(bytes.len(), art::FILE_LEN);
            let back = art::decode(&bytes).expect("the crate's own Art Studio file decodes");
            assert_eq!(back, image);
            for _ in 0..8 {
                let (x, y) = (args::len(&mut u, 325), args::len(&mut u, 205));
                assert_eq!(back.pixel(x, y), image.pixel(x, y));
                assert_eq!(back.color_index(x, y), image.color_index(x, y));
            }
        }
        Err(_) => assert!(!intact),
    }
});
