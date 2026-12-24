#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    probe!(format198x_lha::is_lha(data));
    let mut left = 1 << 20;
    for member in format198x_lha::members(data) {
        let Ok(member) = tap!(member) else { break };
        if let Some(path) = member.safe_path() {
            assert!(!path.starts_with(b"/"));
            assert!(!path.split(|&b| b == b'/').any(|step| step == b".."));
        }
        let unpacked = member.unpack(left);
        if let Ok(file) = &unpacked {
            assert!(member.is_folder() || file.len() as u64 == member.size);
            left -= file.len();
        }
        if let Err(error) = unpacked {
            probe!(error);
        }
    }
});
