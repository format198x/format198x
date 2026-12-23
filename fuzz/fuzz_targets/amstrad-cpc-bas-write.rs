#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_amstrad_cpc_bas as bas;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

const WORDS: &[&str] = &[
    "PRINT",
    "?",
    "GOTO",
    "GO  TO",
    "GOSUB",
    "THEN",
    "ELSE",
    "TIME",
    "TOTAL",
    "FN",
    "FNx",
    "ON ERROR GOTO 0",
    "ON BREAK",
    "REM",
    "'",
    "DATA",
    "DEFINT",
    "DEF",
    "END",
    "RESTORE",
    "ERL",
    "FRAME",
    "FILL",
    "COPYCHR$",
    "LEFT$",
    "LEFTY",
    "|",
    "|DIR",
    "|a.b",
    "&",
    "&FF",
    "&H",
    "&X101",
    "&X",
    "&FFFFF",
    "A",
    "a%",
    "B$",
    "b!",
    "x.y",
    "£",
    "\"hi\"",
    "\"",
    "\"a:b\"",
    ":",
    ";",
    ",",
    "(",
    ")",
    "+",
    "-",
    "/",
    "\\",
    "^",
    "=",
    "<",
    ">",
    "=<",
    "< =",
    "> =",
    "!",
    "0",
    "10",
    "32767",
    "32768",
    "65535",
    "65536",
    "1E5",
    "1E38",
    "1E39",
    "1E-38",
    "1E-99",
    "3.14",
    ".5",
    "1.",
    "0.000001",
    "999999999.5",
    "1 2",
    "1 . 5 E 3",
    "#",
    " ",
    "  ",
    "\t",
    "@",
    "~",
    "{",
    "[",
];

fuzz_target!(|data: &[u8]| {
    for basic in [bas::Basic::V1_0, bas::Basic::V1_1] {
        check(basic, data);
    }
});

fn check(basic: bas::Basic, data: &[u8]) {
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
                1 => 65535,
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
    let Ok(program) = tap!(bas::tokenise(basic, &source)) else {
        return;
    };
    let lines = bas::list(basic, &program.bytes).expect("a tokenised program lists");
    let source: Vec<&str> = source.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), source.len());
    // The pieces of a line are the line: nothing lost, repeated or moved. What LIST shows
    // need not tokenise to the same program, here or on the machine: `..5` lists as `.0.5`,
    // which is two other numbers.
    for line in source {
        let lexed = bas::lex_line(basic, line).expect("it tokenised");
        let mut at = lexed.body_column;
        for piece in &lexed.pieces {
            assert_eq!(at, lexed.body_column + piece.column);
            assert!(line[at..].starts_with(&piece.text));
            at += piece.text.len();
        }
        assert_eq!(at, line.trim_end().len());
    }
}
