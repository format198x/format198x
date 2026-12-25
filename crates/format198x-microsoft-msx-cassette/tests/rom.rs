//! Tapes a Toshiba HX-10's ROM saved in MAME 0.289, on 25 December 2026. Each
//! recording was decoded from its waves, and stored here as a `.cas` image.

use format198x_microsoft_msx_cassette::{CassetteFile, Contents, Leader, read_cas, write_cas};

fn check(image: &[u8], file: &CassetteFile) {
    let records = read_cas(image).expect("a .cas image");
    assert_eq!(CassetteFile::read_all(&records), [Ok(file.clone())]);
    // The crate writes the same bytes the ROM did.
    let written = write_cas(&file.to_records().expect("writes"));
    assert_eq!(written.as_deref(), Ok(image));
    assert_eq!(records[0].leader, Leader::Long);
    assert!(records[1..].iter().all(|r| r.leader == Leader::Short));
}

/// `BSAVE"CAS:ORACLE",&HC000,&HC2BB,&HC003`
#[test]
fn machine_code() {
    let file = CassetteFile {
        name: b"ORACLE".to_vec(),
        contents: Contents::Binary {
            load_address: 0xc000,
            entry_address: 0xc003,
            data: (0..700u16).map(|i| (i * 7 % 251) as u8).collect(),
        },
    };
    check(include_bytes!("fixtures/binary.cas"), &file);
}

/// `10 PRINT "HELLO"` and `20 GOTO 10`, saved with `CSAVE"HELLO"`.
#[test]
fn a_basic_program() {
    let program = b"\x0f\x80\x0a\0\x91 \"HELLO\"\0\x19\x80\x14\0\x89 \x0e\x0a\0\0\0\0";
    let file = CassetteFile {
        name: b"HELLO".to_vec(),
        contents: Contents::Program(program.to_vec()),
    };
    check(include_bytes!("fixtures/program.cas"), &file);
}

/// Two records of text, saved with `SAVE"CAS:HELLO"`.
#[test]
fn text() {
    let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".repeat(3);
    let text =
        format!("10 REM {letters}\r\n20 REM {letters}\r\n30 REM {letters}\r\n40 GOTO 10\r\n");
    let file = CassetteFile {
        name: b"HELLO".to_vec(),
        contents: Contents::Text(text.into_bytes()),
    };
    check(include_bytes!("fixtures/text.cas"), &file);
}
