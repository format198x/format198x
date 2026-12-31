#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_amiga_adf::{
        Disk, DiskMut, EntryKind, ExtendedAdf, Image, ImageMut, identify_container,
    };
    let at = |i: usize| data.get(i).copied().unwrap_or(0);
    probe!(identify_container(data));

    if let Ok(disk) = tap!(ExtendedAdf::open(data)) {
        probe!(disk.tracks());
        probe!(disk.track(u16::from(at(0)), at(1)));
    }

    if let Ok(image) = tap!(Image::open(data)) {
        probe!(image.geometry());
        probe!(image.verify());
        let cyl = u16::from(at(0)) | u16::from(at(1)) << 8;
        probe!(image.sector(cyl, at(2), at(3)));
        probe!(image.track(cyl, at(2)));
        probe!(image.block(u32::from(cyl) * 7 + u32::from(at(3))));
        probe!(image.block(u32::MAX));
    }

    if let Ok(disk) = tap_err!(Disk::open(data)) {
        probe!(disk.label());
        probe!(disk.filesystem());
        probe!(disk.is_international());
        probe!(disk.verify());
        probe!(disk.check());
        probe!(disk.volume_provenance());
        // Walk the tree to a bounded number of entries.
        let mut stack = vec![String::new()];
        let mut budget = 256;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = disk.list(&dir) else {
                continue;
            };
            for entry in entries {
                if budget == 0 {
                    break;
                }
                budget -= 1;
                let path = if dir.is_empty() {
                    entry.name.clone()
                } else {
                    format!("{dir}/{}", entry.name)
                };
                probe!(disk.inspect(&path));
                match entry.kind {
                    EntryKind::Directory => stack.push(path),
                    EntryKind::File => {
                        probe!(disk.read(&path));
                    }
                }
            }
        }
    }

    let mut copy = data.to_vec();
    if let Ok(mut image) = tap!(ImageMut::open(&mut copy)) {
        let cyl = u16::from(at(0)) | u16::from(at(1)) << 8;
        probe!(image.sector_mut(cyl, at(2), at(3)));
        probe!(image.block_mut(u32::from(cyl)));
    }
    let mut copy = data.to_vec();
    drop(tap_err!(DiskMut::open(&mut copy)));
});
