#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_memotech_mtx_mtx as mtx;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(tape) = tap!(mtx::TapeImage::parse(rest)) {
            if let Ok(bytes) = tap!(tape.encode()) {
                assert_eq!(mtx::TapeImage::parse(&bytes).as_ref(), Ok(&tape));
            }
        }
        if let Ok(run) = tap!(mtx::RunProgram::parse(rest)) {
            assert_eq!(run.encode().as_deref(), Ok(&rest[..4 + run.code.len()]));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // Tape image: a base that implies a plausible system-variable block, sometimes one that
    // does not, and sometimes one whose low byte is $FF (the tape marker).
    let base = match args::len(&mut u, 6) {
        0 => args::num(&mut u),
        1 => 0xF8FF,
        2 => 0xFAFF,
        3 => mtx::SYSTEM_VARIABLES_END + 1,
        _ => 0xFB4A - args::len(&mut u, 0x1000) as u16,
    };
    let implied = usize::from(mtx::SYSTEM_VARIABLES_END.wrapping_sub(base)).wrapping_add(1);
    let sv_len = if args::len(&mut u, 9) == 0 {
        implied.wrapping_add(1)
    } else {
        implied
    };
    let name = args::flag(&mut u).then(|| {
        let mut name = args::name(&mut u, 18);
        // Often end the name in spaces: the reader trims them, so the writer must refuse.
        if args::len(&mut u, 3) == 0 {
            name.push_str(&" ".repeat(1 + args::len(&mut u, 2)));
        }
        name
    });
    let tape = mtx::TapeImage {
        name: name.clone(),
        system_variables_base: base,
        system_variables: args::exact(&mut u, sv_len.min(0x1100)),
        basic: args::payload(&mut u, 3000),
    };
    let written = tap!(tape.encode());
    // Without a name the file starts with the base word, so a base whose low byte is $FF would
    // look like the tape marker: the writer must refuse it.
    if tape.name.is_none() && base & 0xFF == 0xFF {
        assert!(
            written.is_err(),
            "a nameless tape that reads back as the full form was written"
        );
    }
    // The name field is space padded and the reader trims trailing spaces, so a name ending in
    // one would read back changed: the writer must refuse it.
    if tape.name.as_deref().is_some_and(|n| n.ends_with(' ')) {
        assert!(
            written.is_err(),
            "a name ending in a space was written, and reads back trimmed"
        );
    }
    if let Ok(bytes) = written {
        match mtx::TapeImage::parse(&bytes) {
            Ok(back) => {
                assert_eq!(
                    back.system_variables_base, tape.system_variables_base,
                    "base"
                );
                assert_eq!(back.system_variables, tape.system_variables);
                assert_eq!(back.basic, tape.basic);
                assert_eq!(back.name, tape.name);
            }
            Err(e) => panic!("the crate wrote a tape image its own reader rejects: {e}"),
        }
    }
    // RUN program.
    let size = if args::len(&mut u, 15) == 0 {
        65_536
    } else {
        args::len(&mut u, 500)
    };
    let run = mtx::RunProgram {
        code_base: args::num(&mut u),
        code: args::payload(&mut u, size),
    };
    match tap!(run.encode()) {
        Ok(bytes) => assert_eq!(mtx::RunProgram::parse(&bytes).as_ref(), Ok(&run)),
        Err(_) => assert!(run.code.len() > 65_535),
    }
});
