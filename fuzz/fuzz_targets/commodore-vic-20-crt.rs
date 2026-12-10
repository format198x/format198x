#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(cart) = tap!(format198x_commodore_vic_20_crt::parse(data)) {
        probe!(cart.is_autostart());
    }
});
