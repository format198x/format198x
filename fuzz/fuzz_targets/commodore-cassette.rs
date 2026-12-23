#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_commodore_cassette::{Block, Program, Timing};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Each byte is a pulse, as in a `.tap`. A zero is a leader, which a mutation
    // would otherwise take too long to find.
    let mut pulses = Vec::new();
    for &byte in data {
        if byte == 0 {
            pulses.extend([Timing::C64_PAL.short; 40]);
        } else {
            pulses.push(u32::from(byte) * 8);
        }
    }
    probe!(Block::read_all(&pulses));
    for program in tap!(Program::read_all(&pulses)).into_iter().flatten() {
        // An end address below the start wraps, and can't be written.
        if let Ok(written) = tap!(program.to_pulses(&Timing::C64_PAL)) {
            assert_eq!(Program::read_all(&written), [Ok(program)]);
        }
    }
});
