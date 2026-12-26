# The reader for saved AMOS programs starts here

**Status:** Active, binding for `format198x-commodore-amiga-amos`.

**Decided:** 2026-12-23, and its first step on 2026-12-25.

AMOS saves programs as tokens. Lang198x analyses AMOS source and needs to open
those files, but it owns languages, not file formats. New formats start in the
project that will own them, so the reader starts here, with Lang198x as its
first consumer. No family project had one to move.

## What it owns

- The header text, the body's length, the body and the banks after it.
- How the body's lines and tokens are framed, and the listing they make.

## What it leaves out

- **The meaning of the program.** Lang198x chooses the text encoding and the
  language profile, and parses the listing. There is no syntax tree here.
- **Writing, compiling or running a program.**
- **The edition that saved a file.** The header names one of two families, and
  AMOS Professional writes both.

## Judgement calls

- **A file is recognised as AMOS's own loader does it:** by its first 10 bytes
  for `AMOS Basic`, or 8 for `AMOS Pro`. The rest of the header is kept, and
  any value is accepted.
- **Banks are kept unread.** Anything after the body is accepted, even nothing.
- **A body that runs past the end is an error**, never a shorter body.
- **Nothing unknown is dropped or guessed at.** A token the reader does not know
  keeps its bytes and its place, and the listing says it is incomplete.
- **A line ends where its length says.** Its last two bytes are its end, even
  when they are not zero. Three real programs need this.
- **A procedure stored as machine code, or locked, is stepped over by its
  length**, which must lead to an `End Proc` line. Locked procedures stay
  locked: their authors chose to hide them.
- **Easy AMOS, AMOS and AMOS Professional are separate editions, and the caller
  chooses.** This replaces an earlier decision that one table serves them all.
  The tables nest: a command has the same code in every edition that has it.
  AMOS The Creator 1.1 has the first 633 of Professional's, up to `$23C4`. Easy
  AMOS 1.01 has the first 658, up to `$2562`. Easy AMOS also has two names of
  its own: `Get Bob Palette`, which Professional calls `Get Sprite Palette`, and
  `Tutor`, which Professional lists as a row of backslashes.
- **Without a choice, the listing shows Professional's names.** The crate does not
  guess. Easy AMOS writes `AMOS Basic V1.3` in the header, but we do not know
  that no other edition does.
- **An edition means the release we compared.** Another release of it, such as
  AMOS 1.3, can have more commands. Extension names are the same for all three.
- **The lister is the editor's, in `+Edit.s`.** `+Token.s` has another copy, which
  adds a space before `Abs` and `Int`. Versions up to 0.1.3 followed that copy.
  The editors of Professional 2.00, Creator 1.1 and Easy AMOS 1.01 show no space.
- **Extension names go by slot**, and the caller can replace them. A program
  does not say which extension was in a slot. The names for AMOS 3D, TOME and
  the AMOS Club extension are kept apart, and are used only if the caller asks.
- **The listing has the editor's default letter case.** Commands have capital
  initials and names are in capitals.
- **Decimals follow AMOS's own arithmetic**, rounding errors included, because
  the text has to be what AMOS shows.
- **The listing differs from AMOS in three cases**, where AMOS's text is an
  accident. It ignores the junk that can end an `End Proc` line, which AMOS
  lists as a command. It keeps the digits of a hexadecimal or binary number that
  has no command before it, which AMOS drops. And for some numbers under about
  1E-17, AMOS can add a digit left over from the number it listed before.
- **Double-precision numbers follow AMOS too**, slips included: 1E20 is listed as
  `1e+020.0`. We first left these out, thinking that AMOS used the Amiga's maths
  library for them. It has its own routine. On 2026-12-26 our text matched that
  routine's for 55,376 numbers.

## Evidence

The layout is from the AMOS Professional loader and writer, `+Verif.s` in the
publisher's released source (AOZ Studio, *AMOS Professional Official*), lines
4349–4353, 4817–4867 and 4992–5044. Lang198x's
[pinned sources](https://github.com/lang198x/amos/blob/main/specifications/native-import/sources.json)
give the commit and hashes.

On 2026-12-25 the crate read 618 different programs from AMOS disk images,
from Creator 1.1 to Professional 2.00. It split 616 of them, each with `AmBs`
where its banks start. It refused the other two as cut short, and other disks
hold longer copies of both. The programs are not ours to include.

The same day, `scripts/amos-lister.py` ran AMOS Professional's own lister,
assembled from that source, on an emulated 68000. The crate gave the same text
for all 77,467 different lines from those programs in which every token has a
name, apart from nine that end in junk. The other 548 lines use extensions we
have no table for. It also gave the same text for 313,268 decimals.
`tests/listings.tsv` holds 1,861 made-up lines with AMOS's text, and CI compares
the crate with them.

That run used the copy of the lister in `+Token.s`. On 2026-12-26 we ran the
editor's own copy over the same lines and our made-up ones. The two differ only
in the space before `Abs` and `Int`.

The same day we compared the listing with text saved by three real editors, and
[Lang198x keeps the record](https://github.com/lang198x/amos/tree/main/corpus/editions/listing).
Every line matches in Professional 2.00 and Creator 1.1. In Easy AMOS 1.01 every
line matches except those that use its two different names.
