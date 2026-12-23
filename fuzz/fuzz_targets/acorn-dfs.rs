#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_acorn_dfs as dfs;
    if let Ok(side) = tap!(dfs::Side::read(data)) {
        for file in &side.files {
            probe!(file.full_name());
        }
    }
    for side in tap!(dfs::split_sides(data)) {
        probe!(dfs::Side::read(&side));
    }
});
