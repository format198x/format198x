# format198x-amstrad-cpc-cassette

Reads and writes the files an Amstrad CPC records on cassette, in the format of
its own firmware. No dependencies.

A file is split into blocks of up to 2 KB. Each block is two records: a header,
which says what the file is and where it loads, then the data. Every 256 bytes
carry a checksum, so damage is reported, not returned as data.

```rust
use format198x_amstrad_cpc_cassette::{CassetteFile, FileType, Record};

let file = CassetteFile {
    name: b"GAME".to_vec(),
    file_type: FileType::BINARY,
    load_address: 0x4000,
    entry_address: 0x4000,
    data: vec![0xc9; 3000],
};
let records = file.to_records()?;
assert_eq!(records.len(), 4); // two blocks, a header and data each

let bytes: Vec<Vec<u8>> = records.iter().map(Record::encode).collect();
let read: Vec<Record> = bytes.iter().map(|b| Record::decode(b)).collect::<Result<_, _>>()?;
assert_eq!(CassetteFile::read_all(&read)?, [file]);
# Ok::<(), format198x_amstrad_cpc_cassette::Error>(())
```

`Record::encode` gives the bytes from the sync byte to the end of the trailer.
Before them goes a leader of `LEADER_ONES` one bits and a single zero bit.
`Speed` gives the bit lengths, and `RECORD_GAP_MS` and `BLOCK_GAP_MS` the
silences. For a `.cdt` image, put each record in a turbo-speed block (`$11`)
with [`format198x-tzx`](https://crates.io/crates/format198x-tzx).

Many commercial tapes use their own loaders and formats after a first file like
these. Those are not read here.
