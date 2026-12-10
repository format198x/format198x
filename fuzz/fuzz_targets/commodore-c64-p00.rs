#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(p00) = tap!(format198x_commodore_c64_p00::parse(data)) {
        probe!(p00.prg_bytes());
    }
});
