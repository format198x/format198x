# format198x-amstrad-cpc-bas

Turn an **Amstrad CPC BASIC** listing into the bytes a CPC stores, and back,
in Rust.

It follows both versions of Locomotive BASIC: 1.0 in the CPC 464, and 1.1 in
the 664 and 6128. A numbered text listing goes in, and the program comes out
as BASIC keeps it in memory. The crate also lists a stored program the way the
machine's own `LIST` does. It has no dependencies.

```rust
use format198x_amstrad_cpc_bas::{Basic, list, tokenise};

let program = tokenise(Basic::V1_0, "10 print \"HELLO\"\n20 goto 10\n")?;
assert_eq!(
    list(Basic::V1_0, &program.bytes)?,
    ["10 PRINT \"HELLO\"", "20 GOTO 10"]
);
# Ok::<(), format198x_amstrad_cpc_bas::ListingError>(())
```

`lex_line` splits a line into keywords, names, numbers and strings, each with
its place in the source, for tools that check or colour listings.

## Which version?

BASIC 1.1 adds `FILL`, `FRAME`, `MASK`, `CURSOR`, `GRAPHICS`, `COPYCHR$` and
`DERR`. BASIC 1.0 takes those as names. A program that uses none of them runs
on every CPC, whichever version you choose, with one exception: 1.0 does not
understand `=<`, so write `<=`.

## What it handles

- **Names that start with a keyword:** `TOTAL` and `PRINTER` are names.
- **Numbers**, whole and real, in decimal, `&FF` and `&X101`. Reals are rounded
  as the machine rounds them, to the last bit.
- **Line numbers** after GOTO, GOSUB, THEN, RESTORE and the like.
- **`|` commands**, such as `|DIR`.
- **`£`** in strings and remarks. Other characters outside ASCII are refused.

It does not check that a program makes sense: the machine stores a mistake as
readily as a good line, and reports it when the program runs. It does refuse a
number too big to hold, which the machine reports as `Overflow`. It does not
read programs saved with the CPC's protection.

A real CPC's `LIST` goes wrong on a remark or DATA that ends in `|`: it runs on
into the next line. This crate stops where the line does.

## Evidence

The tests compare 450 lines, stored and listed, with what the ROMs of a CPC 464
and a CPC 6128 did with them:
[how they were captured](tests/fixtures/rom/README.md). The rules come from
those ROMs, and from Brückmann, Englisch, Gerits and Steigers, *La Bible du CPC 6128*
(Micro Application, 1985), which maps the 6128's.

## Licence

GPL-2.0-or-later.
