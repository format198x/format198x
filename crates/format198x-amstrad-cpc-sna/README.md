# format198x-amstrad-cpc-sna

Read and write **Amstrad CPC `.sna` snapshots** in Rust.

A snapshot is a 256-byte header and a dump of the CPC's memory, 64K or 128K.
The header holds the Z80's registers and the state of the Gate Array, CRTC, PIO
and sound chip. Version 2 adds the CPC model and the screen modes in use during
a frame. The crate keeps every byte of the header, so a file writes back
unchanged, and is dependency-free with typed errors.

```rust
use format198x_amstrad_cpc_sna::{BANK_LEN, Registers, Snapshot};

let snapshot = Snapshot {
    registers: Registers { sp: 0xBFF0, pc: 0x8000, im: 1, ..Registers::default() },
    ..Snapshot::new(vec![0; BANK_LEN])
};
let bytes = snapshot.encode()?;
assert_eq!(bytes.len(), 0x100 + BANK_LEN);
assert_eq!(Snapshot::parse(&bytes)?, snapshot);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Version 3, which later emulators write, adds chunks after the memory. It is
refused, not read as if it were version 2.

Turning a snapshot into a running machine is the emulator's business. The ZX
Spectrum's `.sna` is a different format, in
[`format198x-sinclair-zx-spectrum-sna`](https://crates.io/crates/format198x-sinclair-zx-spectrum-sna).

Source: Marco Vieth, *CPCemu documentation* v1.6 beta (2001),
section 7.7.2, "Snapshot Files".

## Licence

GPL-2.0-or-later.
