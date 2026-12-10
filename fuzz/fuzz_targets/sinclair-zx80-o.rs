#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx80_o::Zx80Image;
    probe!(Zx80Image::from_ram(data));
    if let Ok(image) = tap!(Zx80Image::parse(data)) {
        probe!(image.bytes().len());
        probe!(image.end_address());
    }
});
