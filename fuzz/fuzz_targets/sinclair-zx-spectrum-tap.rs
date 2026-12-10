#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_tap as tap;
    probe!(tap::Header::from_payload(data));
    if let Ok(blocks) = tap!(tap::decode(data)) {
        for block in &blocks {
            probe!(block.parity());
            probe!(block.written_parity());
            probe!(block.parity_ok());
            probe!(block.tape_bytes());
            if let Ok(header) = tap!(tap::Header::from_payload(&block.data)) {
                probe!(header.block());
            }
        }
    }
});
