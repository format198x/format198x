#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(system) = format198x_commodore_c64_crt::system(data) else {
        let _ = tap!(format198x_commodore_c64_crt::parse(data));
        return;
    };
    if let Ok(crt) = tap!(format198x_commodore_c64_crt::parse_as(data, system)) {
        probe!(crt.mode());
        for chip in &crt.chips {
            probe!(chip.data.len());
        }
    }
});
