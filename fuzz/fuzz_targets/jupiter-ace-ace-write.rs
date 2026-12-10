#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_jupiter_ace_ace as ace;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(snap) = tap!(ace::Snapshot::parse(rest)) {
            probe!(snap.top_address());
            let bytes = snap.encode().expect("a parsed snapshot encodes");
            assert_eq!(ace::Snapshot::parse(&bytes).as_ref(), Ok(&snap));
        }
        if let Ok(memory) = tap!(ace::decode(rest)) {
            assert_eq!(ace::decode(&ace::encode(&memory)).as_ref(), Ok(&memory));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // The run-length coder alone, on bytes full of $ED and long runs.
    let n = args::len(&mut u, 3000);
    let bytes = if args::flag(&mut u) {
        args::runs(&mut u, n)
    } else {
        args::exact(&mut u, n)
    };
    let packed = ace::encode(&bytes);
    assert_eq!(ace::decode(&packed).as_deref(), Ok(&bytes[..]));
    // A snapshot.
    let len = [0x2000usize, 0x6000, 0xA000, 0x4000][args::len(&mut u, 3)];
    let mut memory = args::runs(&mut u, len);
    memory.truncate(len);
    let registers = ace::Registers {
        af: args::num(&mut u),
        bc: args::num(&mut u),
        de: args::num(&mut u),
        hl: args::num(&mut u),
        ix: args::num(&mut u),
        iy: args::num(&mut u),
        sp: args::num(&mut u),
        pc: args::num(&mut u),
        af_alt: args::num(&mut u),
        bc_alt: args::num(&mut u),
        de_alt: args::num(&mut u),
        hl_alt: args::num(&mut u),
    };
    let snap = ace::Snapshot {
        memory: memory.clone(),
        registers,
    };
    match tap!(snap.encode()) {
        Ok(bytes) => {
            assert!([0x2000, 0x6000, 0xA000].contains(&len));
            let back = ace::Snapshot::parse(&bytes).expect("the crate's own snapshot parses");
            assert_eq!(back.registers, registers, "registers read back");
            // The registers live in memory at $2100 onwards, four bytes apiece, and the writer
            // stores them there: the rest of memory is as it was.
            let mut expected = memory;
            let words = [
                registers.af,
                registers.bc,
                registers.de,
                registers.hl,
                registers.ix,
                registers.iy,
                registers.sp,
                registers.pc,
                registers.af_alt,
                registers.bc_alt,
                registers.de_alt,
                registers.hl_alt,
            ];
            for (i, w) in words.into_iter().enumerate() {
                expected[0x100 + i * 4..0x100 + i * 4 + 2].copy_from_slice(&w.to_le_bytes());
            }
            assert_eq!(back.memory, expected);
            assert_eq!(usize::from(back.top_address()), 0x2000 + len - 1);
        }
        Err(_) => assert!(![0x2000, 0x6000, 0xA000].contains(&len)),
    }
});
