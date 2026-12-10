#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_sinclair_zx_spectrum_szx::Szx;
    if let Ok(szx) = tap!(Szx::parse(data)) {
        probe!(szx.chunk(*b"Z80R"));
        probe!(szx.z80_registers());
        probe!(szx.spectrum_registers());
        probe!(szx.ay());
        if let Ok(pages) = tap!(szx.ram_pages()) {
            for page in &pages {
                probe!(page.page());
            }
        }
        for chunk in &szx.chunks {
            probe!(chunk.z80_registers());
            probe!(chunk.spectrum_registers());
            probe!(chunk.ay());
            if let Ok(page) = tap!(chunk.ram_page()) {
                probe!(page.page());
            }
        }
    }
});
