#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(prg) = tap!(format198x_commodore_c64_prg::PrgFile::parse(data)) {
        probe!(prg.end_address());
    }
});
