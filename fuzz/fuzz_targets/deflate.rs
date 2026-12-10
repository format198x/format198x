#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_deflate::{self as d, Options, gzip, zlib};
    let limited = Options::DEFAULT.max_output(1 << 24);
    let trailing = limited.allow_trailing(true);
    probe!(d::adler32(data));
    probe!(d::crc32(data));

    probe!(d::inflate(data));
    probe!(d::inflate_with(data, &limited));
    probe!(d::inflate_with(data, &trailing));
    probe!(d::inflate_prefix(data, 1 << 20));

    probe!(zlib::decode(data));
    probe!(zlib::decode_with(data, &limited));
    probe!(zlib::decode_with(data, &trailing));

    probe!(gzip::is_gzip(data));
    probe!(gzip::decode(data));
    probe!(gzip::decode_with(data, &limited));
    probe!(gzip::decode_with(data, &trailing));
    probe!(gzip::decode_members(data, &limited));
    probe!(gzip::decode_members(data, &trailing));
});
