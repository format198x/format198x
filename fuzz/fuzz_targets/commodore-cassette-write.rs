#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_cassette::{Program, ProgramKind, Timing};
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((fixed, rest)) = args::split(data) else {
        return;
    };
    let mut u = Unstructured::new(rest);
    let program = Program {
        kind: if fixed {
            ProgramKind::Fixed
        } else {
            ProgramKind::Relocatable
        },
        name: args::name(&mut u, 190).into_bytes(),
        load_address: args::num(&mut u),
        data: args::payload(&mut u, 3_000),
    };
    // A program the crate writes must read back from its pulses.
    if let Ok(pulses) = tap!(program.to_pulses(&Timing::C64_PAL)) {
        assert_eq!(Program::read_all(&pulses), [Ok(program)]);
    }
});
