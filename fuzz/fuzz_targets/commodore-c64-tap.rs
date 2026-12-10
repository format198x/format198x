#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(tap) = tap!(format198x_commodore_c64_tap::parse_tap(data)) {
        probe!(tap.pulses.iter().map(|&p| u64::from(p)).sum::<u64>());
    }
});
