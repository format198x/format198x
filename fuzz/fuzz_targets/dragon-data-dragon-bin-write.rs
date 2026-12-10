#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_dragon_data_dragon_bin as bin;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(bin::parse_dragon_bin(rest)) {
            probe!(image.end_address());
            assert_eq!(
                bin::encode_dragon_bin(&image).as_deref(),
                Ok(rest),
                "parse then encode changed the file"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let size = match args::len(&mut u, 9) {
        0 => 65_535 + args::len(&mut u, 2),
        _ => args::len(&mut u, 3000),
    };
    let image = bin::DragonBinImage {
        file_type: if args::len(&mut u, 7) == 0 {
            args::num(&mut u)
        } else {
            bin::DRAGON_BIN_MACHINE_CODE_TYPE
        },
        load_address: args::num(&mut u),
        exec_address: args::num(&mut u),
        payload: args::payload(&mut u, size),
    };
    probe!(image.end_address());
    match tap!(bin::encode_dragon_bin(&image)) {
        Ok(bytes) => {
            assert_eq!(bytes.len(), 9 + image.payload.len());
            assert_eq!(bin::parse_dragon_bin(&bytes).as_ref(), Ok(&image));
        }
        Err(bin::DragonBinEncodeError::UnsupportedFileType { actual }) => {
            assert_eq!(actual, image.file_type);
            assert_ne!(actual, bin::DRAGON_BIN_MACHINE_CODE_TYPE);
        }
        Err(bin::DragonBinEncodeError::PayloadTooLong { actual }) => assert!(actual > 65_535),
    }
});
