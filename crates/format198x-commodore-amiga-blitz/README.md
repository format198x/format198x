# format198x-commodore-amiga-blitz

Open **saved Blitz Basic 2 programs** from the Amiga in Rust.

Blitz Basic 2 saves a program with a number in place of each command. This crate
finds those numbers and lists the program as the editor shows it. It loses nothing.

```rust
use format198x_commodore_amiga_blitz::{Program, Version};

let program = Program::new(b"\x80\x16 i=1 \x80\x18 10\0\x80\x17\0");
let mut text = Vec::new();
for line in program.lines() {
    let listing = line.list(Version::BlitzBasic2_10);
    assert!(listing.is_complete());
    text.extend(listing.to_bytes());
    text.push(b'\n');
}
assert_eq!(text, b"For i=1 To 10\nNext\n");
```

A listing is in pieces, and each piece says which bytes it came from. A command that
the crate cannot name is shown as its number, such as `?$9B01?`, and `is_complete` is
then false. This happens with libraries that did not come with Blitz Basic 2.

The names are those of version 2.10, with the libraries on its first disk. The file
does not say which version saved it, or which libraries were installed. Someone
else's library can use the same numbers, so a name can be wrong for such a program.

`Version::commands` lists the commands. Each has its number, its name, and the types
of value that it takes, as the library file gives them.

The file has no mark to say what it is. Any bytes make a program, and one saved as
plain text reads as a program without commands.

The crate does not read the `.xtra` file that the editor saves beside a program, and
it does not write programs. Reading copies nothing, and it has no dependencies.

Source: the editor's `readline` and `detok`, in the released source of Blitz Basic 2
(Mark Sibly and Simon Armstrong, `src215/ted.s`). We read that source to learn the
format, and copied nothing from it. The commands' names, numbers and types of value
come from the compiler and libraries of Blitz Basic 2.10 (Acid Software, 1995).

## Licence

GPL-2.0-or-later.
