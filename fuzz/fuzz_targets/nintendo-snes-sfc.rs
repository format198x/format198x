#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_nintendo_snes_sfc as sfc;
    probe!(sfc::compute_checksum(data));
    if let Ok(image) = tap!(sfc::parse(data)) {
        probe!(image.header.video_standard());
        probe!(image.header.checksum_pair_valid());
        probe!(image.header.map.header_offset());
        probe!(image.header.chipset.coprocessor_name());
        probe!(image.header.chipset.has_ram());
        probe!(image.header.chipset.has_battery());
        probe!(image.to_bytes());
        let mut copy = data.to_vec();
        probe!(sfc::set_checksum(&mut copy, image.header.map));
    }
});
