#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_t64 as t64;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn name(u: &mut Unstructured<'_>, max: usize) -> String {
    // The format takes A-Z, 0-9 and space only: other characters must be refused. A name
    // ending in a space is refused too, since the reader trims it.
    args::name_from(u, max, b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 ")
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(programs) = tap!(t64::extract_programs(rest)) {
            for program in &programs {
                probe!(program.prg_bytes().len());
            }
            // Re-encode what was read. Names read back with `?` for characters the writer
            // refuses, and the tape name is not exposed, so only a clean re-encode is checked.
            if let Ok(bytes) = tap!(t64::encode("TAPE", &programs)) {
                let again = t64::extract_programs(&bytes).expect("re-encoded T64 reads");
                assert_eq!(again, programs, "programs differ after re-encoding");
            }
        }
        probe!(t64::extract_first_program(rest));
        return;
    }
    let mut u = Unstructured::new(rest);
    let tape = name(&mut u, 26);
    let mut programs = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        let size = if args::len(&mut u, 15) == 0 {
            70_000
        } else {
            400
        };
        let mut data = args::payload(&mut u, size);
        // Finding (#188): `encode` accepts a program with no data, but writes end == start, which
        // `extract_programs` treats as a wrong end address and "recovers" by reading on to the
        // next entry's data or the end of the file. An empty program does not read back, so
        // every program here has at least one byte.
        if data.is_empty() {
            data.push(args::num(&mut u));
        }
        programs.push(t64::T64Program {
            name: name(&mut u, 18),
            start_address: if args::len(&mut u, 7) == 0 {
                0xFFF0
            } else {
                args::num(&mut u)
            },
            end_address: args::num(&mut u),
            data,
        });
    }
    let encoded = tap!(t64::encode(&tape, &programs));
    // Documented (encode `# Errors`): a name that ends in a space reads back trimmed, so it is
    // refused (as InvalidName, unless another limit, such as a full disk, is hit first).
    if tape.ends_with(' ') || programs.iter().any(|p| p.name.ends_with(' ')) {
        assert!(encoded.is_err(), "a name ending in a space must be refused");
    }
    let Ok(bytes) = encoded else {
        return;
    };
    // Finding (#188): `encode` accepts no programs at all and writes a header with an empty directory,
    // which `extract_programs` rejects (NoLoadableEntries). Only the no-panic check applies.
    if programs.is_empty() {
        probe!(t64::extract_programs(&bytes));
        return;
    }
    let back = t64::extract_programs(&bytes);
    let expected: Vec<_> = programs
        .iter()
        .map(|p| t64::T64Program {
            // The docs: the end address is recomputed from the payload length.
            end_address: p.start_address + p.data.len() as u16,
            ..p.clone()
        })
        .collect();
    match back {
        Ok(back) => {
            assert_eq!(back.len(), expected.len(), "program count");
            for (b, e) in back.iter().zip(&expected) {
                assert_eq!(b, e, "program");
            }
        }
        Err(e) => panic!("the crate's own T64 does not read back: {e}"),
    }
    probe!(t64::extract_first_program(&bytes));
});
