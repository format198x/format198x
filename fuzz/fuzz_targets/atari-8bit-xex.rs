#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(xex) = tap!(format198x_atari_8bit_xex::parse(data)) {
        for segment in &xex.segments {
            probe!(segment.data.len());
        }
    }
});
