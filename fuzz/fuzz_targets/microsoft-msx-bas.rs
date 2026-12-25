#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_microsoft_msx_bas as bas;
    probe!(bas::list(data));
    probe!(bas::list_line(10, data));
    if let Ok(source) = tap!(std::str::from_utf8(data)) {
        probe!(bas::listed_form(source));
        probe!(bas::tokenise(source));
        probe!(bas::lex_line(source));
    }
});
