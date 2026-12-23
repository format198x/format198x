//! Turns fuzzer input into Amstrad CPC cassette records.

use format198x_amstrad_cpc_cassette::{Record, RecordKind};

/// Records cut from the input, each led by its kind and its length in
/// 16-byte steps. No checksum is involved, so mutations are not all rejected.
pub fn records(mut data: &[u8]) -> Vec<Record> {
    let mut records = Vec::new();
    while let [kind, steps, rest @ ..] = data {
        let length = (usize::from(*steps) * 16).min(rest.len());
        let (bytes, rest) = rest.split_at(length);
        let kind = if kind & 1 == 0 {
            RecordKind::Header
        } else {
            RecordKind::Data
        };
        records.push(Record::new(kind, bytes.to_vec()));
        data = rest;
    }
    records
}
