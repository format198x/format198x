#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_fat12 as fat12;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    let layout = match args::len(&mut u, 4) {
        0 => fat12::Layout {
            sectors: args::num(&mut u),
            sectors_per_cluster: 1 << args::len(&mut u, 7),
            reserved_sectors: args::num(&mut u),
            tables: args::num(&mut u),
            sectors_per_table: args::num(&mut u),
            root_entries: args::num(&mut u),
            media: args::num(&mut u),
            sectors_per_track: args::num(&mut u),
            sides: args::num(&mut u),
        },
        1 => fat12::Layout::DOUBLE_SIDED_720K,
        2 => fat12::Layout::SINGLE_SIDED_360K,
        _ => fat12::Layout::SINGLE_SIDED_160K,
    };
    let mut disk = fat12::Disk::new(layout);
    disk.boot[0] = args::num(&mut u);
    disk.boot[511] = args::num(&mut u);
    if args::flag(&mut u) {
        disk.label = Some(args::num(&mut u));
    }
    for _ in 0..args::len(&mut u, 70) {
        let size = match args::len(&mut u, 12) {
            0 => 180_000,
            _ => 3_000,
        };
        disk.files.push(fat12::File {
            name: args::num(&mut u),
            attributes: args::num::<u8>(&mut u) & 0x37,
            time: args::num(&mut u),
            date: args::num(&mut u),
            data: args::payload(&mut u, size),
        });
    }
    if let Ok(image) = tap!(disk.write()) {
        assert_eq!(
            image.len(),
            usize::from(layout.sectors) * fat12::SECTOR_LENGTH
        );
        assert_eq!(fat12::Disk::read(&image), Ok(disk));
    }
});
