#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_acorn_dfs as dfs;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        // A disc may hold names or overlapping files the writer refuses, but
        // whatever it writes must read back the same.
        if let Ok(side) = tap!(dfs::Side::read(rest)) {
            if let Ok(image) = tap!(side.write()) {
                assert_eq!(dfs::Side::read(&image), Ok(side));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut side = dfs::Side::new(match args::len(&mut u, 9) {
        0 => args::num(&mut u),
        1..=4 => dfs::FORTY_TRACKS,
        _ => dfs::EIGHTY_TRACKS,
    });
    side.title = args::name_from(&mut u, 13, args::ALNUM_SPACE).into_bytes();
    // Spaces and zeros at the end are padding, so the reader drops them.
    while side.title.pop_if(|b| matches!(b, 0 | b' ')).is_some() {}
    side.cycle = args::num(&mut u);
    side.boot = [
        dfs::Boot::Off,
        dfs::Boot::Load,
        dfs::Boot::Run,
        dfs::Boot::Exec,
    ][args::len(&mut u, 3)];
    for _ in 0..args::len(&mut u, 33) {
        let address = |u: &mut Unstructured<'_>| match args::len(u, 9) {
            0 => args::num(u),
            1..=4 => 0xFFFF_0000 | u32::from(args::num::<u16>(u)),
            _ => u32::from(args::num::<u16>(u)),
        };
        let size = match args::len(&mut u, 12) {
            0 => 210_000,
            _ => 3_000,
        };
        side.files.push(dfs::File {
            directory: if args::flag(&mut u) {
                b'$'
            } else {
                args::num(&mut u)
            },
            name: args::name_from(&mut u, 8, args::PRINTABLE).into_bytes(),
            load_address: address(&mut u),
            execution_address: address(&mut u),
            locked: args::flag(&mut u),
            data: args::payload(&mut u, size),
        });
    }
    if let Ok(image) = tap!(side.write()) {
        assert_eq!(image.len(), usize::from(side.sectors) * dfs::SECTOR_LENGTH);
        assert_eq!(dfs::Side::read(&image).as_ref(), Ok(&side));
        let [first, second] = dfs::split_sides(&dfs::join_sides(&image, &image[..512]));
        // Joining fills a side out to a whole track.
        assert_eq!(first[..image.len()], image);
        assert!(first[image.len()..].iter().all(|b| *b == 0));
        assert_eq!(second[..512], image[..512]);
    }
});
