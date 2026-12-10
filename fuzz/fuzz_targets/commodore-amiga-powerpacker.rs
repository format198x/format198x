#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_powerpacker as pp;
    probe!(pp::is_powerpacked(data));
    probe!(pp::decrunch(data));
});
