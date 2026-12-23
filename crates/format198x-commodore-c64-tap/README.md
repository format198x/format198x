# format198x-commodore-c64-tap

Read and write **Commodore TAP datasette pulse images** in Rust.

A Commodore TAP (`C64-TAPE-RAW` or `C16-TAPE-RAW`) stores the datasette's pulse lengths, in short one-byte or extended three-byte form. The crate reads them as durations in machine cycles and writes them back. In version 2, used for C16 and Plus/4 tapes, each length is half a wave and not a whole pulse. The crate is dependency-free and returns typed errors for malformed input. `encode_tap` writes the version the image names (0, 1 or 2) and refuses what that version cannot hold exactly: a pulse of zero cycles, a pulse of 2^24 cycles or more, any other version, and, in version 0, any pulse that is not a multiple of 8 from 8 to 2040 (or 2048, which version 0 stores as a zero byte).

## Provenance

Graduated from Emu198x's `format-commodore-c64-tap` crate (emu198x/emu198x@63fac19e77), whose history of 7 commits stays in that repository.

## Licence

GPL-2.0-or-later.
