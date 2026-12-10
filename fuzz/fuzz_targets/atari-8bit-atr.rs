#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_atari_8bit_atr::AtrImage;
    if let Ok(image) = tap!(AtrImage::parse(data)) {
        probe!(image.sector_size());
        probe!(image.sector_count());
        probe!(image.bad_sector());
        probe!(image.declared_paragraphs());
        probe!(image.trailing_bytes());
        probe!(image.boot_sector_layout());
        probe!(image.declared_size_agrees());
        for i in 0..=image.sector_count().min(64) {
            probe!(image.sector(i));
            probe!(image.sector_as_read(i));
        }
        let n = u16::from(data.get(16).copied().unwrap_or(0)) << 8
            | u16::from(data.get(17).copied().unwrap_or(0));
        probe!(image.sector(n));
        probe!(image.sector_as_read(n));
    }
});
