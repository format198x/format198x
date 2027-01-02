//! The layout, and input that breaks it.

use format198x_mattel_aquarius_caq::{Error, Recording, read_caq, write_caq};

/// `10 CLS`.
const CLS: &[u8] = b"\x07\x39\x0a\0\x8c\0\0\0";

fn program(name: &[u8], data: &[u8]) -> Recording {
    Recording::Program {
        name: name.to_vec(),
        data: data.to_vec(),
    }
}

fn leader() -> Vec<u8> {
    let mut bytes = vec![0xff; 12];
    bytes.push(0);
    bytes
}

fn image(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

#[test]
fn a_program_has_two_leaders_and_a_padded_name() {
    let expected = image(&[&leader(), b"HI\0\0\0\0", &leader(), CLS, &[0; 15]]);
    let tape = [program(b"HI", CLS)];
    assert_eq!(write_caq(&tape).as_ref(), Ok(&expected));
    assert_eq!(read_caq(&expected).as_deref(), Ok(&tape[..]));
}

#[test]
fn an_array_has_one_leader() {
    let expected = image(&[&leader(), b"######", &[1, 0, 2], &[0; 15]]);
    let tape = [Recording::Array(vec![1, 0, 2])];
    assert_eq!(write_caq(&tape).as_ref(), Ok(&expected));
    assert_eq!(read_caq(&expected).as_deref(), Ok(&tape[..]));
}

#[test]
fn recordings_follow_one_another() {
    let tape = [
        program(b"", CLS),
        Recording::Array(vec![0xff; 40]),
        Recording::Array(vec![0; 40]),
        program(b"######", CLS),
        program(b"EMPTY", &[0, 0]),
    ];
    let image = write_caq(&tape).expect("writes");
    assert_eq!(read_caq(&image).as_deref(), Ok(&tape[..]));
}

#[test]
fn an_empty_tape_is_not_a_tape() {
    assert_eq!(write_caq(&[]), Ok(Vec::new()));
    assert_eq!(read_caq(&[]), Err(Error::NoLeader));
    assert_eq!(read_caq(&[0xff; 100]), Err(Error::NoLeader));
    assert_eq!(read_caq(b"RIFF....WAVEfmt "), Err(Error::NoLeader));
}

/// The ROM needs six bytes of a leader, and ends a program at ten zeros.
#[test]
fn shortened_leaders_and_tails_are_read() {
    let short = [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0];
    let image = image(&[b"\x12\xff\x34", &short, b"SHORT\0", &short, CLS, &[0; 7]]);
    assert_eq!(read_caq(&image), Ok(vec![program(b"SHORT", CLS)]));
    assert_eq!(
        read_caq(&image[..image.len() - 1]),
        Err(Error::UnfinishedProgram(b"SHORT".to_vec()))
    );
}

#[test]
fn a_tape_cut_short_is_refused_or_loses_only_its_end() {
    let whole = write_caq(&[program(b"CUT", CLS)]).expect("writes");
    for length in 0..whole.len() {
        let expected = match length {
            0..13 => Err(Error::NoLeader),
            13..19 => Err(Error::ShortName),
            19..47 => Err(Error::UnfinishedProgram(b"CUT".to_vec())),
            _ => Ok(vec![program(b"CUT", CLS)]),
        };
        assert_eq!(read_caq(&whole[..length]), expected, "{length} bytes");
    }
}

#[test]
fn a_name_must_fit() {
    for name in [&b"TOOLONG"[..], b"NUL\0"] {
        assert_eq!(
            write_caq(&[program(name, CLS)]),
            Err(Error::BadName(name.to_vec()))
        );
    }
}

#[test]
fn a_program_must_end_where_the_rom_stops() {
    let early = image(&[b"\x07\x39\x0a\0", &[0; 10], b"\x8c\0\0\0"]);
    for data in [&b""[..], b"\0", b"\x07\x39\x0a\0\x8c\0\0", &early] {
        assert_eq!(write_caq(&[program(b"", data)]), Err(Error::BadProgram));
    }
}

/// Bytes in an array that would read as a recording of their own.
#[test]
fn what_would_read_back_differently_is_refused() {
    let inside = image(&[&[0; 15], &leader(), b"######", b"more"]);
    assert_eq!(
        write_caq(&[program(b"", CLS), Recording::Array(inside)]),
        Err(Error::Ambiguous(1))
    );
    // After an array's mark, a leader makes it a program with that name.
    let leads = Recording::Array(image(&[&leader(), CLS]));
    assert_eq!(write_caq(&[leads]), Err(Error::Ambiguous(0)));
}

#[test]
fn errors_say_what_is_wrong() {
    assert_eq!(
        Error::UnfinishedProgram(b"A\x01".to_vec()).to_string(),
        "the tape ends before the program \"A\\x01\" does"
    );
    assert_eq!(
        Error::BadName(b"TOOLONG".to_vec()).to_string(),
        "\"TOOLONG\" can't be a name; it can be 6 bytes, and can't end in a zero"
    );
}
