#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(picture) = tap!(format198x_atari_st_neochrome::decode(data)) {
        assert_eq!(
            picture.screen.len(),
            format198x_atari_st_neochrome::SCREEN_LEN
        );
        let mode = picture.resolution;
        let pixels = picture.pixels();
        assert_eq!(pixels.len(), mode.width() * mode.height());
        assert!(pixels.iter().all(|&pixel| pixel < 1 << mode.planes()));
        if let Some(cycle) = picture.cycle {
            assert!(cycle.first < 16 && cycle.last < 16);
        }
    }
});
