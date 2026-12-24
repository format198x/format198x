#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_amstrad_cpc_sna::Snapshot;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(snapshot) = tap!(Snapshot::parse(data)) {
        let bytes = snapshot.encode().expect("a parsed snapshot encodes");
        assert_eq!(bytes, data, "parse then encode changed the file");
    }
});
