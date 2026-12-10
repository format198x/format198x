#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_scl as scl;
    probe!(scl::has_signature(data));
    if let Ok(archive) = tap!(scl::decode(data)) {
        probe!(archive.integrity());
        for file in archive.files() {
            probe!(file.header.len() + file.sectors.len());
        }
    }
});
