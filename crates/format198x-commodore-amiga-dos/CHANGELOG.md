# Changelog

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-dos-v0.1.1...format198x-commodore-amiga-dos-v0.1.2) - 2026-12-23

### Added

- *(commodore-amiga-adf)* write names with accented letters

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-dos-v0.1.0...format198x-commodore-amiga-dos-v0.1.1) - 2026-12-23

### Fixed

- `VolumeWriter::open` finds the bitmap where the root block says it is, and
  refuses a volume whose bitmap is marked invalid, missing or damaged.
- Blocks are cleared before they are reused, so a new entry cannot inherit links
  from a deleted one.

## [0.1.0]

- Write a classic AmigaDOS OFS or FFS volume into a caller-provided slice of
  512-byte blocks. ADF and HDF use this writer for directories, files, bitmap
  allocation and checksums.
