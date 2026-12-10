#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_z80 as z80;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn page(u: &mut Unstructured<'_>) -> Vec<u8> {
    let size = if args::len(u, 31) == 0 {
        z80::PAGE_LEN - 1
    } else {
        z80::PAGE_LEN
    };
    if args::flag(u) {
        args::runs(u, size)
    } else {
        args::exact(u, size)
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(snap) = tap!(z80::Z80Snapshot::parse(rest)) {
            probe!(snap.machine());
            probe!(snap.interface());
            probe!(snap.ay_registers());
            for page in 0..20 {
                probe!(snap.page(page).map(<[u8]>::len));
            }
            if let Some(blocks) = &snap.slt {
                for block in blocks {
                    probe!(block.expand().len());
                }
            }
            for compress in [false, true] {
                if let Ok(bytes) = tap!(snap.encode(compress)) {
                    let again =
                        z80::Z80Snapshot::parse(&bytes).expect("re-encoded snapshot parses");
                    assert_eq!(again, snap, "re-parse differs (compress = {compress})");
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let version = [
        z80::Version::V1,
        z80::Version::V2,
        z80::Version::V3,
        z80::Version::V3Plus3,
    ][args::len(&mut u, 3)];
    let registers = z80::Registers {
        af: args::num(&mut u),
        bc: args::num(&mut u),
        de: args::num(&mut u),
        hl: args::num(&mut u),
        af_alt: args::num(&mut u),
        bc_alt: args::num(&mut u),
        de_alt: args::num(&mut u),
        hl_alt: args::num(&mut u),
        ix: args::num(&mut u),
        iy: args::num(&mut u),
        sp: args::num(&mut u),
        pc: if args::len(&mut u, 7) == 0 {
            0
        } else {
            args::num(&mut u)
        },
        i: args::num(&mut u),
        r: args::num(&mut u),
        iff1: args::flag(&mut u),
        iff2: args::flag(&mut u),
        im: args::len(&mut u, 3) as u8,
    };
    let ext_len = version.extension_len().map(|n| n - 2).unwrap_or(0);
    let mut extension = args::exact(&mut u, ext_len);
    if args::len(&mut u, 31) == 0 {
        extension.pop();
    }
    let mut pages = Vec::new();
    if version == z80::Version::V1 {
        for number in [8u8, 4, 5] {
            pages.push((number, page(&mut u)));
        }
    } else {
        for _ in 0..args::len(&mut u, 4) {
            pages.push((args::len(&mut u, 18) as u8, page(&mut u)));
        }
    }
    let slt = if args::len(&mut u, 3) == 0 {
        let mut blocks = Vec::new();
        for _ in 0..args::len(&mut u, 3) {
            blocks.push(z80::SltBlock {
                kind: [z80::SLT_LEVEL, z80::SLT_SCREEN, 2, 0xFFFF][args::len(&mut u, 3)],
                id: args::num(&mut u),
                data: args::payload(&mut u, 200),
            });
        }
        Some(blocks)
    } else {
        None
    };
    let snap = z80::Z80Snapshot {
        version,
        registers,
        border: args::len(&mut u, 9) as u8,
        samrom: args::flag(&mut u),
        emulator_flags: args::num(&mut u),
        extension,
        pages,
        slt,
    };
    // Finding (#191): `encode` accepts the same page number twice and writes a file that `parse`
    // rejects (DuplicatePage(n)); its `# Errors` list does not mention it. Such snapshots only
    // get the no-panic check; the round trip is asserted for the rest.
    let mut numbers: Vec<u8> = snap.pages.iter().map(|(n, _)| *n).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let well_formed = numbers.len() == snap.pages.len();
    for compress in [false, true] {
        let Ok(bytes) = tap!(snap.encode(compress)) else {
            continue;
        };
        if !well_formed {
            probe!(z80::Z80Snapshot::parse(&bytes));
            continue;
        }
        let back = z80::Z80Snapshot::parse(&bytes).expect("the crate's own .z80 parses");
        // The format keeps two bits of IM, three of border and six of emulator flags, and
        // v1 stores the program counter in the header rather than the extension.
        let mut want = snap.clone();
        want.registers.im &= 3;
        want.border &= 7;
        want.emulator_flags &= 0xFC;
        assert_eq!(back, want, "round trip (compress = {compress})");
        for (number, data) in &snap.pages {
            assert_eq!(back.page(*number), Some(&data[..]));
        }
    }
});
