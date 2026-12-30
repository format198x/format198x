# Changelog

## [Unreleased]

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-tangerine-oric-tap-v0.1.1...format198x-tangerine-oric-tap-v0.1.2) - 2026-12-30

### Fixed

- *(tangerine-oric-tap)* open ordinary tapes with leftover header bytes

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-tangerine-oric-tap-v0.1.0...format198x-tangerine-oric-tap-v0.1.1) - 2026-12-10

### Fixed

- `encode` refuses a header whose array flag is set
  (`EncodeError::UnsupportedArray`). Atmos `STORE` arrays are not supported
  yet, and the reader already rejects them.

## [0.1.0] - 2026-08-30

### Added

- Dependency-free, lossless decoding and encoding of ordinary Oric TAP files,
  including variable leaders, ROM headers, names, address ranges, and multiple
  concatenated files.
