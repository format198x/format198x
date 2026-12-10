#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(files) = tap!(format198x_tangerine_oric_tap::decode(data)) {
        for file in &files {
            probe!(file.kind());
            probe!(file.autorun());
            probe!(file.start_address());
            probe!(file.end_address());
        }
    }
});
