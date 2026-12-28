# format198x-commodore-c64-tap

Read and write **Commodore TAP datasette pulse images** in Rust.

A Commodore TAP (`C64-TAPE-RAW` or `C16-TAPE-RAW`) stores the datasette's pulse lengths, in short one-byte or extended three-byte form. The crate reads them as durations in machine cycles and writes them back. In version 2, used for C16 and Plus/4 tapes, each length is half a wave.

Some version 1 VIC-20 tapes begin with an extended zero-cycle pulse. The reader keeps that first pulse and the writer emits the same four bytes (`00 00 00 00`).

The crate is dependency-free and returns typed errors for malformed input. `encode_tap` writes the version the image names (0, 1 or 2). It refuses zero-cycle pulses outside the start of a version 1 image, pulses of 2^24 cycles or more, and unsupported versions. Version 0 represents multiples of 8 from 8 to 2040 and stores 2048 cycles as a zero byte.

## Provenance

Graduated from Emu198x's `format-commodore-c64-tap` crate (emu198x/emu198x@63fac19e77), whose history of 7 commits stays in that repository.

## Licence

GPL-2.0-or-later.
