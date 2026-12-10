#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_pzx::{Kind, decode};
    if let Ok(blocks) = tap!(decode(data)) {
        for block in &blocks {
            probe!(block.tag());
            probe!(block.payload());
            match block.kind() {
                Kind::Pulses(pulses) => {
                    probe!(pulses.runs().take(1 << 20).count());
                }
                Kind::Data(d) => {
                    probe!(d.bytes());
                    probe!(d.symbol(false).count());
                    probe!(d.symbol(true).count());
                    probe!(d.bits().take(1 << 20).count());
                }
                _ => {}
            }
        }
    }
});
