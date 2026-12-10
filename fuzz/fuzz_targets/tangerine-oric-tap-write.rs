#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_tangerine_oric_tap as oric;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(files) = tap!(oric::decode(rest)) {
            for file in &files {
                probe!((
                    file.kind(),
                    file.autorun(),
                    file.start_address(),
                    file.end_address()
                ));
            }
            let bytes = oric::encode(&files).expect("decoded files encode");
            assert_eq!(bytes, rest, "decode then encode changed the file");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut files = Vec::new();
    for _ in 0..args::len(&mut u, 4) {
        let name_len = args::len(&mut u, 20);
        let mut name = args::exact(&mut u, name_len);
        if args::len(&mut u, 9) != 0 {
            name.iter_mut().for_each(|b| *b = (*b).max(1));
        }
        let size = match args::len(&mut u, 12) {
            0 => 65_536,
            1 => 0,
            _ => args::len(&mut u, 400),
        };
        let data = args::payload(&mut u, size);
        let start = if args::len(&mut u, 6) == 0 {
            0xFFF0
        } else {
            args::num(&mut u)
        };
        let kind = if args::flag(&mut u) {
            oric::FileKind::Basic
        } else {
            oric::FileKind::MachineCode
        };
        match tap!(oric::TapFile::new(
            kind,
            args::flag(&mut u),
            start,
            &name,
            data.clone()
        )) {
            Ok(mut file) => {
                assert_eq!(file.kind(), Some(kind));
                assert_eq!(file.start_address(), start);
                assert_eq!(
                    usize::from(file.end_address() - file.start_address()) + 1,
                    data.len()
                );
                assert_eq!(file.data, data);
                file.leader_len = if args::len(&mut u, 7) == 0 {
                    0
                } else {
                    1 + args::len(&mut u, 100)
                };
                // The header is a public array: scribble on a byte now and then.
                if args::len(&mut u, 9) == 0 {
                    let at = args::len(&mut u, 8);
                    file.header[at] = args::num(&mut u);
                }
                files.push(file);
            }
            Err(_) => assert!(
                name.len() > 17
                    || name.contains(&0)
                    || data.is_empty()
                    || data.len() > 65_536 - usize::from(start)
            ),
        }
    }
    if let Ok(bytes) = tap!(oric::encode(&files)) {
        // Finding (#195): `encode` writes the header as given, but `decode` rejects a nonzero second
        // flag byte as an Atmos STORE array (UnsupportedArray), and `encode` does not refuse it.
        // Such files only get the no-panic check.
        if files.iter().any(|f| f.header[1] != 0) {
            probe!(oric::decode(&bytes));
            return;
        }
        match oric::decode(&bytes) {
            Ok(back) => assert_eq!(back, files, "files read back"),
            Err(e) => panic!("the crate wrote a tape its own reader rejects: {e}"),
        }
    }
});
