#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_atari_st_ym::Effect;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(ym) = tap!(format198x_atari_st_ym::parse(data)) {
        assert!(ym.clock > 0 && ym.rate > 0);
        assert!(ym.loop_frame < ym.frames.len());
        for index in 0..ym.frames.len() {
            let frame = ym.frame(index).expect("a frame the tune has");
            assert!(frame.envelope.is_none_or(|shape| shape < 16));
            for effect in frame.effects.into_iter().flatten() {
                if let Effect::Drum { voice, sample, .. } = effect {
                    assert!(voice < 3 && !ym.drums[usize::from(sample)].is_empty());
                }
            }
        }
        assert!(ym.frame(ym.frames.len()).is_none());
    }
});
