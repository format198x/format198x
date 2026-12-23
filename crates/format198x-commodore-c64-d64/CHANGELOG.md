# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-d64-v0.1.1...format198x-commodore-c64-d64-v0.2.0) - 2026-12-23

### Fixed

- *(commodore)* [**breaking**] keep every byte of a disk or T64 name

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
