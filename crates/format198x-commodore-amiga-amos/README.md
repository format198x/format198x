# format198x-commodore-amiga-amos

Open **saved AMOS programs** from the Amiga in Rust.

AMOS BASIC saves a program as tokens, not text. This crate splits such a file
into its header, its tokenised body and the banks after it, then lists the
program as AMOS's editor shows it. It loses nothing. It does not read the banks.

```rust
use format198x_commodore_amiga_amos::{AmosFile, Lister, Record};

let mut bytes = b"AMOS Pro101V\0\0\0\0".to_vec();
bytes.extend(14u32.to_be_bytes());
bytes.extend([7, 1, 0x04, 0x76, 0, 6, 0, 0, 2, 0, b'a', 0, 0, 0]);
bytes.extend(b"AmBs\0\0");

let file = AmosFile::parse(&bytes)?;
let lister = Lister::default();
for record in file.records() {
    if let Record::Line(line) = record? {
        assert_eq!(lister.list(&line).to_bytes(), b"Print A");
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

A listing is in pieces, and each piece says which bytes it came from. Text from
the program keeps its bytes, so you choose the encoding. A command the crate
cannot name leaves a gap, and `is_complete` is then false. This happens with
extensions it has no table for.

The commands' names come from AMOS Professional. Creator 1.1 has the same names.
Easy AMOS 1.01 has two of its own, `Get Bob Palette` and `Tutor`, and
`Lister::for_edition(Edition::EasyAmos)` shows them. The crate does not guess the
edition: Easy AMOS writes `AMOS Basic V1.3` in the header, but we do not know
that no other edition does.

`Edition::has_command` says whether an edition has a command. Each edition
stands for the release we compared: Easy AMOS 1.01, AMOS The Creator 1.1 and
AMOS Professional 2.00. `Edition::commands` lists them, and `parameters` says what
each one takes, in the notation of AMOS's own table.

A program gives only an extension's slot number, so the crate names the five
supplied with AMOS Professional, in their usual slots.
`Lister::with_extensions` takes others. `OTHER_EXTENSIONS` has names for three:
AMOS 3D, from its released source; TOME, from its 1991 manual, for the 21 commands
that we have seen in programs; and the AMOS Club extension, from the source printed
in its newsletter.

Reading copies nothing, and the crate has no dependencies.

Source: the AMOS Professional loader and writer, `+Verif.s`, its tokeniser,
`+Token.s`, its editor's lister, `+Edit.s`, and its number routines, `+Lib.s`,
in the publisher's released source (AOZ Studio, *AMOS Professional Official*).

## Licence

GPL-2.0-or-later. The command names are from AMOS Professional, under the MIT
licence in `LICENSE-AMOS`.
