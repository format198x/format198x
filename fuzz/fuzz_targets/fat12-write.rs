#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_fat12 as fat12;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn files(u: &mut Unstructured) -> Vec<fat12::File> {
    (0..args::len(u, 70))
        .map(|_| {
            let size = match args::len(u, 12) {
                0 => 180_000,
                _ => 3_000,
            };
            fat12::File {
                name: args::num(u),
                attributes: args::num::<u8>(u) & 0x37,
                time: args::num(u),
                date: args::num(u),
                data: args::payload(u, size),
            }
        })
        .collect()
}

fn folder(u: &mut Unstructured, depth: usize) -> fat12::Folder {
    fat12::Folder {
        name: args::num(u),
        attributes: args::num::<u8>(u) & 0x37,
        time: args::num(u),
        date: args::num(u),
        files: files(u),
        folders: if depth <= fat12::DEEPEST {
            (0..args::len(u, 3)).map(|_| folder(u, depth + 1)).collect()
        } else {
            Vec::new()
        },
    }
}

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
    disk.files = files(&mut u);
    for _ in 0..args::len(&mut u, 4) {
        disk.folders.push(folder(&mut u, 0));
    }
    if let Ok(image) = tap!(disk.write()) {
        assert_eq!(
            image.len(),
            usize::from(layout.sectors) * fat12::SECTOR_LENGTH
        );
        assert_eq!(fat12::Disk::read(&image), Ok(disk));
    }
});
