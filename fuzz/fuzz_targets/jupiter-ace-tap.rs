#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_jupiter_ace_tap as ace;
    if let Ok(blocks) = tap!(ace::decode(data)) {
        for block in &blocks {
            probe!((block.payload(), block.parity_ok()));
            if let Some(header) = ace::Header::parse(block) {
                probe!((header.kind(), header.trimmed_name()));
            }
        }
    }
});
