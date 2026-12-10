#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_csw as csw;
    for recording in [csw::decode(data), csw::decode_with_limit(data, 1 << 20)] {
        if let Ok(recording) = tap!(recording) {
            probe!(recording.version());
            probe!(recording.sample_rate());
            probe!(recording.initial_high());
            probe!(recording.pulse_count());
            probe!(recording.pulse_lengths().take(1 << 20).count());
        }
    }
});
