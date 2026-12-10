#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_prg::PrgFile;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(prg) = tap!(PrgFile::parse(rest)) {
            assert_eq!(prg.encode(), rest, "parse then encode changed the file");
            probe!(prg.end_address());
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let prg = PrgFile {
        load_address: args::num(&mut u),
        data: args::payload(&mut u, 70_000),
    };
    let bytes = prg.encode();
    assert_eq!(bytes.len(), prg.data.len() + 2);
    assert_eq!(PrgFile::parse(&bytes).as_ref(), Ok(&prg));
    // The address space wraps at 64K.
    assert_eq!(
        usize::from(prg.end_address()),
        (usize::from(prg.load_address) + prg.data.len()) % 0x10000
    );
});
