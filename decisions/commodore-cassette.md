# The Commodore cassette layout starts here

**Status:** Active, binding for `format198x-commodore-cassette`.

**Decided:** 2026-12-23.

`build198x tape --machine commodore-c64` needs the layout the C64's KERNAL uses
for programs on cassette. New formats start in the project that will own them,
so this one starts here, with Build198x as its first consumer.

## What it owns

- Headers, the two copies of each block, countdown bytes, parity and checksums.
- The three pulse lengths, the leaders and the gap.

## What it leaves out

- **The `.tap` container.** `format198x-commodore-c64-tap` owns it. Both crates
  use pulse lengths in clock cycles, so neither needs the other.
- **Machine limits.** Where a program can load depends on the machine, so
  Build198x checks it. This crate only refuses a program that runs past 64 KB.
- **Sequential files and fast loaders.** Each would be its own decision.

## Judgement calls

- **The name is Commodore's, not the C64's.** The VIC-20 and PET use closely
  related tapes, and could add their own timings here. Only the C64 is tested,
  so only its timing is offered.
- **Each program is a result of its own.** Commercial loaders often give a
  length that is not the program's, and that should not hide the others.
- **One intact copy is enough, and two damaged ones are an error.** The KERNAL
  can also mend one copy from the other. That matters for old tapes, and nothing
  that uses this crate reads those yet.
- **Speed is measured from each leader**, as the KERNAL does, because tape decks
  vary.
- **Nothing follows the second copy**, because that is what the ROM recorded.
- **Pulses are rounded to 8 cycles**, the unit of a `.tap` byte. The ROM's own
  vary by more than that.

## Evidence

The layout is described in *COMPUTE!'s VIC-20 and Commodore 64 Tool Kit: Kernal*
(1984). The leaders, gap and pulse lengths were measured from two programs a
stock C64 ROM saved in MAME. One is the test fixture, and the crate writes the
same pulses in the same order. A tape the crate wrote loads through the C64 ROM
in Emu198x and MAME.

By hand, it also read 252 tapes sampled from a private set of commercial games.
Of 1,488 blocks, 1,481 were intact. Six tapes had none, because they hold only a
fast loader's data. Those tapes don't run in CI, so the crate starts at level 0.
