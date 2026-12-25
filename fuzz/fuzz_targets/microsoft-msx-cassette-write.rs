#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_microsoft_msx_cassette::{CassetteFile, Contents, read_cas, write_cas};
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((text, rest)) = args::split(data) else {
        return;
    };
    let mut u = Unstructured::new(rest);
    let name = args::name(&mut u, 8).into_bytes();
    let load_address = args::num(&mut u);
    let entry_address = args::num(&mut u);
    let bytes = args::payload(&mut u, 66_000);
    let contents = if text {
        Contents::Text(bytes)
    } else {
        Contents::Binary {
            load_address,
            entry_address,
            data: bytes,
        }
    };
    let file = CassetteFile { name, contents };
    // A file the crate writes must read back from its image.
    if let Ok(records) = tap!(file.to_records()) {
        let Ok(image) = tap!(write_cas(&records)) else {
            return;
        };
        let read = read_cas(&image).expect("the crate's own image reads");
        let mut file = file;
        while file.name.last() == Some(&b' ') {
            file.name.pop();
        }
        assert_eq!(CassetteFile::read_all(&read), [Ok(file)]);
    }
});
