#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_hunk::Executable;
    if let Ok(exe) = tap!(Executable::parse(data)) {
        probe!(exe.header());
        let hunks = exe.hunks();
        probe!(hunks.len());
        let bases: Vec<u32> = (0..hunks.len() as u32)
            .map(|i| 0x1_0000 * (i + 1))
            .collect();
        probe!(exe.materialize(&bases, 1 << 24));
        probe!(exe.materialize(&bases[..bases.len().saturating_sub(1)], 1 << 24));
    }
});
