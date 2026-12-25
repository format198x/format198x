# format198x-commodore-amiga-amos

Open **saved AMOS programs** from the Amiga in Rust.

AMOS BASIC saves a program as tokens, not text. This crate splits such a file
into its header, its tokenised body and the banks after it, without losing a
byte. It reads neither the tokens nor the banks yet.

```rust
use format198x_commodore_amiga_amos::{AmosFile, Family};

let mut bytes = b"AMOS Pro101V\0\0\0\0".to_vec();
bytes.extend(2u32.to_be_bytes());
bytes.extend([0x01, 0x01]);
bytes.extend(b"AmBs\0\0");

let file = AmosFile::parse(&bytes)?;
assert_eq!(file.family(), Family::Pro);
assert_eq!(file.body(), [0x01, 0x01]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The header says `AMOS Basic` or `AMOS Pro`. That is not the edition that saved
the file: AMOS Professional writes both. A file cut short gives a typed error
with both lengths.

The crate copies nothing and has no dependencies.

Source: the AMOS Professional loader and writer, `+Verif.s`, in the publisher's
released source (AOZ Studio, *AMOS Professional Official*).

## Licence

GPL-2.0-or-later.
