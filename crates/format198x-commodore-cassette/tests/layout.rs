//! What this crate writes, what it refuses, and what damage does.

use format198x_commodore_cassette::{
    Block, Copy, Error, HEADER_LEADER, HEADER_LENGTH, NAME_LENGTH, PROGRAM_LEADER, Program,
    ProgramKind, Timing,
};

const T: Timing = Timing::C64_PAL;

fn program(name: &[u8], load_address: u16, data: &[u8]) -> Program {
    Program {
        kind: ProgramKind::Fixed,
        name: name.to_vec(),
        load_address,
        data: data.to_vec(),
    }
}

fn pulses(program: &Program) -> Vec<u32> {
    program.to_pulses(&T).expect("writes")
}

#[test]
fn programs_read_back_in_order() {
    let all: Vec<u8> = (0..=255).collect();
    let mut second = program(b"", 0xc000, &all);
    second.kind = ProgramKind::Relocatable;
    let programs = [program(&[b'A'; NAME_LENGTH], 0x0801, &[7]), second];
    let tape: Vec<u32> = programs.iter().flat_map(pulses).collect();
    assert_eq!(Program::read_all(&tape), programs.map(Ok));
}

#[test]
fn a_tape_can_run_fast_or_slow() {
    let game = program(b"GAME", 0x1000, &[1, 2, 3]);
    for percent in [80, 100, 125] {
        let tape: Vec<u32> = pulses(&game).iter().map(|p| p * percent / 100).collect();
        assert_eq!(Program::read_all(&tape), [Ok(game.clone())], "{percent}%");
    }
}

#[test]
fn one_good_copy_is_enough() {
    let game = program(b"GAME", 0x1000, &[0x55; 40]);
    let good = pulses(&game);
    let header = HEADER_LEADER + (9 + HEADER_LENGTH + 1) * 20;
    let data = header * 2 - HEADER_LEADER + 2 + 79 + 1 + PROGRAM_LEADER + 9 * 20;
    // A long pulse where a bit belongs, in the program's first byte.
    let mut tape = good.clone();
    tape[data + 2] = T.long;
    let blocks = Block::read_all(&tape);
    assert_eq!(blocks.len(), 4);
    let state: Vec<_> = blocks.iter().map(|b| (b.copy, b.intact)).collect();
    assert_eq!(state[2], (Copy::First, false));
    assert_eq!(state[3], (Copy::Second, true));
    assert_eq!(Program::read_all(&tape), [Ok(game)]);
    // The same in the second copy too.
    tape[data + 2 + 41 * 20 + 2 + 79 + 9 * 20] = T.long;
    assert_eq!(Program::read_all(&tape), [Err(Error::Damaged { block: 1 })]);
}

#[test]
fn swapped_bits_are_caught() {
    let game = program(b"G", 0x1000, &[0x0f]);
    let good = pulses(&game);
    let first = HEADER_LEADER;
    // Swap each bit's two pulses in turn, in the first copy of the header.
    for bit in (first + 9 * 20..first + 40 * 20).filter(|i| (i - first) % 20 >= 2) {
        if (bit - first).is_multiple_of(2) {
            let mut tape = good.clone();
            tape.swap(bit, bit + 1);
            assert!(!Block::read_all(&tape)[0].intact, "pulse {bit}");
        }
    }
}

#[test]
fn a_tape_that_stops_short_says_so() {
    let game = program(b"GAME", 0x1000, &[1, 2, 3]);
    let tape = pulses(&game);
    let gap = tape.iter().position(|p| *p == T.gap).expect("a gap");
    let name = b"GAME".to_vec();
    assert_eq!(
        Program::read_all(&tape[..=gap]),
        [Err(Error::MissingProgram { name })]
    );
    let longer = pulses(&program(b"X", 0x1000, &[1, 2, 3, 4]));
    let mixed = [&tape[..=gap], &longer[gap + 1..], &tape].concat();
    let wrong = Error::WrongLength {
        expected: 3,
        found: 4,
    };
    let programs = Program::read_all(&mixed);
    assert_eq!(programs, [Err(wrong), Ok(game)], "the next one still reads");
    assert_eq!(Program::read_all(&[]), []);
}

#[test]
fn refuses_what_would_not_read_back() {
    let fails = |p: Program| p.to_pulses(&T).unwrap_err();
    assert_eq!(fails(program(b"G", 0x1000, &[])), Error::Empty);
    assert_eq!(
        fails(program(b"G ", 0, &[1])),
        Error::BadName(b"G ".to_vec())
    );
    let long = [b'A'; NAME_LENGTH + 1];
    assert_eq!(
        fails(program(&long, 0, &[1])),
        Error::BadName(long.to_vec())
    );
    assert_eq!(fails(program(b"G", 0xffff, &[1])), Error::TooLong(1));
    assert!(program(b"G", 0xfffe, &[1]).to_pulses(&T).is_ok());
}
