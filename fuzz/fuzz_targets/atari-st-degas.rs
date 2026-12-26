#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(picture) = tap!(format198x_atari_st_degas::decode(data)) {
        assert_eq!(picture.screen.len(), format198x_atari_st_degas::SCREEN_LEN);
        let mode = picture.resolution;
        let pixels = picture.pixels();
        assert_eq!(pixels.len(), mode.width() * mode.height());
        assert!(pixels.iter().all(|&pixel| pixel < 1 << mode.planes()));
        if let Some(cycles) = picture.cycles {
            assert!(
                cycles
                    .iter()
                    .all(|c| c.first < 16 && c.last < 16 && c.sixtieths() <= 128)
            );
        }
    }
});
