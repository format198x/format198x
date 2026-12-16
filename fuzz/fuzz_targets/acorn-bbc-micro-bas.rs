#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_acorn_bbc_micro_bas as bas;
    probe!(bas::list(data));
    let n = u16::from(data.first().copied().unwrap_or(0)) << 8
        | u16::from(data.get(1).copied().unwrap_or(0));
    probe!(bas::list_line(n, data.get(2..).unwrap_or(&[])));
    if let Ok(source) = tap!(std::str::from_utf8(data)) {
        probe!(bas::listed_form(source));
        probe!(bas::tokenise(source));
        probe!(bas::lex_line(source));
    }
});
