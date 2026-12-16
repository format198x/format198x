#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_acorn_bbc_micro_bas as bas;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

const WORDS: &[&str] = &[
    "PRINT",
    "P.",
    "GOTO",
    "G.",
    "GOSUB",
    "THEN",
    "ELSE",
    "TIME",
    "TIMER",
    "HIMEM",
    "PROC",
    "FN",
    "PROCerror",
    "REPEAT",
    "UNTIL",
    "REM",
    "DATA",
    "DEF",
    "ENDPROC",
    "END",
    "RESTORE",
    "TRACE",
    "OSCLI",
    "WIDTH",
    "W.",
    "INSTR(",
    "LEFT$(",
    "GET",
    "GET$",
    "E.",
    "EN.",
    ".",
    "*",
    "*FX",
    "&",
    "&FF",
    "&G",
    "A",
    "a%",
    "B$",
    "_x",
    "£",
    "`",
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
    "^",
    "=",
    "?",
    "!",
    "0",
    "10",
    "32767",
    "32768",
    "65535",
    "1E5",
    "3.14",
    ".5",
    "1.",
    "#",
    " ",
    "  ",
    "\t",
    "@",
    "~",
    "\\",
    "{",
    "[",
    "|",
];

fuzz_target!(|data: &[u8]| {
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
                1 => 32767,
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
    let Ok(lines) = tap!(bas::list(&program.bytes)) else {
        panic!("the crate tokenised a program its own lister cannot read");
    };
    // Documented (LIST behaviour of the machine): what LIST shows must tokenise again, and listing that result must show the same text.
    // The bytes need not match: `LEFT.` is stored as the token LEFT$(, for instance, while
    // what matters is that the listed text means the same program every time.
    let listing = lines.join("\n");
    match bas::tokenise(&listing) {
        Ok(again) => {
            let relisted = bas::list(&again.bytes).expect("a tokenised program lists");
            assert_eq!(
                relisted, lines,
                "listing is not stable\nlisting: {listing:?}"
            );
        }
        Err(e) => panic!("LIST output does not tokenise: {e:?}\nlisting: {listing:?}"),
    }
});
