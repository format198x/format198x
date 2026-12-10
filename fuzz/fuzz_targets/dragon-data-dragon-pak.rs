#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_dragon_data_dragon_pak as pak;
    probe!(pak::parse_dragon_pak(data));
    probe!(pak::parse_pcdragon_snapshot(data));
});
