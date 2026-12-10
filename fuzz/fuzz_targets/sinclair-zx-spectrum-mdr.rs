#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_mdr as mdr;
    probe!(mdr::checksum(data));
    if let Ok(image) = tap!(mdr::MdrImage::parse(data)) {
        probe!(image.sector_count());
        probe!(image.data().len());
        probe!(image.to_bytes());
        let n = usize::from(data.first().copied().unwrap_or(0));
        // A full-width index taken from the input itself, plus the extremes.
        let mut wide = [0u8; 8];
        for (slot, byte) in wide.iter_mut().zip(data.iter().rev()) {
            *slot = *byte;
        }
        let wide = usize::from_le_bytes(wide);
        for i in [
            0,
            n,
            n * 4,
            image.sector_count().saturating_sub(1),
            image.sector_count(),
            usize::MAX,
            usize::MAX - n,
            usize::MAX / 543,
            usize::MAX / 543 + 1,
            wide,
            wide.rotate_left(32),
        ] {
            probe!(image.sector(i));
            probe!(image.sector_header(i));
        }
    }
});
