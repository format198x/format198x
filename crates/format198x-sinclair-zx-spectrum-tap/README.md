# format198x-sinclair-zx-spectrum-tap

Decode and encode Sinclair ZX Spectrum **TAP** tape images in Rust — the block
stream a `.tap` file holds, exactly as the ROM loader would have read it off
tape. Dependency-free (`core`/`std` only), deterministic, and panic-free on
malformed input.

A TAP file stores the *data* of each block and nothing else: the leader tone,
the sync pulses and the bit timings are left for a loader to reconstruct from
the standard ROM rules. That is what makes it the simplest archival form of a
tape, and what it cannot represent — turbo loaders, custom pulse timings,
direct recordings, any metadata at all — is why `.tzx` exists.

## Read a tape

```rust
use format198x_sinclair_zx_spectrum_tap::{Header, HeaderKind, decode};

let blocks = decode(&std::fs::read("game.tap")?)?;
for block in &blocks {
    if block.is_header() {
        let header = Header::from_payload(&block.data)?;
        println!("{:?} {:?}, {} bytes", header.kind, header.name, header.length);
    }
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Write one

```rust
use format198x_sinclair_zx_spectrum_tap::{Header, HeaderKind, TapBlock, encode};

let code = vec![0xF3, 0x76];                       // di / halt
let header = Header::new(HeaderKind::Code, "demo", code.len() as u16, 0x8000, 0x8000);
let tape = encode(&[header.block(), TapBlock::data(code)])?;
std::fs::write("demo.tap", tape)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

You don't supply the parity byte for a block you build: it is the XOR of the
block's flag and payload, so `encode` writes the correct one. `decode` keeps
the parity each block actually carries, as `Parity::Stored`, so a damaged tape
stays damaged through a decode and encode. A block that is a flag alone, with
no parity byte, decodes as `Parity::Missing` and stays one byte. `parity_ok()`
makes the check the ROM loader makes, and `tape_bytes()` gives the block as
the loader hears it: flag, payload and the parity byte, if there is one.

`encode` returns an error for a block longer than the format's two-byte length
can say. A header's name holds one `char` per byte on tape, so names that use
the Spectrum's graphics or keywords read and write back exactly.

## The layout

| | |
|---|---|
| file | a bare sequence of blocks, no header and no magic number |
| block | little-endian `u16` length, then that many bytes |
| those bytes | one flag, the payload, one parity byte |
| flag | `$00` header, `$FF` data — the loader reads bit 7 |
| parity | XOR of the flag and every payload byte |
| header payload | 17 bytes: kind, 10-byte space-padded name, next block's length, two kind-dependent parameters |

Layout facts are authored from Ian Logan and Frank O'Hara, *The Complete
Spectrum ROM Disassembly* (Melbourne House, 1983), Cassette Handling Routines,
cross-checked against the Sinclair BASIC manual and fuse's `libspectrum`. The tests hold a real tape written by SjASMPlus 1.21.0 and
require this crate to reproduce it byte for byte — a codec can round-trip its
own mistakes, so agreeing with itself is not the claim being made.

## Licence

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.
