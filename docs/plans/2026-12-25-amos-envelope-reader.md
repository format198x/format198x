# Read the outside of a native AMOS file

**Status:** approved on 2026-12-25, and built as written.

AMOS saves programs as tokens, not text, so no family tool can open one. This
plan covers the first step only: a crate that splits a saved program into its
header, program body and banks without losing a byte. It does not read tokens.

The [native import proposal](https://github.com/lang198x/amos/tree/main/specifications/native-import)
sets the boundary and the four stages. This is stage 1. Its placement was
approved on 2026-12-23: the crate starts here, and Lang198x is its first
consumer.

## The layout

| Offset | Size | Field |
|---|---|---|
| 0 | 16 | Header text, starting `AMOS Basic` or `AMOS Pro` |
| 16 | 4 | Length of the body, high byte first |
| 20 | that length | Tokenised program |
| after it | the rest | Banks, starting `AmBs` and a count |

The source is the AMOS Professional loader and writer, `+Verif.s` in the
publisher's released source, lines 4349–4353, 4817–4867 and 4992–5044. The
[pinned copies](https://github.com/lang198x/amos/blob/main/specifications/native-import/sources.json)
give the commit and hashes. The loader compares only the first 10 bytes for
`AMOS Basic`, or 8 for `AMOS Pro`, and so will we.

## What real files do

On 2026-12-25 I checked every program that could be read from 129 AMOS disk
images: Creator 1.1 to 1.35, Easy AMOS, Professional 1.00 to 2.00, the
compilers, AMOS 3D and other people's disks. Twelve images were damaged and
gave only some of their files. That left 618 different programs.

- **616 fit the layout.** Each has `AmBs` straight after the body, and its
  banks end exactly where the file does.
- **The other two are cut short.** Their body length runs past the end of the
  file. Another disk holds a longer copy of each.
- **The header has 18 forms**, such as `AMOS Basic V1.00`,
  `AMOS Basic v134 ` and `AMOS Pro101V`. Programs on one edition's disks have
  headers from several versions, so the header does not say which edition
  saved a file.
- **The largest is 270,504 bytes.**

The files are not ours to publish. The check is recorded here, not run in CI.

## The crate

`format198x-commodore-amiga-amos`, with no dependencies.

```rust
pub enum Family { Basic, Pro }

pub struct AmosFile<'a> { /* borrows the input */ }

impl<'a> AmosFile<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ParseError>;
    pub fn family(&self) -> Family;
    pub fn header(&self) -> &'a [u8; 16];
    pub fn body(&self) -> &'a [u8];
    pub fn banks(&self) -> &'a [u8];
}

#[non_exhaustive]
pub enum ParseError {
    NotAmos,
    TooShort { len: usize },
    BodyPastEnd { declared: u32, available: usize },
}
```

- **It borrows and never copies**, so it needs no size limit. Limits come with
  stage 2, which will build a listing.
- **`family` is only what the loader tests.** It is not an edition or a version.
- **`banks` is unread.** An unexpected start, or nothing at all, is kept and is
  not an error, because this step does not read banks.
- **A file cut short is an error** that gives both lengths. Nothing is guessed.
- **There is no writer.** Header, length, body and banks still account for every
  byte, and a test checks that.

## Tests

- Small files written by hand: each family, an empty body, no banks, an unknown
  bank mark, and `AmBs` inside the body, which must not end it.
- Every truncation of the first 20 bytes, a body one byte too long, and the
  largest possible length.
- A fuzz target that joins the parts back together and compares them with the
  input.

It starts at evidence level 0, with the decision record moved here from the
AMOS repository.

## Order of work

1. The crate, its tests, fuzz target and decision record, in one pull request.
2. First release. A new crate's first version is published by hand, and then
   needs a Trusted Publisher on crates.io.
3. In `lang198x-amos`, an `inspect` command that prints the family, the header
   and the three ranges. It reads one file and writes nothing.

## Left for stage 2

Reading the program itself. Walking the body by each line's length reaches the
end exactly in 600 of the 616 programs. The other 16 need explaining first.
In five, the walk stops at a zero length within the first few hundred bytes,
with nearly the whole body still to come. The proposal expects closed
procedures to need their own route, which may be the cause; that is not
checked. The rest miss the end by at most 78 bytes.
