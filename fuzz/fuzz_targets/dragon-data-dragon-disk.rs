#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_dragon_data_dragon_disk::parse_vdk(data)) {
        let at = |i: usize| data.get(i).copied().unwrap_or(0);
        probe!(image.sector(at(0), at(1), at(2)));
        probe!(image.data().len());
        probe!(image.contains_directory_entry(
            &data[..data.len().min(8)],
            &data[data.len().min(8)..data.len().min(11)],
        ));
        probe!(
            image
                .to_vdk_bytes()
                .expect("a parsed VDK has the geometry VDK carries")
        );
    }
});
