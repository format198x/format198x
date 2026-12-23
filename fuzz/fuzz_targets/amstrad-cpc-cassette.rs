#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../cpc_tape.rs"]
mod cpc_tape;

use format198x_amstrad_cpc_cassette::{CassetteFile, Header, Record};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The input as one record, exactly as a tape reader would hand it over.
    if let Ok(record) = tap!(Record::decode(data)) {
        if let Ok(header) = tap!(Header::from_record(&record)) {
            assert_eq!(Header::from_record(&header.to_record()), Ok(header));
        }
    }
    // The input as a tape of records whose checksums are right, so that the
    // block and file rules are reached.
    probe!(CassetteFile::read_all(&cpc_tape::records(data)));
});
