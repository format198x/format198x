#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeMap;

use format198x_commodore_amiga_adf as adf;

/// A path of up to three components. Components come from a tiny alphabet so that
/// collisions (including case-folded ones) are common, with the odd long or hostile name.
fn path(u: &mut Unstructured<'_>) -> String {
    let depth = 1 + args::len(u, 2);
    let mut parts = Vec::new();
    for _ in 0..depth {
        let part = match args::len(u, 11) {
            0 => args::name(u, 34),
            n => ["a", "A", "b", "B", "dir", "DIR", "s", "c", "é", "É"][n % 10].to_owned(),
        };
        parts.push(part);
    }
    parts.join("/")
}

fn fs(u: &mut Unstructured<'_>) -> adf::FileSystem {
    if args::flag(u) {
        adf::FileSystem::Ofs
    } else {
        adf::FileSystem::Ffs
    }
}

fn geometry(u: &mut Unstructured<'_>) -> adf::Geometry {
    match args::len(u, 2) {
        0 => adf::DD,
        1 => adf::HD,
        _ => adf::DD_82,
    }
}

/// Opens `image` and asserts the volume is sound.
fn assert_sound(image: &[u8], label: &str, files: &BTreeMap<String, Vec<u8>>) {
    let disk = adf::Disk::open(image).expect("the crate's own image opens");
    disk.verify().expect("the crate's own image verifies");
    let report = disk.check();
    assert!(report.is_sound(), "check found problems: {report}");
    assert_eq!(disk.label(), label, "volume label reads back");
    for (path, bytes) in files {
        assert_eq!(&disk.read(path).expect("file reads back"), bytes, "{path}");
    }
}

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    match args::len(&mut u, 2) {
        0 => volume(&mut u),
        1 => single(&mut u),
        _ => mutate(&mut u),
    }
});

/// `Volume`: an arbitrary tree built with `add_file`/`add_dir`.
fn volume(u: &mut Unstructured<'_>) {
    let label = args::name(u, 33);
    let mut vol = adf::Volume::new(&label, fs(u));
    let geometry = geometry(u);
    vol.set_geometry(geometry);
    vol.set_bootable(args::flag(u));
    let mut files = BTreeMap::new();
    for _ in 0..args::len(u, 8) {
        let p = path(u);
        if args::flag(u) {
            probe!(vol.add_dir(&p).map(|_| ()));
            continue;
        }
        let size = if args::flag(u) { 2000 } else { 120_000 };
        let bytes = args::payload(u, size);
        let protect: u32 = args::num(u);
        let added = tap_err!(
            vol.add_file_with_protection(&p, &bytes, protect)
                .map(|_| ())
        );
        if added.is_ok() {
            files.insert(p, bytes);
        }
    }
    let built = tap!(vol.build());
    if let Ok(image) = built {
        assert_eq!(
            image.len(),
            geometry.len(),
            "image length matches the geometry"
        );
        assert_sound(&image, &label, &files);
    }
}

/// `master` and `master_fs`: the one-executable bootable disk.
fn single(u: &mut Unstructured<'_>) {
    let name = args::name(u, 33);
    let volume = args::name(u, 33);
    let exe = args::payload(u, 300_000);
    let fs = fs(u);
    let built = if args::flag(u) {
        tap!(adf::master(&exe, &name, &volume))
    } else {
        tap!(adf::master_fs(&exe, &name, &volume, fs))
    };
    if let Ok(image) = built {
        let mut files = BTreeMap::new();
        files.insert(name.clone(), exe);
        files.insert(
            "s/startup-sequence".to_owned(),
            // The script is ISO-8859-1, like the name on disk.
            name.chars().map(|c| c as u8).chain([b'\n']).collect(),
        );
        assert_sound(&image, &volume, &files);
    }
}

/// What a path should hold, with names folded the way AmigaDOS folds them.
#[derive(Clone, PartialEq, Debug)]
enum Node {
    File(Vec<u8>),
    Dir,
}

fn key(path: &str) -> Vec<String> {
    path.split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// `DiskMut`: a sequence of writes, directory creations and deletions, checked against
/// a model after every step.
fn mutate(u: &mut Unstructured<'_>) {
    let geometry = geometry(u);
    let fs = fs(u);
    let mut image = adf::ImageMut::blank(geometry);
    let label = args::name(u, 31);
    let Ok(mut disk) = adf::DiskMut::format(&mut image, &label, fs, args::flag(u)) else {
        return;
    };
    let mut model: BTreeMap<Vec<String>, Node> = BTreeMap::new();
    for _ in 0..args::len(u, 16) {
        let p = path(u);
        let k = key(&p);
        match args::len(u, 3) {
            0 | 1 => {
                let size = if args::flag(u) { 1500 } else { 200_000 };
                let bytes = args::payload(u, size);
                let protect: u32 = args::num(u);
                let result = tap!(disk.write_file_with_protection(&p, &bytes, protect));
                if result.is_ok() {
                    for i in 1..k.len() {
                        model.insert(k[..i].to_vec(), Node::Dir);
                    }
                    model.insert(k.clone(), Node::File(bytes.clone()));
                    assert_eq!(disk.as_disk().read(&p).as_deref(), Ok(&bytes[..]), "{p}");
                }
            }
            2 => {
                let result = tap!(disk.create_dir(&p));
                if result.is_ok() {
                    for i in 1..=k.len() {
                        model.entry(k[..i].to_vec()).or_insert(Node::Dir);
                    }
                    assert!(
                        disk.as_disk().list(&p).is_ok(),
                        "{p} lists after create_dir"
                    );
                }
            }
            _ => {
                let result = tap!(disk.delete(&p));
                if result.is_ok() {
                    model.remove(&k);
                    assert!(disk.as_disk().read(&p).is_err(), "{p} is gone after delete");
                }
            }
        }
        // Whatever happened, the volume must be sound and every file still intact.
        let view = disk.as_disk();
        view.verify().expect("volume verifies after an operation");
        let report = view.check();
        assert!(report.is_sound(), "check found problems: {report}");
        for (k, node) in &model {
            let p = k.join("/");
            match node {
                Node::File(bytes) => {
                    assert_eq!(view.read(&p).as_deref(), Ok(&bytes[..]), "file {p}");
                }
                Node::Dir => {
                    assert!(view.list(&p).is_ok(), "directory {p} lists");
                }
            }
        }
    }
    let free = disk.free_blocks();
    assert!(free <= geometry.blocks(), "free blocks exceed the disk");
}
