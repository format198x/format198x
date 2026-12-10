#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_nintendo_game_boy_cartridge as gb;
    probe!(gb::global_checksum(data));
    if let Ok(header) = tap!(gb::CartridgeHeader::parse(data)) {
        probe!(header.cgb_support());
        probe!(header.cgb_support().uses_cgb_mode());
        probe!(header.cart_type.name());
        probe!(header.cart_type.has_battery());
    }
    probe!(gb::CgbSupport::from_flag(data.first().copied().unwrap_or(0)).uses_cgb_mode());
    let mut copy = data.to_vec();
    probe!(gb::set_checksums(&mut copy));
});
