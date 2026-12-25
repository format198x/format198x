#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_commodore_amiga_amos::AmosFile;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(file) = tap!(AmosFile::parse(data)) {
        let length = u32::try_from(file.body().len()).expect("the length is 32 bits");
        let parts = [
            file.header().as_slice(),
            &length.to_be_bytes(),
            file.body(),
            file.banks(),
        ];
        assert_eq!(parts.concat(), data, "the parts are not the file");
    }
});
