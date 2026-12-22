//! Original, redistributable qualification fixture.

use format198x_commodore_amiga_hdf::Volume;

pub const LABEL: &str = "QUALIFY";
pub const TEXT_PATH: &str = "docs/nested/hello.txt";
pub const TEXT: &[u8] = b"A deterministic Amiga HDF fixture.\n";
pub const PAYLOAD_PATH: &str = "docs/payload.bin";

pub fn payload() -> Vec<u8> {
    (0..40_001)
        .map(|i| ((i * 73 + (i >> 8)) & 255) as u8)
        .collect()
}

pub fn volume() -> Volume {
    let mut disk = Volume::new(LABEL);
    disk.add_file(TEXT_PATH, TEXT)
        .expect("add nested text fixture");
    disk.add_file(PAYLOAD_PATH, &payload())
        .expect("add multi-block fixture");
    disk.add_dir("empty").expect("add empty directory fixture");
    disk
}
