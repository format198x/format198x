#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_spectravideo_svi_cas::decode(data)) {
        probe!(image.blocks().iter().map(Vec::len).sum::<usize>());
        probe!(image.into_blocks());
    }
});
