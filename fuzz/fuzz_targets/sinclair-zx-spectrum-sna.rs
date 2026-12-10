#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(sna) = tap!(format198x_sinclair_zx_spectrum_sna::Sna::parse(data)) {
        probe!(sna.pc());
        for bank in 0..=8 {
            probe!(sna.bank(bank));
        }
        probe!(sna.bank(data.first().copied().unwrap_or(0)));
    }
});
