#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_rzx::{Block, Rzx, decode_frames};
    let count = u32::from(data.first().copied().unwrap_or(0)) << 8
        | u32::from(data.get(1).copied().unwrap_or(0));
    probe!(decode_frames(data.get(2..).unwrap_or(&[]), count));
    if let Ok(rzx) = tap!(Rzx::parse(data)) {
        for block in &rzx.blocks {
            match block {
                Block::Snapshot(snapshot) => {
                    probe!(snapshot.snapshot());
                }
                Block::Input(input) => {
                    probe!(input.frame_stream());
                    probe!(input.frames());
                }
                _ => {}
            }
        }
    }
});
