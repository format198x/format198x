#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(z80) = tap!(format198x_sinclair_zx_spectrum_z80::Z80Snapshot::parse(
        data
    )) {
        probe!(z80.hardware_mode());
        probe!(z80.machine());
        probe!(z80.interface());
        probe!(z80.port_7ffd());
        probe!(z80.port_1ffd());
        probe!(z80.ay_register());
        probe!(z80.ay_registers());
        probe!(z80.version.extension_len());
        for n in 0..=12 {
            probe!(z80.page(n));
        }
        probe!(z80.page(data.first().copied().unwrap_or(0)));
    }
});
