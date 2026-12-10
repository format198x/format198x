#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_scl as scl;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(archive) = tap!(scl::decode(rest)) {
            let files: Vec<_> = archive.files().collect();
            let bytes =
                scl::encode(&files, archive.integrity()).expect("a decoded archive re-encodes");
            // The signature is matched without regard to case; the encoder writes it in capitals.
            assert_eq!(bytes[8..], rest[8..], "re-encoded archive differs");
            let again = scl::decode(&bytes).expect("re-encoded archive decodes");
            assert_eq!(again.files().collect::<Vec<_>>(), files);
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let count = if args::len(&mut u, 31) == 0 {
        256
    } else {
        args::len(&mut u, 6)
    };
    let mut headers = Vec::new();
    let mut sectors = Vec::new();
    for _ in 0..count {
        let mut header = [0u8; 14];
        let fill = args::payload(&mut u, 14);
        header[..fill.len()].copy_from_slice(&fill);
        // The last header byte is the sector count: small, but sometimes anything.
        header[13] = if args::len(&mut u, 15) == 0 {
            args::num(&mut u)
        } else {
            args::len(&mut u, 5) as u8
        };
        let mut body = args::payload(&mut u, usize::from(header[13]) * 256);
        body.resize(usize::from(header[13]) * 256, 0);
        // Sometimes the body is the wrong length.
        match args::len(&mut u, 15) {
            0 => body.push(0),
            1 => {
                body.pop();
            }
            _ => {}
        }
        headers.push(header);
        sectors.push(body);
    }
    let files: Vec<_> = headers
        .iter()
        .zip(&sectors)
        .map(|(header, sectors)| scl::File { header, sectors })
        .collect();
    let integrity = if args::flag(&mut u) {
        scl::Integrity::Checksum
    } else {
        scl::Integrity::NoTrailer
    };
    if let Ok(bytes) = tap!(scl::encode(&files, integrity)) {
        assert!(scl::has_signature(&bytes));
        let archive = scl::decode(&bytes).expect("the crate's own SCL decodes");
        assert_eq!(archive.integrity(), integrity);
        let back: Vec<_> = archive.files().collect();
        assert_eq!(back, files);
    }
});
