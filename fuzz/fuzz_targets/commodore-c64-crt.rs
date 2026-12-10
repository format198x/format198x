#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(crt) = tap!(format198x_commodore_c64_crt::parse(data)) {
        probe!(crt.mode());
        for chip in &crt.chips {
            probe!(chip.data.len());
        }
    }
});
