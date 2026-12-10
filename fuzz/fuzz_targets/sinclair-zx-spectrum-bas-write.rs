#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_bas as bas;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

const WORDS: &[&str] = &[
    "PRINT", "print", "GOTO", "GO TO", "FOR", "TO", "STEP", "NEXT", "IF", "THEN", "REM", "DATA",
    "LET", "POKE", "PEEK(", "READ", "RESTORE", "RUN", "LIST", "AND", "OR", "NOT", "<=", ">=", "<>",
    "CHR$", "STR$(", "ABS", "INT(", "SIN", "RND", "USR", "GOSUB", "RETURN", "ON", "DIM", "A", "B1",
    "A$", "\"hi\"", "\"\"", "\"a:b\"", ":", ";", ",", "(", ")", "+", "-", "*", "/", "^", "=", "0",
    "1", "255", "65535", "1E5", "3.14", ".5", "1.", "&", "#", " ", "  ", "\t", "@", "~", "\\", "{",
    "[", "|",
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
                1 => 63999,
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
    let Ok(program) = tap!(bas::tokenise_listing(&source)) else {
        return;
    };
    let Ok(lines) = tap!(bas::list(&program.bytes)) else {
        panic!("the crate tokenised a program its own lister cannot read");
    };
    // Documented (Spectrum LIST prints the number in four columns with no separator): a line whose body starts with a digit (not a statement the ROM would accept, but the
    // tokeniser does not validate) lists as its number run into the body, e.g. `  200 GO TO 05`
    // for line 20 with body `0 GO TO 05`, so the number cannot be told from the body. Such a
    // listing cannot be typed back in, and is left out of the round trip.
    if lines.iter().any(|l| {
        l.get(4..)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    }) {
        return;
    }
    // Documented (LIST behaviour of the machine): what LIST shows must tokenise again, and listing that result must show the same text.
    // The bytes themselves need not match: the tokeniser can read the same text differently
    // from the source it was listed from (on the C64, `?#` is PRINT then `#`, which LIST shows
    // as `PRINT#`, and typing that back in gives the single token PRINT#, as on the machine).
    let listing = lines.join("\n");
    match bas::tokenise_listing(&listing) {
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
