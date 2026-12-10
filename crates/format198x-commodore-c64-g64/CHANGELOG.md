# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-c64-g64-v0.1.0...format198x-commodore-c64-g64-v0.2.0) - 2026-12-10

### Changed

- **Breaking:** `G64WriteError` has four new variants: `NoHalfTracks`,
  `UnsupportedVersion`, `EmptyTrack` and `InvalidSpeedZone`. It and
  `G64ParseError` are now `#[non_exhaustive]`, so a `match` on either needs a
  wildcard arm. Later refusals will not break the API again.

### Fixed

- `write` refuses an image with no half-tracks, a version other than 0, an
  empty track, or a speed zone above 3. The reader rejects the first three
  and replaces a bad speed zone, so none of them read back as written.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-g64` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode G64 images: half-track table, speed zones and raw GCR track data.

Independent versions start at 0.1.0.
