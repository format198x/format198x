#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(image) = tap!(format198x_nintendo_famicom_fds::parse(data)) {
        for side in &image.sides {
            let scan = side.scan();
            probe!(scan.rest.len());
            for block in &scan.blocks {
                probe!(block.disk_info());
                probe!(block.file_amount());
                probe!(block.file_header());
                probe!(block.file_data());
            }
        }
    }
});
