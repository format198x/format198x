#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_c64_d64 as d64;
    let track = data.first().copied().unwrap_or(0);
    let sector = data.get(1).copied().unwrap_or(0);
    let rest = data.get(2..).unwrap_or(&[]);
    probe!(d64::sectors_in_track(track));
    probe!(d64::read_sector(rest, track, sector));
    probe!(d64::parse_directory(data));
    probe!(d64::extract_first_prg(data));
});
