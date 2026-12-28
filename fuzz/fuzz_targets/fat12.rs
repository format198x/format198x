#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_fat12 as fat12;
    if let Ok(disk) = tap!(fat12::Disk::read(data)) {
        for file in &disk.files {
            probe!(file.full_name());
        }
        for folder in &disk.folders {
            probe!(folder.full_name());
        }
        // A disk may hold names the writer refuses, but whatever it writes must read
        // back the same.
        if let Ok(image) = tap!(disk.write()) {
            assert_eq!(fat12::Disk::read(&image), Ok(disk));
        }
    }
});
