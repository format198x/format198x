#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_amstrad_cpc_bas as bas;
    for basic in [bas::Basic::V1_0, bas::Basic::V1_1] {
        probe!(bas::list(basic, data));
        probe!(bas::list_line(basic, 10, data));
        if let Ok(source) = tap!(std::str::from_utf8(data)) {
            probe!(bas::listed_form(basic, source));
            probe!(bas::tokenise(basic, source));
            probe!(bas::lex_line(basic, source));
        }
    }
});
