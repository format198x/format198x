# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-d64-v0.1.1...format198x-commodore-c64-d64-v0.2.0) - 2026-12-23

### Added

- Read and write 40-track images, with or without error information. New disks
  still have 35 tracks ([#279](https://github.com/format198x/format198x/issues/279)).

### Changed

- **Breaking:** `sectors_in_track` accepts tracks 36 to 40. Reading one from a
  35-track image is still an error.
- `master` accepts any name of up to 16 such characters that does not end in the
  padding, `$A0`, and any two as the disk ID.

### Fixed

- **Breaking:** names hold one character per PETSCII byte, so every name reads
  and writes back exactly. Punctuation and graphics used to read as `?`. Shifted
  letters are now U+00C1 to U+00DA, where they used to read as `A` to `Z`
  ([#277](https://github.com/format198x/format198x/issues/277)).
- **Breaking:** spaces before a name's padding are kept, because they are part of
  the name.
- **Breaking:** `parse_directory` lists entries with no data, which some disks use
  as separators. Their start track is 0, and `extract_first_prg` passes over them
  ([#278](https://github.com/format198x/format198x/issues/278)).

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-d64-v0.1.0...format198x-commodore-c64-d64-v0.1.1) - 2026-12-10

### Fixed

- Writing refuses a disk or file name that ends in a space, with the existing
  `InvalidName` error. The reader trims trailing spaces, so the name could not
  read back the same.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-d64` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Read the BAM, directory and PRG file chains of standard D64 images, with or without error info.
- Read and write single sectors in place.
- Master a freshly formatted disk (DOS format `A`) holding PRG files.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-commodore-c64-d64-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Tighten 1541 IEC behavior and trace helpers
- Add C64 D64 container import support
