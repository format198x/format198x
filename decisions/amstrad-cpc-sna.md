# The Amstrad CPC snapshot layout starts here

**Status:** Active, binding for `format198x-amstrad-cpc-sna`.

**Decided:** 2026-12-24.

Asm198x needs to write CPC snapshots for SjASMPlus's `SAVECPCSNA`. New formats
start in the project that will own them, so the layout starts here, with
Asm198x as its first consumer.

## What it owns

- The 256-byte header, versions 1 and 2, and the memory dump after it.
- The size rule: 64K or 128K, stated by the header and matched by the file.

## What it leaves out

- **What the registers mean to a machine.** Restoring a CPC from these fields is
  an emulator's work, and choosing start-up values is an assembler's.
- **Version 3.** It adds chunks after the memory, and the source below predates
  it. It is refused until its own source is held and a consumer needs it.
- **The Spectrum's `.sna`.** It shares only the file extension.

## Judgement calls

- **Every byte is kept**, the unused ones included, so a file writes back
  unchanged.
- **Version 1 has the version 2 fields too.** They are kept as stored, for the
  same reason, and mean nothing there.
- **A length that disagrees with the header is an error**, short or long.

## Evidence

The layout is from Marco Vieth's *CPCemu documentation* v1.6 beta (2001),
section 7.7.2, "Snapshot Files". Its author wrote CPCemu. The tests check each field against offsets written out from it by hand.

No other program checks the crate in CI yet, so it starts at level 0.
