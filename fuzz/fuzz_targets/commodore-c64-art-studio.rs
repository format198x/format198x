#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(art) = tap!(format198x_commodore_c64_art_studio::decode(data)) {
        let at = |i: usize| usize::from(data.get(i).copied().unwrap_or(0));
        let (x, y) = (at(0) | at(1) << 8, at(2));
        probe!(art.pixel(x, y));
        probe!(art.color_index(x, y));
        probe!(art.pixel(at(0), at(2)));
        probe!(art.color_index(at(0), at(2)));
    }
});
