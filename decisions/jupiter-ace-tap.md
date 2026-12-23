# Jupiter Ace TAP is its own crate

**Status:** Active

**Decided:** 2026-12-23

## Decision

`format198x-jupiter-ace-tap` reads and writes the Jupiter Ace's TAP images. Its
first consumer is Emu198x's Jupiter Ace runtime, for `LOAD` from tape
(emu198x/emu198x#281).

It doesn't share code with `format198x-sinclair-zx-spectrum-tap`. The two look
alike, but the Ace's files leave out the flag byte and its parity doesn't cover
it, so a reader that accepted both would have to guess.

The crate stops at the file. The pulses, their lengths and the flag byte that
goes in front of each block belong to the machine, in Emu198x.

## Constraints a change must keep

- `decode` keeps every block as stored. Real dumps have blocks with bad parity
  or the wrong length, and the Ace's ROM, not this crate, refuses them.
- Only a block's length marks it as a header. `Header::parse` can't tell a
  header from 25 bytes of data, so a reader has to go by position.

## Evidence

- The ROM's save routine at `$1820` and load routine at `$18A7`.
- Bytes that ROM saved, in `tests/rom.rs`.
- All 190 files in TOSEC's Jupiter Ace TAP sets decode and encode back to the
  same bytes. 292 of 294 headers have good parity. The exceptions are bad
  dumps, and one Frogger that stores its blocks without parity.
