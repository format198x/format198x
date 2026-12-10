#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_c64_t64 as t64;
    if let Ok(program) = tap!(t64::extract_first_program(data)) {
        probe!(program.prg_bytes());
    }
    if let Ok(programs) = tap!(t64::extract_programs(data)) {
        for program in &programs {
            probe!(program.prg_bytes());
        }
    }
});
