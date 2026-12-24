# The ZX Spectrum Next program layout starts here

**Status:** Active, binding for `format198x-specnext-zx-spectrum-next-nex`.

**Decided:** 2026-12-24.

Asm198x writes NEX files for SjASMPlus's `SAVENEX`, from a small writer of its
own that has no loading screens. New formats start in the project that will own
them, so the layout starts here, with Asm198x as its first consumer.

## What it owns

- The 512-byte header, V1.0 to V1.3.
- The palette, loading screens, copper code and banks, and the order they are
  stored in.
- The V1.3 checksum.

## What it leaves out

- **What the program does with the machine.** Loading a NEX file is a loader's
  or an emulator's work.
- **Making a screen.** Turning a picture into Layer 2 bytes and a palette is
  for whoever writes the file.

## Judgement calls

- **V1.3 is included, though it is unofficial.** The Next's own loader stops at
  V1.2, but SjASMPlus writes V1.3 and the SpecNext Wiki documents it.
- **What real files get wrong is kept.** The loader takes any flag but 0 for a
  bank and never reads their number, and programs in the Next's distribution
  and with the CSpect emulator have a wrong number, or flags of 255. Both are
  kept, so a file writes back unchanged.
- **A wrong checksum is kept, and said to be wrong.** SjASMPlus 1.24.0 takes
  the header as it was when the file was opened, so its files do not match the
  rule on the wiki. The crate works out the right one, and keeps another if it
  is given one.
- **Header bytes a version does not use must be 0.** The wiki asks for that,
  and no file tried breaks it.

## Evidence

The header to offset 142, and the blocks of V1.0 to V1.2, are from the source of
Jim Bagley's `.nexload` v18 (2024), in the ZX Spectrum Next distribution. The
order of the banks and all of V1.3 are from the SpecNext Wiki's "NEX file
format" and "Alternative NEX file formats" pages. The tests check each field
against offsets written out from them by hand.

On 24 December 2026, 75 files were read and written back unchanged: 40 from
SjASMPlus 1.24.0, with every kind of loading screen, and 35 programs by others,
21 of them from the Next's distribution. None of those 35 is V1.3. Those files
are not in CI, so the crate starts at level 0.
