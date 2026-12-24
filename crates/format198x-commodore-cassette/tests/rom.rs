//! Against programs that stock C64 and VIC-20 ROMs saved to tape in MAME.
//!
//! `fixtures/hello.tap` is a C64's, and `fixtures/vic-20-hello.tap` an
//! unexpanded European VIC-20's. Each is `SAVE"HELLO",1,0` of
//!
//! ```text
//! 10 PRINT "HELLO"
//! 20 GOTO 10
//! ```
//!
//! from its first pulse to the gap after the program, each pulse rounded to
//! the 8 cycles a `.tap` byte counts in.

use format198x_commodore_cassette::{Block, Program, ProgramKind, Timing};

/// The pulses in a version 1 `.tap`.
fn tap(bytes: &[u8]) -> Vec<u32> {
    let mut pulses = Vec::new();
    let mut rest = &bytes[20..];
    while let Some((&byte, after)) = rest.split_first() {
        rest = after;
        pulses.push(if byte == 0 {
            let long = u32::from_le_bytes([rest[0], rest[1], rest[2], 0]);
            rest = &rest[3..];
            long
        } else {
            u32::from(byte) * 8
        });
    }
    pulses
}

fn hello() -> Vec<u32> {
    tap(include_bytes!("fixtures/hello.tap"))
}

fn vic_20_hello() -> Vec<u32> {
    tap(include_bytes!("fixtures/vic-20-hello.tap"))
}

#[test]
fn reads_what_the_rom_wrote() {
    let blocks = Block::read_all(&hello());
    assert_eq!(blocks.len(), 4, "two copies each of a header and a program");
    assert!(blocks.iter().all(|b| b.intact));
    let programs = Program::read_all(&hello());
    let [Ok(program)] = programs.as_slice() else {
        panic!("{programs:?}");
    };
    assert_eq!(program.kind, ProgramKind::Relocatable);
    assert_eq!(program.name, b"HELLO");
    assert_eq!(program.load_address, 0x0801);
    assert_eq!(
        program.data,
        b"\x0f\x08\x0a\x00\x99 \"HELLO\"\0\x18\x08\x14\x00\x89 10\0\0\0"
    );
}

#[test]
fn reads_what_a_vic_20_wrote() {
    let blocks = Block::read_all(&vic_20_hello());
    assert_eq!(blocks.len(), 4);
    assert!(blocks.iter().all(|b| b.intact));
    let programs = Program::read_all(&vic_20_hello());
    let [Ok(program)] = programs.as_slice() else {
        panic!("{programs:?}");
    };
    assert_eq!(program.kind, ProgramKind::Relocatable);
    assert_eq!(program.name, b"HELLO");
    assert_eq!(program.load_address, 0x1001);
    assert_eq!(
        program.data,
        b"\x0f\x10\x0a\x00\x99 \"HELLO\"\0\x18\x10\x14\x00\x89 10\0\0\0"
    );
}

#[test]
fn writes_the_same_pulses_in_the_same_order() {
    for (rom, timing) in [(hello(), Timing::C64_PAL), (vic_20_hello(), Timing::VIC_20)] {
        let program = Program::read_all(&rom).remove(0).expect("reads");
        let ours = program.to_pulses(&timing).expect("writes");
        assert_eq!(ours.len(), rom.len());
        for (at, (ours, rom)) in ours.iter().zip(&rom).enumerate() {
            // The ROMs' pulses vary by up to 40 cycles, and the three lengths
            // are over 150 apart.
            assert!(ours.abs_diff(*rom) <= 40, "pulse {at}: {ours}, not {rom}");
        }
    }
}
