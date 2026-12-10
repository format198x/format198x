#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_scr as scr;
    let at = |i: usize| usize::from(data.get(i).copied().unwrap_or(0));
    let (x, y) = (at(0) | at(1) << 8, at(2));
    probe!(scr::bitmap_file_offset(y, x));
    probe!(scr::attribute_file_offset(y, x));
    if let Ok(screen) = tap!(scr::decode(data)) {
        probe!(screen.pixel(x, y));
        probe!(screen.pixel(at(0), at(2)));
    }
});
