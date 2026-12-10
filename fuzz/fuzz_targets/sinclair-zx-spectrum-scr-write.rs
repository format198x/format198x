#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_scr as scr;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(screen) = tap!(scr::decode(rest)) {
            // The interleave is a permutation, so the file comes back byte for byte.
            assert_eq!(scr::encode(&screen).as_deref(), Ok(rest));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut screen = scr::Screen {
        bitmap: args::exact(&mut u, scr::BITMAP_LEN),
        attributes: args::exact(&mut u, scr::ATTRIBUTES_LEN),
    };
    match args::len(&mut u, 11) {
        0 => {
            screen.bitmap.pop();
        }
        1 => screen.attributes.push(0),
        _ => {}
    }
    let intact =
        screen.bitmap.len() == scr::BITMAP_LEN && screen.attributes.len() == scr::ATTRIBUTES_LEN;
    match tap!(scr::encode(&screen)) {
        Ok(bytes) => {
            assert!(intact);
            assert_eq!(scr::decode(&bytes).as_ref(), Ok(&screen));
            for _ in 0..8 {
                let (y, column) = (args::len(&mut u, 195), args::len(&mut u, 34));
                if let Some(at) = scr::bitmap_file_offset(y, column) {
                    assert_eq!(
                        bytes[at],
                        screen.bitmap[y * scr::COLUMNS + column],
                        "({y},{column})"
                    );
                }
                let (row, column) = (args::len(&mut u, 25), args::len(&mut u, 33));
                if let Some(at) = scr::attribute_file_offset(row, column) {
                    assert_eq!(bytes[at], screen.attributes[row * scr::COLUMNS + column]);
                }
            }
        }
        Err(_) => assert!(!intact),
    }
});
