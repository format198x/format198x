#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_mattel_aquarius_caq::{Error, NAME_LENGTH, Recording, read_caq, write_caq};
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(tape) = tap!(read_caq(rest)) {
            match tap!(write_caq(&tape)) {
                Ok(image) => assert_eq!(read_caq(&image), Ok(tape)),
                // A file's own tails can part recordings that the ROM's would not.
                Err(error) => assert!(matches!(error, Error::Ambiguous(_)), "{error}"),
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut tape = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        let mut data = args::payload(&mut u, 400);
        tape.push(if args::flag(&mut u) {
            Recording::Array(data)
        } else {
            if args::flag(&mut u) {
                data.extend([0; 3]);
            }
            let name = args::payload(&mut u, NAME_LENGTH + 1);
            Recording::Program { name, data }
        });
    }
    if let Ok(image) = tap!(write_caq(&tape))
        && !tape.is_empty()
    {
        assert_eq!(read_caq(&image), Ok(tape));
    }
});
