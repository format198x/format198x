#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_microsoft_msx_cassette::{CassetteFile, Contents, read_cas, write_cas};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(records) = tap!(read_cas(data)) else {
        return;
    };
    // Rewriting pads the last record out, and must change nothing after that.
    let image = write_cas(&records).expect("a record read from an image has no mark in it");
    assert_eq!(read_cas(&image).as_ref(), Ok(&records));
    for file in CassetteFile::read_all(&records).into_iter().flatten() {
        // Only a program that starts like a name record can be refused.
        let Ok(written) = tap!(file.to_records()) else {
            assert!(
                matches!(&file.contents, Contents::Program(p) if p[..10].iter().all(|b| *b == p[0]))
            );
            continue;
        };
        assert_eq!(CassetteFile::read_all(&written), [Ok(file)]);
    }
});
