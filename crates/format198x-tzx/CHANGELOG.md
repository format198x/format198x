# Changelog

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-tzx-v0.2.0...format198x-tzx-v0.2.1) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-tzx-v0.1.0...format198x-tzx-v0.2.0) - 2026-12-01

### Fixed

- Frame every block in TZX 1.20 by the length the specification gives it,
  and step over any newer block by the extension rule: every block added
  after 1.00 starts with a 32-bit length of the rest of its body. `decode`
  used to refuse any ID it did not list, so tapes with generalised data
  (`$19`), CSW recording (`$18`) or C64 data (`$16`) blocks failed to
  decode: 147 of the 29,533 distinct tapes in TOSEC's Spectrum TZX sets.
- Read `$2A` (stop the tape in 48K mode) as a fixed four bytes and `$2B`
  (set signal level) as a fixed five, as the specification does. `decode`
  used to read their length fields, so a tape whose authoring tool wrote
  the wrong value there lost the start of its next block.
- Read `$16` and `$17` (C64 data, deprecated in 1.20) by the extension
  rule. The specification's formula for them counts the length field
  itself, but the one TOSEC tape with such blocks does not: each block's
  own data length comes to the field's value plus four.
- Read a tape whatever version it declares, as libspectrum does. `decode`
  used to refuse a major version above 1, which turned away 11 TOSEC tapes
  that declare 10.1 (probably 1.10 with its bytes swapped) but are
  otherwise ordinary 1.x tapes. The declared version is still in
  `Tzx::version` for a caller that wants to judge it.

### Breaking changes

- `Error::UnknownBlock` is removed. Every block ID is now framed, so
  neither `decode` nor `Block::new` can fail that way. A caller that used
  that refusal to reject tapes it cannot play should now check block IDs
  itself.
- `Error::UnsupportedVersion` is removed, since `decode` no longer refuses
  a file for its version. Check `Tzx::version` instead.

## [0.1.0] - 2026-08-28

- Initial graduation from Emu198x and Asm198x.

### Added

- Lossless, dependency-free decoding and encoding of the block stream shared
  by ZX Spectrum TZX and Amstrad CPC CDT images.
