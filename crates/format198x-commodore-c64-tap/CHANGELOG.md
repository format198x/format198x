# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.2.0...format198x-commodore-c64-tap-v0.2.1) - 2026-12-11

### Fixed

- *(commodore-c64-tap)* write the TAP version the image names

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.1.0...format198x-commodore-c64-tap-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `encode_tap` returns `Result<Vec<u8>, TapEncodeError>`
  instead of `Vec<u8>`. `TapEncodeError` is new; it and `TapParseError` are
  `#[non_exhaustive]`.

### Fixed

- `encode_tap` refuses a pulse of zero cycles (`ZeroPulse`) and one of 2^24
  cycles or more (`PulseTooLong`). The first wrote a file the reader rejects;
  the second lost its top bits.
- A pulse that is not a multiple of 8 cycles is written exactly, in the
  extended form. It was written as a one-byte pulse and read back rounded
  down.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-tap` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode Commodore TAP v0/v1/v2 images, short and extended pulses.

Independent versions start at 0.1.0; older entries below record Emu198x releases.

## Emu198x [format-commodore-c64-tap-v0.2.0](https://github.com/emu198x/emu198x/releases/tag/format-commodore-c64-tap-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- Add C64 datasette TAP path
