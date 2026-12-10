#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_acorn_atom_atm as atm;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(atm::parse(rest)) {
            probe!(image.end_address());
            // The name field is read lossily as Latin-1, so a re-encode may refuse a name with
            // non-printable bytes; when it accepts, the file must read back the same.
            if let Ok(bytes) = tap!(atm::encode(&image)) {
                assert_eq!(atm::parse(&bytes).as_ref(), Ok(&image));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let size = if args::len(&mut u, 15) == 0 {
        65_536
    } else {
        args::len(&mut u, 2000)
    };
    let image = atm::AtmImage {
        filename: args::name(&mut u, 20),
        load_address: args::num(&mut u),
        exec_address: args::num(&mut u),
        payload: args::payload(&mut u, size),
    };
    probe!(image.end_address());
    if let Ok(bytes) = tap!(atm::encode(&image)) {
        let back = atm::parse(&bytes).expect("the crate's own ATM parses");
        assert_eq!(back.load_address, image.load_address);
        assert_eq!(back.exec_address, image.exec_address);
        assert_eq!(back.payload, image.payload);
        // The header field is zero or space padded to 16 bytes and the reader trims it.
        assert_eq!(back.filename, image.filename.trim_end(), "filename");
    }
});
