# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-t64-v0.2.1...format198x-commodore-c64-t64-v0.3.0) - 2026-12-23

### Changed

- `encode` accepts any name that fits its field and does not end in a space, which
  is the padding.

### Fixed

- **Breaking:** names hold one character per PETSCII byte, so every name reads
  and writes back exactly. Punctuation and graphics used to read as `?`. Shifted
  letters are now U+00C1 to U+00DA, where they used to read as `A` to `Z`
  ([#277](https://github.com/format198x/format198x/issues/277)).

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-t64-v0.2.0...format198x-commodore-c64-t64-v0.2.1) - 2026-12-23

### Fixed

- Read files that start with `C64S tape file` or `C64S tape image file`, the
  signatures the C64S emulator wrote. They were refused
  ([#275](https://github.com/format198x/format198x/issues/275)).

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-t64-v0.1.0...format198x-commodore-c64-t64-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `T64EncodeError` has two new variants, `NoPrograms` and
  `EmptyProgram`. It and `T64ParseError` are now `#[non_exhaustive]`, so a
  `match` on either needs a wildcard arm.

### Fixed

- `encode` refuses a tape with no programs (`NoPrograms`) and a program with
  no data (`EmptyProgram`). Neither read back: the reader rejects an empty
  directory, and takes an entry whose end equals its start as a bad end
  address.
- `encode` refuses a tape or entry name that ends in a space (`InvalidName`),
  because the reader trims it.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-t64` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode T64 containers, recovering entries with bad end addresses.
- Encode programs as a T64 container.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## Emu198x [format-commodore-c64-t64-v0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-commodore-c64-t64-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Add C64 tape autoload and T64 import
