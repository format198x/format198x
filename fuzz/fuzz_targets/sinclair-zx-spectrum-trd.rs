#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_trd as trd;
    if let Ok(disk) = tap!(trd::Disk::from_bytes(data)) {
        let image = disk.image();
        assert_eq!(image.as_bytes().len(), image.geometry().image_size());
        assert!(image.as_bytes().starts_with(data), "nothing is dropped");
    }
    if let Ok(image) = tap!(trd::decode(data)) {
        let geometry = image.geometry();
        probe!(geometry.tracks() as usize + usize::from(geometry.sides()) + geometry.image_size());
        probe!(image.as_bytes().len());
        let at = |i: usize| data.get(i).copied().unwrap_or(0);
        probe!(image.sector(at(0), at(1), at(2)));
        probe!(image.sector(at(0) % 80, at(1) % 2, at(2) % 17));
    }
});
