# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.3.0...format198x-commodore-c64-tap-v0.3.1) - 2026-12-28

### Fixed

- *(commodore-c64-tap)* open VIC-20 tapes with a leading zero pulse

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.2.2...format198x-commodore-c64-tap-v0.3.0) - 2026-12-23

### Added

- **Breaking:** read and write version 2 images, used for C16 and Plus/4 tapes.
  Each value in `pulses` is then half a wave, so check `version` before playing
  them. These images used to be refused ([#280](https://github.com/format198x/format198x/issues/280)).

## [0.2.2](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.2.1...format198x-commodore-c64-tap-v0.2.2) - 2026-12-23

### Fixed

- Write C16 and Plus/4 images with the `C16-TAPE-RAW` signature. They were
  written with the C64's
  ([#276](https://github.com/format198x/format198x/issues/276)).

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-tap-v0.2.0...format198x-commodore-c64-tap-v0.2.1) - 2026-12-11

### Added

- `TapEncodeError` has two new variants, `UnsupportedVersion` and
  `PulseNeedsVersion1`. The enum is `#[non_exhaustive]`, so this is not a
  breaking change.

### Fixed

- `encode_tap` writes the version `TapImage::version` names. It always wrote
  version 1, so a version 0 image read back as version 1.
- `encode_tap` refuses a version other than 0 or 1 (`UnsupportedVersion`),
  which the reader rejects, and a version 0 pulse that one byte cannot hold
  exactly (`PulseNeedsVersion1`). Version 0 holds multiples of 8 cycles from
  8 to 2040, and 2048 cycles as a zero byte, which is how `parse_tap` reads it.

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
