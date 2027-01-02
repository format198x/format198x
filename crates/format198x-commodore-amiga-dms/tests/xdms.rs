//! xDMS unpacks the same tracks from the same archives. Run by
//! `scripts/check-reference.py`; `XDMS` names its command.

mod support;

use format198x_commodore_amiga_dms::Archive;
use std::path::Path;
use std::process::Command;
use support::{TRACK, header, plain};

#[test]
#[ignore = "needs the xdms command"]
fn xdms_unpacks_the_same_disks() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let scratch = std::env::temp_dir().join(format!("format198x-dms-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).expect("a scratch folder");

    let mut high_density = header(16, 0, 1);
    high_density.extend(plain(0, &[1; TRACK * 2]));
    high_density.extend(plain(1, &[2; TRACK * 2]));
    std::fs::write(scratch.join("high-density.dms"), high_density).expect("writes");

    let mut compared = 0;
    for folder in [&fixtures, &scratch] {
        for file in std::fs::read_dir(folder).expect("a folder") {
            let path = file.expect("a file").path();
            if path.extension().is_none_or(|extension| extension != "dms") {
                continue;
            }
            let bytes = std::fs::read(&path).expect("reads");
            let ours = Archive::read_with_password(&bytes, b"Amiga500").expect("unpacks");
            // xDMS writes only the tracks it finds, one after another.
            let size = ours.disk.len() / 80;
            let mut tracks = Vec::new();
            for (number, track) in ours.disk.chunks(size).enumerate() {
                if !ours.missing.contains(&(number as u8)) {
                    tracks.extend(track);
                }
            }
            let out = scratch.join("out.adf");
            let status = Command::new(std::env::var("XDMS").unwrap_or_else(|_| "xdms".into()))
                .args(["-q", "-p", "Amiga500", "u"])
                .arg(&path)
                .arg(format!("+{}", out.display()))
                .status()
                .expect("xDMS runs");
            assert!(status.success(), "{}", path.display());
            let theirs = std::fs::read(&out).expect("xDMS's disk");
            assert!(theirs == tracks, "{}", path.display());
            compared += 1;
        }
    }
    std::fs::remove_dir_all(&scratch).expect("tidies up");
    assert_eq!(compared, 12);
}
