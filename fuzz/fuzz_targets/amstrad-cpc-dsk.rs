#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_amstrad_cpc_dsk as dsk;
    probe!(dsk::parse_container(data));
    if let Ok(image) = tap!(dsk::parse(data)) {
        let at = |i: usize| data.get(i).copied().unwrap_or(0);
        probe!(image.sector(at(0), at(1), at(2)));
        for side in &image.tracks {
            for track in side {
                for sector in &track.sectors {
                    probe!(sector.data.len());
                }
            }
        }
    }
});
