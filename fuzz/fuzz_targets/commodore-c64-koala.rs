#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(koala) = tap!(format198x_commodore_c64_koala::decode(data)) {
        let at = |i: usize| usize::from(data.get(i).copied().unwrap_or(0));
        let (x, y) = (at(0) | at(1) << 8, at(2));
        probe!(koala.bit_pair(x, y));
        probe!(koala.color_index(x, y));
        probe!(koala.bit_pair(at(0), at(2)));
        probe!(koala.color_index(at(0), at(2)));
    }
});
