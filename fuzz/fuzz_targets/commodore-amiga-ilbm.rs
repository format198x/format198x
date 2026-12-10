#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_ilbm as ilbm;
    probe!(ilbm::decode(data));
    if let Ok(planar) = tap!(ilbm::decode_planar(data)) {
        probe!(planar.width());
        probe!(planar.height());
        probe!(planar.palette());
        probe!(planar.row_bytes());
        probe!(planar.plane_len());
        for i in 0..=planar.n_planes().max(8) {
            probe!(planar.plane(i));
        }
        probe!(planar.plane(data.first().copied().unwrap_or(0)));
        probe!(planar.to_ilbm());
    }
});
