#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx81_p::Zx81Image;
    probe!(Zx81Image::from_ram(data));
    if let Ok(image) = tap!(Zx81Image::parse(data)) {
        probe!(image.bytes().len());
        probe!(image.e_line());
        probe!(image.program().len());
        probe!(image.required_ram_bytes());
    }
});
