# format198x-commodore-amiga-amos

Open **saved AMOS programs** from the Amiga in Rust.

AMOS BASIC saves a program as tokens, not text. This crate splits such a file
into its header, its tokenised body and the banks after it, then reads the
body's lines and tokens. It loses nothing. It does not yet name the commands,
and it does not read the banks.

```rust
use format198x_commodore_amiga_amos::{AmosFile, Record};

let mut bytes = b"AMOS Pro101V\0\0\0\0".to_vec();
bytes.extend(6u32.to_be_bytes());
bytes.extend([3, 1, 0x04, 0x76, 0, 0]);
bytes.extend(b"AmBs\0\0");

let file = AmosFile::parse(&bytes)?;
for record in file.records() {
    if let Record::Line(line) = record? {
        println!("{} tokens at byte {}", line.tokens().count(), line.offset());
    }
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

The header says `AMOS Basic` or `AMOS Pro`. That is not the edition that saved
the file: AMOS Professional writes both. A file cut short gives a typed error
with both lengths.

A procedure stored as machine code, or locked by its author, is one record that
keeps its bytes. The crate does not unlock it. Damage gives an error with its
position, and the rest of the body stays available, unread.

The crate copies nothing and has no dependencies.

Source: the AMOS Professional loader and writer, `+Verif.s`, and its tokeniser,
`+Token.s`, in the publisher's released source (AOZ Studio, *AMOS Professional
Official*).

## Licence

GPL-2.0-or-later.
