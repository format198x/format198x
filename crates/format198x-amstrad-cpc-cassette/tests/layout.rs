//! What is refused, and the edges of what is accepted.

use format198x_amstrad_cpc_cassette::{
    BLOCK_LENGTH, CassetteFile, Error, FileType, Header, Record, RecordKind, Speed,
};

fn file(length: usize) -> CassetteFile {
    CassetteFile {
        name: b"GAME".to_vec(),
        file_type: FileType::BINARY,
        load_address: 0,
        entry_address: 0,
        data: (0..length).map(|i| (i % 253) as u8).collect(),
    }
}

#[test]
fn files_read_back_at_every_block_edge() {
    for (length, blocks) in [
        (1, 1),
        (255, 1),
        (256, 1),
        (257, 1),
        (BLOCK_LENGTH, 1),
        (BLOCK_LENGTH + 1, 2),
        (65535, 32),
    ] {
        let file = file(length);
        let records = file.to_records().unwrap();
        assert_eq!(records.len(), blocks * 2, "{length}");
        let read: Vec<_> = records
            .iter()
            .map(|r| Record::decode(&r.encode()).unwrap())
            .collect();
        assert_eq!(CassetteFile::read_all(&read), Ok(vec![file]), "{length}");
    }
}

#[test]
fn files_the_firmware_could_not_hold_are_refused() {
    assert_eq!(file(0).to_records(), Err(Error::Empty));
    assert_eq!(file(65536).to_records(), Err(Error::TooLong(65536)));
    let mut high = file(2);
    high.load_address = 0xfffe;
    assert!(high.to_records().is_ok());
    high.load_address = 0xffff;
    assert_eq!(high.to_records(), Err(Error::TooLong(2)));
    for (name, ok) in [
        (&b""[..], true),
        (b"SIXTEEN LETTERS!", true),
        (b"SEVENTEEN LETTERS", false),
        (b"A\0B", false),
    ] {
        let mut named = file(1);
        named.name = name.to_vec();
        assert_eq!(named.to_records().is_ok(), ok, "{}", name.escape_ascii());
    }
}

#[test]
fn records_that_are_not_whole_are_refused() {
    let tape = file(1).to_records().unwrap()[1].encode();
    assert_eq!(Record::decode(&[]), Err(Error::TooShort(0)));
    assert_eq!(Record::decode(&tape[..258]), Err(Error::TooShort(258)));
    assert!(Record::decode(&tape[..259]).is_ok(), "no trailer is needed");
    assert_eq!(
        Record::decode(&[&[0x55], &tape[1..]].concat()),
        Err(Error::UnknownSync(0x55))
    );
}

#[test]
fn an_empty_record_still_has_a_segment() {
    let tape = Record::new(RecordKind::Data, Vec::new()).encode();
    assert_eq!(Record::decode(&tape).unwrap().data, [0; 256]);
}

#[test]
fn blocks_out_of_order_are_refused() {
    let records = file(5000).to_records().unwrap();
    let read = CassetteFile::read_all;
    assert_eq!(read(&records[1..]), Err(Error::NotAHeader));
    assert_eq!(read(&records[..1]), Err(Error::MissingData { block: 1 }));
    assert_eq!(read(&records[..2]), Err(Error::Unfinished));
    assert_eq!(
        read(&records[2..]),
        Err(Error::WrongBlock {
            found: 2,
            expected: 1
        })
    );
    let skipped = [&records[..2], &records[4..]].concat();
    assert_eq!(
        read(&skipped),
        Err(Error::WrongBlock {
            found: 3,
            expected: 2
        })
    );
    let mut header = Header::from_record(&Record::decode(&records[4].encode()).unwrap()).unwrap();
    header.data_length = 5000;
    let mut short = records.clone();
    short[4] = Record::decode(&header.to_record().encode()).unwrap();
    assert!(matches!(
        read(&short),
        Err(Error::ShortData { block: 3, .. })
    ));
}

#[test]
fn a_header_keeps_the_bytes_programs_may_use() {
    let mut header = Header::from_record(&file(1).to_records().unwrap()[0]).unwrap();
    header.user = std::array::from_fn(|i| i as u8);
    let read = Record::decode(&header.to_record().encode()).unwrap();
    assert_eq!(Header::from_record(&read), Ok(header));
}

#[test]
fn bits_last_a_third_or_two_thirds_of_a_cycle() {
    assert_eq!(Speed::Baud1000.half_zero_ns(), 333_333);
    assert_eq!(Speed::Baud2000.half_zero_ns(), 166_666);
}
