#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_c64_g64 as g64;
    probe!(g64::standard_speed_zone(usize::from(
        data.first().copied().unwrap_or(0)
    )));
    if let Ok(image) = tap!(g64::parse(data)) {
        for track in image.half_tracks.iter().flatten() {
            probe!(track.gcr.len());
        }
    }
});
