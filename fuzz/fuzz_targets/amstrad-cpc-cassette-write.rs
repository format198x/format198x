#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_amstrad_cpc_cassette::{CassetteFile, FileType, Record};
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(record) = tap!(Record::decode(rest)) {
            assert_eq!(Record::decode(&record.encode()), Ok(record));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let file = CassetteFile {
        name: args::name(&mut u, 18).into_bytes(),
        file_type: FileType(args::num(&mut u)),
        load_address: args::num(&mut u),
        entry_address: args::num(&mut u),
        data: args::payload(&mut u, 66_000),
    };
    // A file the crate writes must read back from its tape bytes.
    if let Ok(records) = tap!(file.to_records()) {
        let read: Vec<Record> = records
            .iter()
            .map(|r| Record::decode(&r.encode()).expect("the crate's own record decodes"))
            .collect();
        assert_eq!(CassetteFile::read_all(&read), Ok(vec![file]));
    }
});
