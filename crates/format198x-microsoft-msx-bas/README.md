# format198x-microsoft-msx-bas

Turn an **MSX BASIC** listing into the bytes an MSX stores, and back, in Rust.

A numbered text listing goes in, and the program comes out as BASIC keeps it in
memory. The crate also lists a stored program the way the machine's own `LIST`
does. It has no dependencies.

```rust
use format198x_microsoft_msx_bas::{list, tokenise};

let program = tokenise("10 print \"HELLO\"\n20 goto 10\n")?;
assert_eq!(list(&program.bytes)?, ["10 PRINT \"HELLO\"", "20 GOTO 10"]);
# Ok::<(), format198x_microsoft_msx_bas::ListingError>(())
```

`lex_line` splits a line into keywords, numbers and strings, each with its place
in the source, for tools that check or colour listings.

## What it handles

- **Keywords inside names.** MSX BASIC needs no spaces, so it reads `TOTAL` as
  `TO` and `TAL`. This crate does the same.
- **Numbers**, whole and real, in decimal, `&HFF` and `&O17`, rounded as the
  machine rounds them. `&B1010` is kept as typed, because BASIC reads it when
  the program runs.
- **Line numbers** after GOTO, GOSUB, THEN, RESTORE and the like.
- **`CALL` and `_` commands**, such as `_FORMAT`.
- **The MSX's own characters** in strings, remarks and DATA, such as `£`, `é`,
  `♥` and `█`. They are the ones on machines sold in most of Europe. Machines
  sold in Japan, Korea and Brazil show others for the same codes.

It does not check that a program makes sense: the machine stores a mistake as
readily as a good line, and reports it when the program runs. It does refuse a
number too big or too small to hold, which the machine reports as `Overflow`.

`LIST` does not always show what was typed. It adds `!` or `#` to a number that
needs it, and lists `1D-5` as `1E-05`. It also stops after 255 characters.

## Evidence

The tests compare 460 lines, stored and listed, with what the ROM of a Toshiba
HX-10 did with them: [how they were captured](tests/fixtures/rom/README.md). The
rules come from that ROM. Sony's HB-75P, HB-10P and HB-F700P and Panasonic's
CF-3300 have the same code for storing and listing lines, byte for byte. The
HB-F700P is an MSX2.

## Licence

GPL-2.0-or-later.
