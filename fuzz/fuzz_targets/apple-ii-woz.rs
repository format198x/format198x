#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_apple_ii_woz::{Woz, crc32};
    probe!(crc32(data));
    if let Ok(woz) = tap!(Woz::parse(data)) {
        probe!(woz.info());
        probe!(woz.track_map());
        for i in 0..160 {
            probe!(woz.track(i));
        }
        probe!(woz.to_bytes());
    }
});
