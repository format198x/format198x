//! This crate against amitools' `xdftool`, an independent AmigaDOS
//! implementation, in both directions:
//!
//! - disks xdftool creates must read back here, file for file, with `check`
//!   sound;
//! - disks `Volume` builds must pass xdftool's `fsck` and read back through
//!   xdftool, file for file. So must files written to an international disk,
//!   which hashes accented names differently.
//!
//! Each runs over OFS and FFS, DD and HD, with files sized to land on the
//! awkward cases: one OFS block exactly, one sector exactly, enough blocks
//! to need extension blocks, nesting, and an empty file. Ignored by default;
//! point `FORMAT198X_XDFTOOL` at `xdftool`, or run
//! `scripts/check-reference.py --crate commodore-amiga-adf`.

use std::path::{Path, PathBuf};
use std::process::Command;

use format198x_commodore_amiga_adf::{DD, Disk, DiskMut, FileSystem, Geometry, HD, Volume};

const DIRS: [&str; 2] = ["d", "d/e"];

/// `(path, length)`, each filled with a pattern that depends on the path.
const FILES: [(&str, usize); 8] = [
    ("small", 100),
    ("block", 488),
    ("sector", 512),
    ("big", 40_000),
    ("d/nested", 3_000),
    ("d/e/empty", 0),
    ("Español.info", 600),
    ("d/©1990 Straße", 700),
];

fn contents(path: &str, len: usize) -> Vec<u8> {
    let seed = path
        .bytes()
        .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    (0..len)
        .map(|i| (seed.wrapping_add(i as u32).wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect()
}

fn xdftool() -> String {
    std::env::var("FORMAT198X_XDFTOOL")
        .expect("set FORMAT198X_XDFTOOL to amitools' xdftool to run this witness")
}

fn run(args: &[&str]) -> String {
    let output = Command::new(xdftool())
        .args(args)
        .output()
        .expect("run xdftool");
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "xdftool {args:?} failed:\n{text}");
    text
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "format198x-adf-xdftool-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Scratch(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(path: &Path) -> &str {
    path.to_str().expect("UTF-8 scratch path")
}

fn cases() -> [(FileSystem, &'static str, Geometry); 4] {
    [
        (FileSystem::Ofs, "ofs", DD),
        (FileSystem::Ffs, "ffs", DD),
        (FileSystem::Ofs, "ofs", HD),
        (FileSystem::Ffs, "ffs", HD),
    ]
}

#[test]
#[ignore = "needs amitools' xdftool; set FORMAT198X_XDFTOOL"]
fn disks_xdftool_writes_read_back_here() {
    for (fs, fs_name, geometry) in cases() {
        let label = format!("{fs_name}-{}", geometry.sectors_per_track);
        let scratch = Scratch::new(&format!("theirs-{label}"));
        let image = scratch.path("theirs.adf");
        let mut args: Vec<String> = vec![text(&image).to_owned(), "create".to_owned()];
        if geometry == HD {
            args.push("type=adf_hd".to_owned());
        }
        args.extend(["+", "format", "Witness", fs_name].map(str::to_owned));
        for dir in DIRS {
            args.extend(["+".to_owned(), "makedir".to_owned(), dir.to_owned()]);
        }
        for (path, len) in FILES {
            let host = scratch.path(&path.replace('/', "_"));
            std::fs::write(&host, contents(path, len)).expect("host file");
            args.extend([
                "+".to_owned(),
                "write".to_owned(),
                text(&host).to_owned(),
                path.to_owned(),
            ]);
        }
        run(&args.iter().map(String::as_str).collect::<Vec<_>>());

        let bytes = std::fs::read(&image).expect("xdftool's image");
        let disk = Disk::open(&bytes).unwrap_or_else(|e| panic!("{label}: open: {e}"));
        assert_eq!(disk.filesystem(), fs, "{label}");
        assert_eq!(disk.geometry(), geometry, "{label}");
        assert!(disk.check().is_sound(), "{label}: {}", disk.check());
        disk.verify()
            .unwrap_or_else(|e| panic!("{label}: verify: {e}"));
        for (path, len) in FILES {
            let data = disk
                .read(path)
                .unwrap_or_else(|e| panic!("{label}: read {path}: {e}"));
            assert_eq!(data, contents(path, len), "{label}: {path}");
        }
    }
}

#[test]
#[ignore = "needs amitools' xdftool; set FORMAT198X_XDFTOOL"]
fn disks_this_crate_writes_pass_xdftool() {
    for (fs, fs_name, geometry) in cases() {
        for bootable in [false, true] {
            let label = format!("{fs_name}-{}-boot{bootable}", geometry.sectors_per_track);
            let scratch = Scratch::new(&format!("ours-{label}"));
            let image = scratch.path("ours.adf");
            let mut vol = Volume::new("Witness", fs);
            vol.set_geometry(geometry).set_bootable(bootable);
            for dir in DIRS {
                vol.add_dir(dir).unwrap();
            }
            for (path, len) in FILES {
                vol.add_file(path, &contents(path, len)).unwrap();
            }
            std::fs::write(&image, vol.build().unwrap()).expect("our image");

            let report = run(&[text(&image), "fsck"]);
            assert!(
                report.contains("Filesystem is clean"),
                "{label}: fsck said:\n{report}"
            );
            for (path, len) in FILES {
                let out = scratch.path("out.bin");
                run(&[text(&image), "read", path, text(&out)]);
                let data = std::fs::read(&out).expect("xdftool's read");
                assert_eq!(data, contents(path, len), "{label}: {path}");
            }
        }
    }
    for fs_name in ["ofs+intl", "ffs+intl"] {
        let scratch = Scratch::new(&format!("ours-{fs_name}"));
        let image = scratch.path("ours.adf");
        let path = text(&image);
        run(&[path, "create", "+", "format", "Witness", fs_name]);
        let mut bytes = std::fs::read(&image).expect("xdftool's image");
        let mut disk = DiskMut::open(&mut bytes).expect("opens");
        assert!(disk.as_disk().is_international(), "{fs_name}");
        for (name, len) in FILES {
            disk.write_file(name, &contents(name, len)).expect("fits");
        }
        std::fs::write(&image, bytes).expect("our image");
        let report = run(&[path, "fsck"]);
        assert!(report.contains("Filesystem is clean"), "{report}");
        for (name, len) in FILES {
            let out = scratch.path("out.bin");
            run(&[path, "read", name, text(&out)]);
            let data = std::fs::read(&out).expect("xdftool's read");
            assert_eq!(data, contents(name, len), "{fs_name}: {name}");
        }
    }
}
