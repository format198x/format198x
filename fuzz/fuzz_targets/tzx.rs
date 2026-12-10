#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(tzx) = tap!(format198x_tzx::decode(data)) {
        for block in &tzx.blocks {
            probe!(block.id());
            probe!(block.payload().len());
        }
    }
});
