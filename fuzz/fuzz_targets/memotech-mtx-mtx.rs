#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_memotech_mtx_mtx as mtx;
    probe!(mtx::TapeImage::parse(data));
    probe!(mtx::RunProgram::parse(data));
});
