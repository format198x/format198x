#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_microsoft_msx_bas as bas;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

const WORDS: &[&str] = &[
    "PRINT",
    "?",
    "GOTO",
    "GO TO",
    "GOSUB",
    "THEN",
    "ELSE",
    "TOTAL",
    "FN",
    "ON ERROR GOTO 0",
    "REM",
    "'",
    "DATA",
    "DEFINT",
    "RESTORE",
    "ERL",
    "LEFT$",
    "LEFTY",
    "CALL",
    "_",
    "_FORMAT(",
    "&",
    "&HFF",
    "&O17",
    "&B101",
    "& H",
    "&HFFFFF",
    "A",
    "a%",
    "B$",
    "£",
    "é",
    "♥",
    "\"hi\"",
    "\"",
    "\"a:♥\"",
    ":",
    ",",
    "(",
    ")",
    "+",
    "-",
    "=",
    "<",
    "!",
    "#",
    "%",
    "0",
    "10",
    "32767",
    "32768",
    "65529",
    "65530",
    "1E5",
    "1D-5",
    "1E62",
    "1E63",
    "1E-65",
    "3.14",
    ".5",
    "1.",
    "9.999995!",
    "1234567.89",
    "99999999999999.9",
    "1 2",
    "1 . 5 E 3",
    " ",
    "  ",
    "\t",
    "@",
];

fuzz_target!(|data: &[u8]| check(data));

fn check(data: &[u8]) {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    let mut u = Unstructured::new(rest);
    let mut source = String::new();
    if reparse {
        // Whatever text arrives, line by line.
        let Ok(text) = std::str::from_utf8(rest) else {
            return;
        };
        source.push_str(text);
    } else {
        for _ in 0..args::len(&mut u, 8) {
            let number = match args::len(&mut u, 12) {
                0 => args::num::<u16>(&mut u),
                1 => 65529,
                2 => 9999,
                _ => 10 * (1 + args::len(&mut u, 50)) as u16,
            };
            source.push_str(&number.to_string());
            source.push(' ');
            for _ in 0..args::len(&mut u, 10) {
                source.push_str(WORDS[args::len(&mut u, WORDS.len() - 1)]);
                if args::flag(&mut u) {
                    source.push(' ');
                }
            }
            source.push('\n');
        }
    }
    let Ok(program) = tap!(bas::tokenise(&source)) else {
        return;
    };
    let lines = bas::list(&program.bytes).expect("a tokenised program lists");
    let source: Vec<&str> = source.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), source.len());
    // The pieces of a line are the line: nothing lost, repeated or moved.
    for line in source {
        let lexed = bas::lex_line(line).expect("it tokenised");
        let mut at = lexed.body_column;
        for piece in &lexed.pieces {
            assert_eq!(at, lexed.body_column + piece.column);
            assert!(line[at..].starts_with(&piece.text));
            at += piece.text.len();
        }
        assert_eq!(at, line.trim_end().len());
    }
}
