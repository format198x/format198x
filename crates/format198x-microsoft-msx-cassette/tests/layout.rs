use format198x_microsoft_msx_cassette::{
    CAS_SYNC, CassetteFile, Contents, Error, Leader, Record, Speed, read_cas, write_cas,
};

fn file(contents: Contents) -> CassetteFile {
    CassetteFile {
        name: b"A".to_vec(),
        contents,
    }
}

fn binary(load_address: u16, length: usize) -> CassetteFile {
    file(Contents::Binary {
        load_address,
        entry_address: load_address,
        data: vec![0x55; length],
    })
}

#[test]
fn text_always_has_an_end_mark() {
    // Text that fills its last record needs another for the mark.
    for (length, records) in [(0, 2), (255, 2), (256, 3), (257, 3)] {
        let text = file(Contents::Text(vec![b'x'; length]));
        let written = text.to_records().expect("writes");
        assert_eq!(written.len(), records, "{length} bytes");
        assert_eq!(CassetteFile::read_all(&written), [Ok(text)]);
    }
    let marked = file(Contents::Text(b"a\x1ab".to_vec()));
    assert_eq!(marked.to_records(), Err(Error::BadText));
}

#[test]
fn noise_after_a_name_is_ignored() {
    let good = binary(0x9000, 9);
    let mut records = good.to_records().expect("writes");
    records[0].data.extend([0xff, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(CassetteFile::read_all(&records), [Ok(good)]);
}

#[test]
fn text_that_looks_like_a_name_is_still_text() {
    let text = file(Contents::Text(vec![0xea; 300]));
    let records = text.to_records().expect("writes");
    assert_eq!(CassetteFile::read_all(&records), [Ok(text)]);
}

#[test]
fn zeros_inside_a_stored_number_do_not_end_a_program() {
    let mut line = vec![1, 0x80, 10, 0, b'A', 0xef];
    for number in [
        &[0x0b, 0, 0][..],
        &[0x0c, 0, 0],
        &[0x0d, 0, 0],
        &[0x0e, 0, 0],
        &[0x0f, 0],
        &[0x1c, 0, 0],
        &[0x1d, 0, 0, 0, 0],
        &[0x1f, 0, 0, 0, 0, 0, 0, 0, 0],
    ] {
        line.extend(number);
    }
    line.extend([0, 0, 0]);
    let program = file(Contents::Program(line));
    let records = program.to_records().expect("writes");
    assert_eq!(CassetteFile::read_all(&records), [Ok(program)]);
}

#[test]
fn a_number_mark_in_a_string_or_remark_is_only_a_character() {
    for text in [&b"\x91\"\x1f\""[..], b"\x8f\x1f", b"\x8f \"\x1f"] {
        let mut line = vec![1, 0x80, 10, 0];
        line.extend(text);
        line.extend([0, 0, 0]);
        let program = file(Contents::Program(line));
        let records = program.to_records().expect("writes");
        assert_eq!(CassetteFile::read_all(&records), [Ok(program)]);
    }
}

#[test]
fn an_unfinished_program_is_refused() {
    let program = file(Contents::Program(vec![1, 0x80, 10, 0, 0x91]));
    assert_eq!(program.to_records(), Err(Error::BadProgram));
}

#[test]
fn a_program_that_looks_like_a_name_is_refused() {
    let mut line = vec![0xd3; 10];
    line.extend([0, 0, 0]);
    let program = file(Contents::Program(line));
    assert_eq!(program.to_records(), Err(Error::BadProgram));
}

#[test]
fn machine_code_must_fit_in_memory() {
    assert!(binary(0xfff0, 16).to_records().is_ok());
    assert_eq!(binary(0xfff0, 17).to_records(), Err(Error::TooLong(17)));
    assert_eq!(binary(0x9000, 0).to_records(), Err(Error::Empty));
}

#[test]
fn names_are_six_bytes() {
    let mut long = binary(0x9000, 1);
    long.name = b"TOOLONG".to_vec();
    assert_eq!(long.to_records(), Err(Error::BadName(long.name.clone())));
}

#[test]
fn a_bad_file_does_not_hide_the_next() {
    let good = binary(0x9000, 9);
    let mut records = good.to_records().expect("writes");
    let mut tape = records.clone();
    tape[1].data.truncate(10);
    tape.append(&mut records);
    let short = Error::ShortBinary {
        expected: 9,
        found: 4,
    };
    assert_eq!(CassetteFile::read_all(&tape), [Err(short), Ok(good)]);
}

#[test]
fn records_of_no_file_are_passed_over() {
    let good = binary(0x9000, 9);
    let mut tape = vec![Record {
        leader: Leader::Short,
        data: vec![1, 2, 3],
    }];
    tape.extend(good.to_records().expect("writes"));
    assert_eq!(CassetteFile::read_all(&tape), [Ok(good)]);
}

#[test]
fn an_image_needs_a_sync_mark() {
    assert_eq!(read_cas(b"not a tape image"), Err(Error::NotACas));
    assert_eq!(read_cas(&[]), Err(Error::NotACas));
}

#[test]
fn data_that_looks_like_a_sync_mark_is_refused() {
    let record = |data: Vec<u8>| Record {
        leader: Leader::Short,
        data,
    };
    let mut data = vec![0; 8];
    data.extend(CAS_SYNC);
    assert_eq!(write_cas(&[record(data.clone())]), Err(Error::SyncInData));
    // Off its boundary it is only data.
    data.remove(0);
    let image = write_cas(&[record(data.clone())]).expect("writes");
    assert_eq!(read_cas(&image), Ok(vec![record(data)]));
}

#[test]
fn every_record_starts_at_a_multiple_of_eight() {
    let records = binary(0x9000, 3).to_records().expect("writes");
    let image = write_cas(&records).expect("writes");
    assert_eq!(image.len(), 8 + 16 + 8 + 9);
}

#[test]
fn a_long_leader_lasts_over_six_seconds_at_either_speed() {
    let ms =
        |s: Speed, l| u64::from(s.leader_waves(l)) * 2 * u64::from(s.half_wave_ns()) / 1_000_000;
    assert_eq!(ms(Speed::Baud1200, Leader::Long), 6399);
    assert_eq!(ms(Speed::Baud2400, Leader::Long), 6613);
}
