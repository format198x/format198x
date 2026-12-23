# format198x-jupiter-ace-tap

Read and write **Jupiter Ace `.tap` tape images** in Rust.

An Ace TAP is a run of blocks, each with a two-byte little-endian length in front. A file on tape is two blocks: a 25-byte header and its data, each ending in a parity byte. The crate has no dependencies and returns typed errors for malformed input.

**This is not the Spectrum's TAP.** The Ace also sends a flag byte before each block, `$00` for a header and `$FF` for data, but its TAP files leave the flag out and its parity doesn't cover it. A Spectrum TAP stores the flag and includes it.

```rust
use format198x_jupiter_ace_tap::{Block, FileKind, Header, decode, encode};

let data = vec![0x5A, 0x49, 0xD0];
let header = Header::bytes(*b"sprites   ", 0x2C00, 3);
let tape = encode(&[header.to_block(), Block::with_parity(&data)])?;

let blocks = decode(&tape)?;
let header = Header::parse(&blocks[0]).expect("a header");
assert_eq!(header.kind(), FileKind::Bytes);
assert_eq!(header.address, 0x2C00);
assert_eq!(blocks[1].payload(), data);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`decode` keeps blocks as they are stored, bad parity included, so a damaged tape survives a round trip. `Block::parity_ok` tells you whether the Ace would accept one.

## Format sources

- The Jupiter Ace's own ROM (Jupiter Cantab, 1982). The save routine at `$1820` and the load routine at `$18A7` settle the flag, the parity and the 25-byte header. The test fixtures are the bytes that ROM saved for a one-word dictionary and a block of memory.
- "Jupiter Ace — Tape i/o and .TAP file format" (community notes, 2005), based on Paul Robson's FAQ and Simon Owen's tape analysis, for the length word. The notes left the header length open, at 25 or 26 bytes.
- The 190 files in TOSEC's Jupiter Ace TAP sets. All of them decode and encode back to the same bytes. 292 of their 294 headers have good parity.

## Licence

GPL-2.0-or-later.
