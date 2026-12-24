# format198x-specnext-zx-spectrum-next-nex

Read and write **ZX Spectrum Next `.nex` programs** in Rust.

A NEX file is a 512-byte header, then an optional loading screen and the 16K
banks of memory the program needs. The header says which banks they are, where
to start, and how the machine should be set up.

```rust
use format198x_specnext_zx_spectrum_next_nex::{BANK_LEN, Nex};

let mut program = Nex {
    pc: 0x8000,
    sp: 0xFFFE,
    ..Nex::default()
};
program.banks.insert(2, vec![0; BANK_LEN]);
let bytes = program.encode()?;
assert_eq!(Nex::parse(&bytes)?, program);
# Ok::<(), Box<dyn std::error::Error>>(())
```

It covers V1.0 to V1.2, which the Next's own loader reads, and V1.3, an
unofficial extension that SjASMPlus writes: larger Layer 2 screens, a tilemap
screen, copper code, a command line buffer and a checksum. A file writes back
unchanged. The crate is dependency-free, with typed errors.

Sources: Jim Bagley's `.nexload` v18 (2024), the loader's source in the ZX
Spectrum Next distribution, and the SpecNext Wiki's "NEX file format" and
"Alternative NEX file formats" pages.

## Licence

GPL-2.0-or-later.
