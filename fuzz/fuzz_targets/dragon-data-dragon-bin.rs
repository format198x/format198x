#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_dragon_data_dragon_bin::parse_dragon_bin(data)) {
        probe!(image.end_address());
    }
});
