#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_acorn_uef::{Uef, cassette::CassetteFile, deflate, is_gzipped};
    probe!(is_gzipped(data));
    let limited = deflate::Options::DEFAULT.max_output(1 << 24);
    for parsed in [
        Uef::parse(data),
        Uef::parse_with(data, &limited),
        Uef::parse_uncompressed(data),
    ] {
        if let Ok(uef) = tap!(parsed) {
            for chunk in &uef.chunks {
                probe!(chunk.tape());
            }
            probe!(CassetteFile::read_all(&uef.chunks));
        }
    }
});
