//! Records the CPC464 ROM itself saved, read by this crate and written back.

use format198x_amstrad_cpc_cassette::{CassetteFile, FileType, Header, Record, RecordKind};

const BINARY: [&[u8]; 4] = [
    include_bytes!("fixtures/rom-binary-1-header.record"),
    include_bytes!("fixtures/rom-binary-1-data.record"),
    include_bytes!("fixtures/rom-binary-2-header.record"),
    include_bytes!("fixtures/rom-binary-2-data.record"),
];
const BASIC: [&[u8]; 2] = [
    include_bytes!("fixtures/rom-basic-header.record"),
    include_bytes!("fixtures/rom-basic-data.record"),
];

fn decode(tape: &[&[u8]]) -> Vec<Record> {
    tape.iter()
        .map(|r| Record::decode(r).expect("the ROM's record reads"))
        .collect()
}

#[test]
fn reads_a_machine_code_file_and_writes_the_same_bytes() {
    let file = CassetteFile {
        name: b"ORACLE".to_vec(),
        file_type: FileType::BINARY,
        load_address: 0x4000,
        entry_address: 0x4003,
        data: (0..2500u32).map(|i| (i * 7 % 251) as u8).collect(),
    };
    assert_eq!(
        CassetteFile::read_all(&decode(&BINARY)),
        Ok(vec![file.clone()])
    );
    let written: Vec<_> = file
        .to_records()
        .unwrap()
        .iter()
        .map(Record::encode)
        .collect();
    assert_eq!(written, BINARY);
}

#[test]
fn reads_a_basic_program() {
    let records = decode(&BASIC);
    let header = Header::from_record(&records[0]).unwrap();
    assert!(header.first && header.last);
    assert_eq!(header.to_record().encode(), BASIC[0]);

    let files = CassetteFile::read_all(&records).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name, b"HELLO");
    assert_eq!(files[0].file_type, FileType::BASIC);
    assert_eq!(files[0].load_address, 0x0170, "where BASIC keeps a program");
    assert!(files[0].data.windows(7).any(|w| w == b"\"HELLO\""));
}

#[test]
fn two_files_on_one_tape_are_both_read() {
    let mut records = decode(&BASIC);
    records.extend(decode(&BINARY));
    let names: Vec<_> = CassetteFile::read_all(&records)
        .unwrap()
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, [&b"HELLO"[..], b"ORACLE"]);
}

#[test]
fn every_damaged_byte_is_caught() {
    let record = BINARY[3];
    for at in 1..=2 * 258 {
        let mut damaged = record.to_vec();
        damaged[at] ^= 0x10;
        assert!(Record::decode(&damaged).is_err(), "byte {at}");
    }
    assert_eq!(Record::decode(record).unwrap().kind, RecordKind::Data);
}
