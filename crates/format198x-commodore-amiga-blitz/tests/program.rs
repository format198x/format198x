//! Lines, tokens and listings of made-up programs.

use format198x_commodore_amiga_blitz::{Command, LineEnd, Program, TokenKind, Version};

const VERSION: Version = Version::BlitzBasic2_10;

fn list(bytes: &[u8]) -> Vec<Vec<u8>> {
    let lines = Program::new(bytes).lines();
    lines.map(|line| line.list(VERSION).to_bytes()).collect()
}

#[test]
fn an_empty_file_has_no_lines() {
    assert_eq!(Program::new(b"").lines().count(), 0);
}

#[test]
fn a_line_ends_at_a_zero_a_newline_or_the_end_of_the_file() {
    let bytes = b"a=1\0\0b=2\nc=3";
    let program = Program::new(bytes);
    assert_eq!(program.bytes(), bytes);
    let lines: Vec<_> = program.lines().collect();
    let found: Vec<_> = lines
        .iter()
        .map(|l| (l.offset(), l.bytes(), l.end()))
        .collect();
    let expected: [(usize, &[u8], LineEnd); 4] = [
        (0, b"a=1", LineEnd::Zero),
        (4, b"", LineEnd::Zero),
        (5, b"b=2", LineEnd::Newline),
        (9, b"c=3", LineEnd::EndOfFile),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_second_byte_of_a_command_does_not_end_a_line() {
    // `MouseWait` is $800A, and $0A is also a newline.
    let program = Program::new(b"\x80\x0A\0\x90\0;\0");
    let lines: Vec<_> = program.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].list(VERSION).to_bytes(), b"MouseWait");
    assert_eq!(lines[1].bytes(), b"\x90\0;");
}

#[test]
fn tokens_say_where_they_are() {
    let program = Program::new(b"x\0 \x80\x0B y \x80\x21\0");
    let line = program.lines().nth(1).expect("a second line");
    let found: Vec<_> = line
        .tokens()
        .map(|t| (t.range(), t.bytes(), t.kind()))
        .collect();
    let expected: [(_, &[u8], _); 4] = [
        (2..3, b" ", TokenKind::Text),
        (3..5, b"\x80\x0B", TokenKind::Command(0x800B)),
        (5..8, b" y ", TokenKind::Text),
        (8..10, b"\x80\x21", TokenKind::Command(0x8021)),
    ];
    assert_eq!(found, expected);
    assert_eq!(line.tokens().next().expect("a token").offset(), 2);
}

#[test]
fn a_command_without_a_name_shows_its_number() {
    let program = Program::new(b"a=\x9B\x01{1}\0");
    let listing = program.lines().next().expect("a line").list(VERSION);
    assert!(!listing.is_complete());
    assert_eq!(listing.to_bytes(), b"a=?$9B01?{1}");
    let unnamed: Vec<_> = listing.pieces().iter().filter(|p| !p.is_named()).collect();
    assert_eq!(unnamed.len(), 1);
    assert_eq!(unnamed[0].source(), &(2..4));
}

#[test]
fn a_command_cut_short_is_kept() {
    let line = Program::new(b"a\x80").lines().next().expect("a line");
    let kinds: Vec<_> = line.tokens().map(|token| token.kind()).collect();
    assert_eq!(kinds, [TokenKind::Text, TokenKind::CutShort(0x80)]);
    assert_eq!(line.end(), LineEnd::EndOfFile);
    assert_eq!(line.list(VERSION).to_bytes(), b"a?$80?");
    assert!(!line.list(VERSION).is_complete());
}

#[test]
fn plain_text_is_a_program_without_commands() {
    let bytes = b"NPrint 1\nEnd\n";
    assert_eq!(list(bytes), [b"NPrint 1".to_vec(), b"End".to_vec()]);
}

#[test]
fn control_characters_are_text() {
    assert_eq!(list(b"\ta\x1B\r\0"), [b"\ta\x1B\r"]);
}

#[test]
fn the_table_is_in_order_and_every_name_is_plain() {
    let commands = VERSION.commands();
    assert_eq!(commands.len(), 1821);
    assert!(commands.is_sorted_by(|a, b| a.number() < b.number()));
    for command in commands {
        assert!(command.number() > 0x8000);
        assert!(!command.name().is_empty());
        assert!(command.name().bytes().all(|b| b.is_ascii_graphic()));
        assert_eq!(VERSION.command(command.number()), Some(command));
        for form in command.forms() {
            assert!(form.repeats().is_none_or(|r| r.end <= form.values().len()));
        }
    }
    assert_eq!(VERSION.command(0x9B01), None);
}

#[test]
fn a_command_has_the_types_of_its_values() {
    let named = |name| {
        let found = VERSION.commands().iter().find(|c| c.name() == name);
        found.unwrap_or_else(|| panic!("no {name}"))
    };
    let print = named("NPrint");
    assert_eq!(print.kind(), Command::STATEMENT);
    assert!(print.forms().iter().any(|form| form.repeats().is_some()));
    let text = named("Str$");
    assert_eq!((text.kind(), text.gives()), (Command::FUNCTION, 7));
    let delay = named("Delay_");
    assert_eq!(delay.kind(), Command::FUNCTION | Command::SYSTEM);
    assert_eq!(delay.forms()[0].values(), [3]);
    assert_eq!(delay.forms()[0].repeats(), None);
    let own = named("If");
    assert_eq!((own.kind(), own.forms().len()), (0, 0));
    assert!(named("BitMap").kind() & Command::OBJECT != 0);
}
