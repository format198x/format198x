# Changelog

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-tzx-v0.1.0...format198x-tzx-v0.2.0) - 2026-12-01

### Fixed

- *(tzx)* frame every TZX 1.20 block by the length the spec gives it
- *(tzx)* step over blocks newer than the crate by the extension rule
- *(tzx)* read a stop-tape block as the spec's fixed four bytes

### Refactor

- *(tzx)* [**breaking**] remove Error::UnknownBlock, which nothing returns

### Added

- Lossless, dependency-free decoding and encoding of the block stream shared
  by ZX Spectrum TZX and Amstrad CPC CDT images.

## [0.1.0] - 2026-08-28

- Initial graduation from Emu198x and Asm198x.
