#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_acorn_adfs as adfs;
    probe!(adfs::map_total_sectors(data));
    probe!(adfs::map_checksum(data));
    probe!(adfs::root_directory(data));
    if let Ok(format) = tap!(adfs::detect(data)) {
        probe!(adfs::padded(data, format));
    }
    probe!(adfs::Format::from_total_sectors(
        usize::from(data.first().copied().unwrap_or(0)) * 256
    ));
});
