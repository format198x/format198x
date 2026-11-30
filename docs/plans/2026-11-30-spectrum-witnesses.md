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

## Verification

1. **TAP and TZX** (#134): passed locally against fuse-emulator-utils 1.4.3
   and in CI; do-nothing tools and crate mutations failed it.
2. **SNA, Z80 and SZX:** `snapdump` checks every register, IFF1 and IFF2,
   IM, border, paging, AY state and each RAM page's SHA-1; SZX adds T-states,
   `MEMPTR` and the halted flag. `snapconv`'s output decodes here to the same
   state and memory. Cases: SNA 48K and 128K; Z80 versions 1, 2 and 3 for a
   48K, a 128K and a +3, compressed and not; SZX for the same machines with
   pages at every deflate level and uncompressed. libspectrum compresses the
   SZX pages it writes, so the family's inflater reads zlib's output.
   Do-nothing tools fail all six checks. Mutations that failed them: SNA
   IX/IY swapped, 128K banks misordered; Z80 a run after a literal `$ED`, R
   bit 7 dropped, run counts one short; SZX IFFs swapped on write and on
   read, compressed pages flagged plain, the compression flag ignored. One
   mutation survived: swapping version 2's machine modes, because `snapconv`
   writes only version 3, so the Z80 version 1 and 2 readers had no witness.

   Follow-up: this crate now reads the same files `snapdump` reads and must
   report what it reports, field by field, and a new check, `z80-modes`,
   sweeps hardware modes 0 to 16, 127 to 129 and 255 in version 2 and 3
   headers. The sweep found a real bug: the crate read version 2 modes 7
   and up (+3, Pentagon, Scorpion, +2, +2A and the Timex machines) as
   unknown, though World of Spectrum's table says they can appear in either
   version, as libspectrum reads them. Mutations that now fail: the old
   version 2 table, version 2's modes 3 and 4 swapped, a version 2 header
   read as version 3, version 1 pages reordered, version 1 border bits
   shifted, version 1 R bit 7 dropped. Not comparable: SamRam (libspectrum
   loads it as a 48K), the Didaktik Kompakt (libspectrum refuses mode 11,
   and the check requires that), and byte 12 of `$FF`. Byte 37's "modify
   hardware" bit was not comparable either until 0.2.0 (#142) gave the
   crate a 16K machine and split interfaces out of `Machine`; the sweep
   now runs every mode with the bit clear and set.
3. **RZX:** `rzxdump` reads our uncompressed recordings: header, creator,
   snapshot and input blocks, and each frame's instruction count, `IN`
   count and repeat marker. `rzxtool -u` inflates our compressed recordings
   and writes our frames back, and the snapshot `rzxtool -e` extracts from
   them carries our registers and memory, read by `snapdump`. The compressed
   recordings `rzxtool` writes decode here, frames and snapshot. `rzxdump`
   does not print `IN` bytes, so those are checked through the round trips.
   `rzxcheck` verifies signatures only and is not used. Do-nothing tools
   fail all three checks. Mutations that failed them: repeat marker never
   written, reserved byte moved after the T-states, snapshot length one
   short, repeats read as no inputs, T-states read a byte early.
4. **Spectrum BASIC:** the ROM LIST cases (`tests/fixtures/rom-list`,
   captured from the genuine 48K ROM), tokenised by `tokenise_listing` and
   listed by `listbasic`, list as the ROM listed them. For the other
   direction zmakebas 1.2b (Ubuntu's `zmakebas`) is the independent
   tokeniser: it drops typed spaces the ROM's editor keeps, so its bytes are
   not compared with ours; instead this crate lists zmakebas's programs (the
   LIST cases and a `DEF FN` program) exactly as `listbasic` does.
   `listbasic` prints no hidden numbers; `tests/rom_numbers.rs` checks
   those against the ROM. The AST route, `tokenise`, is not witnessed.
   Do-nothing tools fail both checks. Mutations that failed them: `<=` and
   `>=` swapped in the tokeniser; hidden numbers skipped a byte short and
   `STEP` named `NEXT` in the lister.
