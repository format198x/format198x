#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_specnext_zx_spectrum_next_nex::Nex;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(nex) = tap!(Nex::parse(data)) {
        let bytes = nex.encode().expect("a parsed program encodes");
        assert_eq!(bytes, data, "parse then encode changed the file");
    }
});
