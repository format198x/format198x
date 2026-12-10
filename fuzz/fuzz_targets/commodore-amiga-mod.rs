#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_mod as m;
    probe!(m::is_module(data));
    if let Ok(module) = tap!(m::decode(data)) {
        probe!(module.title());
        probe!(module.channels());
        probe!(module.orders());
        for sample in &module.samples {
            probe!(sample.finetune());
            probe!(sample.loop_start());
            probe!(sample.loop_len());
            probe!(sample.data_i8().count());
        }
    }
    if let Ok((module, truncation)) = tap!(m::decode_truncated(data)) {
        probe!(module.orders());
        probe!(truncation.declared_words());
        probe!(truncation.missing_bytes());
    }
});
