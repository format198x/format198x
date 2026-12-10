#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_bas as bas;
    probe!(bas::list(data));
    let n = u16::from(data.first().copied().unwrap_or(0)) << 8
        | u16::from(data.get(1).copied().unwrap_or(0));
    probe!(bas::list_line(n, data.get(2..).unwrap_or(&[])));

    let text = String::from_utf8_lossy(data);
    probe!(bas::lex_line(&text));
    probe!(bas::listed_form(&text));
    probe!(bas::tokenise_listing(&text));
    probe!(bas::tokenise(&text));
    probe!(bas::parse(&text));
});
