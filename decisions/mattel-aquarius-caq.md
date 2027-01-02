# Mattel Aquarius CAQ is its own crate

**Status:** Active

**Decided:** 2027-01-02

## Decision

`format198x-mattel-aquarius-caq` reads and writes the `.caq` images that
Aquarius emulators use for cassettes. Its first consumer is Emu198x's Aquarius
runtime, for `CLOAD` and `CSAVE` (emu198x/emu198x#313).

The crate stops at the bytes. The bits, their lengths and the silence between
recordings belong to the machine, in Emu198x.

## Judgement calls

- **A file can hold several recordings.** The files I found hold one each, but
  a tape can hold many, and the ROM skips programs by name to reach the one it
  wants.
- **An array is everything up to the next recording.** Nothing on the tape
  gives its length. At most 15 closing zeros are dropped, because that is how
  many the ROM writes, and an array can end in zeros of its own. Some tools
  write more, and the rest then stay with the array. That does no harm, since
  the ROM reads only what its `DIM` asks for.
- **Writing checks itself.** An array can hold bytes that look like a new
  recording. `write_caq` reads back what it wrote, and refuses tapes that would
  come back different.

## Constraints a change must keep

- A leader is found as the ROM finds it: six `$FF` bytes or more, then a zero.
- A program ends at the tenth zero in a row, as it does for the ROM.
- After `######`, a leader of exactly twelve `$FF` bytes and a zero means a
  program with that name. An array of `$FF` bytes is longer or shorter than that,
  except for one of twelve, which `write_caq` refuses.

## Evidence

- The ROM's routines (revision S2): the leader at `$1BBC` and `$1BCE`, `CSAVE`
  at `$1C08`, `CLOAD` at `$1C2C`, the program's end at `$1D51`, and both array
  commands at `$0C62`.
- A program and an array that ROM saved, in `tests/rom.rs`.
- Six files of four homebrew games from 2023, which aren't committed because
  they state no licence. All read, and read the same after a write. Three are
  written back byte for byte. The other three end in a different number of zeros.
- MAME 0.289's `.caq` reader, which plays the file's bytes with nothing before
  or after them.
