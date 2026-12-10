#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_dragon_data_dragon_cas as cas;
    probe!(cas::checksum_for(
        data.first().copied().unwrap_or(0),
        data.get(1).copied().unwrap_or(0),
        data.get(2..).unwrap_or(&[]),
    ));
    for image in [cas::parse_cas(data), cas::parse_cas_tolerant(data)] {
        if let Ok(image) = tap!(image) {
            probe!(image.first_header());
            probe!(image.checksums_valid());
            probe!(image.ignored_byte_count());
            probe!(image.has_ignored_bytes());
        }
    }
});
