#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_p00 as p00;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(file) = tap!(p00::parse(rest)) {
            probe!(file.prg_bytes().len());
            // The name is read back trimmed and lossily decoded, so compare the second
            // encoding with the first parse rather than with the input bytes.
            if let Ok(bytes) = tap!(p00::encode(&file)) {
                assert_eq!(p00::parse(&bytes).as_ref(), Ok(&file));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let name = args::name(&mut u, 20);
    let size = if args::len(&mut u, 15) == 0 { 1 } else { 5000 };
    let file = p00::P00File {
        name: name.clone(),
        record_size: args::num(&mut u),
        data: args::payload(&mut u, size),
    };
    match tap!(p00::encode(&file)) {
        Ok(bytes) => {
            assert!(name.len() <= 16 && file.data.len() >= 2);
            assert_eq!(bytes.len(), 26 + file.data.len());
            let back = p00::parse(&bytes).expect("the crate's own P00 parses");
            assert_eq!(back.data, file.data, "body");
            assert_eq!(back.record_size, file.record_size, "record size");
            assert_eq!(back.prg_bytes(), file.data);
            // Documented (P00File::name): the reader strips the trailing $00 padding and nothing
            // else, so the name compares with its trailing NULs removed.
            assert_eq!(back.name, name.trim_end_matches('\0'), "name");
        }
        Err(p00::P00EncodeError::NameTooLong { actual }) => {
            assert!(actual > 16 && actual == name.len())
        }
        Err(p00::P00EncodeError::NoLoadAddress) => assert!(file.data.len() < 2),
    }
});
