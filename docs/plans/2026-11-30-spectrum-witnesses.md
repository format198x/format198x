# Spectrum witnesses: Fuse's utilities

Approved 2026-11-30, following `2026-11-30-next-witnesses.md`. Fuse's
command-line utilities (`fuse-emulator-utils`, on libspectrum, packaged by
Ubuntu) read and convert most of the Spectrum formats here, so they witness
several crates. One PR per group, each verified before the next. Locally the
tools run from a Docker image; CI installs the Ubuntu package.

1. **TAP and TZX.** TAP: `tzxlist` lists our tapes with each block's length
   and a checksum verdict, including a deliberately damaged one; a TAP taken
   through `tapeconv` to TZX and back must come back byte for byte. TZX:
   `tzxlist` lists our blocks' types and data lengths; the TZX `tapeconv`
   rewrites decodes here with the types `tzxlist` reports and our data
   intact. libspectrum rewrites some blocks (a pause becomes a pure tone), so
   whole TZX files are not compared. Raise both to level 1.
2. **SNA, Z80 and SZX.** `snapconv` converts between all three, so each
   format's writer is checked against libspectrum's reader and the reverse,
   by comparing registers and memory.
3. **RZX.** `rzxtool` writes RZX, `rzxdump` and `rzxcheck` read it.
4. **Spectrum BASIC.** `listbasic` lists our tokenised programs. Find an
   independent tokeniser for the other direction, or record an exemption.

Each step: passes locally and in CI; a do-nothing tool fails it; one
deliberate mutation of the crate fails it.
