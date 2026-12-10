#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_atari_st_st::parse(data)) {
        probe!(image.geometry.size());
        probe!(image.to_bytes());
    }
});
