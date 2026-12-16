# format198x-acorn-bbc-micro-bas

Turn a **BBC BASIC** listing into the bytes a BBC Micro stores, and back, in
Rust.

It follows BASIC II, the version in most Model B machines. A numbered text
listing goes in, and the program comes out as `SAVE` would write it. The
crate also lists a stored program the way the machine's own `LIST` does. It
has no dependencies.

```rust
use format198x_acorn_bbc_micro_bas::{list, tokenise};

let program = tokenise("10 PRINT \"HELLO\"\n20 GOTO 10\n")?;
assert_eq!(
    list(&program.bytes)?,
    ["   10 PRINT \"HELLO\"", "   20 GOTO 10"]
);
# Ok::<(), format198x_acorn_bbc_micro_bas::ListingError>(())
```

`lex_line` splits a line into keywords, names, numbers and strings, each with
its place in the source, for tools that check or colour listings.

## What it handles

- **Abbreviations:** `P.` is stored as PRINT, choosing the keyword the machine
  would choose.
- **Names that start with a keyword:** `TIMER` and `PROCerror` are names.
- **Line numbers** after GOTO, GOSUB, THEN, RESTORE and the like, in their
  four-byte stored form.
- **Star commands:** everything after a `*` that starts a statement is kept as
  typed.
- **`£`:** write it as `£` or as a backtick, which is the same BBC character.

It does not check that a program makes sense: the machine stores a mistake as
readily as a good line, and reports it when the program runs. Other versions
of BBC BASIC, and the assembler's contents, are not treated specially.

## Evidence

The tests compare 583 lines, stored and listed, with what a Model B's own
BASIC II ROM did when they were typed in:
[how they were captured](tests/fixtures/rom/README.md). The rules come from
that ROM and from Mark D. Plumbley, *The BASIC ROM User Guide for the BBC
Microcomputer and Acorn Electron* (Adder Publishing, 1984).

## Licence

GPL-2.0-or-later.
