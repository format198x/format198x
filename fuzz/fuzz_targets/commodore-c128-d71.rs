#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_c128_d71 as d71;
    let track = data.first().copied().unwrap_or(0);
    let sector = data.get(1).copied().unwrap_or(0);
    let rest = data.get(2..).unwrap_or(&[]);
    probe!(d71::sectors_in_track(track));
    probe!(d71::read_sector(rest, track, sector));
    probe!(d71::parse_directory(data));
    probe!(d71::extract_first_prg(data));
});
