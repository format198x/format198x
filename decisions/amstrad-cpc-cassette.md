# The Amstrad CPC cassette layout starts here

**Status:** Active, binding for `format198x-amstrad-cpc-cassette`.

**Decided:** 2026-12-23.

`build198x tape --machine amstrad-cpc` needs the layout the CPC's firmware uses
for files on cassette. It was first written inside Build198x, which should not
own a byte layout. New formats start in the project that will own them, so the
layout starts here, with Build198x as its first consumer. Asm198x is the likely
second: PasmoNext writes the same files with `--cdt`.

## What it owns

- Headers, data records, their sync bytes, checksums and trailer.
- How a file splits into blocks, and how blocks join into a file again.
- The leader, bit lengths and gaps, as numbers a caller turns into a tape.

## What it leaves out

- **The `.cdt` container.** `format198x-tzx` owns it. This crate gives bytes and
  timings, so it needs no dependency and suits any container or player.
- **Machine limits.** Which addresses `RUN"` can load at depends on the ROM, not
  the layout, so Build198x checks them. This crate only refuses a file that
  runs past 64 KB.
- **Other loaders.** Many commercial tapes use their own format after a first
  file like these. Each would be its own decision.

## Judgement calls

- **Damage is an error.** A segment that fails its checksum is reported, never
  returned as data.
- **The trailer is ignored when reading.** It holds nothing, and tapes differ in
  how much of it survives.
- **Bit lengths are the plain 2:1 ratio.** The ROM stretches ones and shortens
  zeros slightly to suit its recording circuit. That belongs to recording on
  real tape, not to the layout.

## Evidence

The layout is from Amstrad's *CPC464 Firmware* manual (1984), sections 8.1 to
8.4. The trailer length and the gaps were measured from tapes that a stock
CPC464 ROM saved in MAME 0.289. Those records are the test fixtures, and the
crate reproduces the machine-code file byte for byte.

By hand, it also read tapes from PasmoNext 0.1.3 and a homebrew game, Inufuto's
*Ascend*. Neither runs in CI, so the crate starts at level 0.
