#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_nintendo_nes_ines::parse(data)) {
        probe!(image.to_bytes());
        probe!(image.prg_rom.len() + image.chr_rom.len() + image.trailing.len());
    }
});
