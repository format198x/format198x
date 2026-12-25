# The reader for saved AMOS programs starts here

**Status:** Active, binding for `format198x-commodore-amiga-amos`.

**Decided:** 2026-12-23, and its first step on 2026-12-25.

AMOS saves programs as tokens. Lang198x analyses AMOS source and needs to open
those files, but it owns languages, not file formats. New formats start in the
project that will own them, so the reader starts here, with Lang198x as its
first consumer. No family project had one to move.

## What it owns

- The header text, the body's length, the body and the banks after it.
- Later, how the body's lines and tokens are framed, and the listing they make.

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
- **Nothing unknown is dropped or guessed at.** This binds the later steps too:
  a token the reader does not know keeps its bytes and its place, and the
  listing says it is incomplete.

- **A line ends where its length says.** Its last two bytes are its end, even
  when they are not zero. Three real programs need this.
- **A procedure stored as machine code, or locked, is stepped over by its
  length**, which must lead to an `End Proc` line. Locked procedures stay
  locked: their authors chose to hide them.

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

No other program checks the crate in CI, so it starts at level 0.
