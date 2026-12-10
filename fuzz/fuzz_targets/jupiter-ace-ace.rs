#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_jupiter_ace_ace as ace;
    probe!(ace::decode(data));
    if let Ok(snapshot) = tap!(ace::Snapshot::parse(data)) {
        probe!(snapshot.top_address());
    }
});
