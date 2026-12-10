# Changelog

## [Unreleased]

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-spectravideo-svi-cas-v0.1.0...format198x-spectravideo-svi-cas-v0.1.1) - 2026-12-10

### Fixed

- `CasImage::new` and `encode` refuse a block that contains the 17-byte block
  marker (`EncodeError::BlockContainsMarker`). The format has no escape, so the
  reader would start a new block there.

## [0.1.0] - 2026-08-30

### Added

- Dependency-free, lossless decoding and encoding of SVI CAS images containing
  one or more marker-delimited cassette blocks.
