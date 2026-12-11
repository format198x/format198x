# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/format198x/format198x/compare/format198x-memotech-mtx-mtx-v0.2.0...format198x-memotech-mtx-mtx-v0.2.1) - 2026-12-11

### Fixed

- `TapeImage::encode` refuses a name ending in a space with `InvalidName`.
  The name field is space padded and the reader trims trailing spaces, so
  the name read back shorter.

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-memotech-mtx-mtx-v0.1.0...format198x-memotech-mtx-mtx-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `MtxError` has a new variant, `NamelessBaseLooksLikeMarker`,
  and is now `#[non_exhaustive]`, so a `match` on it needs a wildcard arm.

### Fixed

- `TapeImage::encode` refuses a tape with no name whose system-variables base
  ends in `$FF`. Without a name the file starts with the base, and a first
  byte of `$FF` is the tape marker, so it read back as the full form.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-memotech-mtx` at
  emu198x/emu198x@c7b3834297, with no `serde` or `thiserror`.
- Decode and encode `.mtx` tape images in both the full and headerless forms, and `.RUN` programs.
- Errors are now a typed `MtxError`; the Emu198x crate returned strings.

Independent versions start at 0.1.0.
