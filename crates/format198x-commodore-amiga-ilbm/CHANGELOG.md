# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Renamed on 2026-08-26.** This crate was published as `format-commodore-amiga-ilbm` up to
> and including 0.1.1. Every entry below that point was released under the
> old name, and its links point at tags that still carry it — they are left
> as they were so they keep resolving. The version numbering continues
> unbroken across the rename.

## [Unreleased]

## [0.1.4](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-ilbm-v0.1.3...format198x-commodore-amiga-ilbm-v0.1.4) - 2026-12-23

### Fixed

- List everything that is lost when a file is decoded and encoded again, such
  as colour cycling, masks and row padding, in one place in the crate
  documentation. The behaviour has not changed
  ([#250](https://github.com/format198x/format198x/issues/250)).

## [0.1.3](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-ilbm-v0.1.2...format198x-commodore-amiga-ilbm-v0.1.3) - 2026-11-30

### Added

- Decode an image to its bitplanes with `decode_planar(bytes)`. It returns a
  `Planar`: the planes stored one after another, each `row_bytes(width) ×
  height` bytes, with the palette, CAMG and pixel aspect. `plane_mut` edits a
  plane in place — what an ANIM player needs to apply byte-column deltas —
  and `write_chunky` converts to chunky pixels into a buffer the caller
  reuses.

`decode` is now `decode_planar` followed by that conversion, so the two can't
disagree. Its output is unchanged. This is an additive patch release; existing
`0.1` Cargo requirements accept it.

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-ilbm-v0.1.1...format198x-commodore-amiga-ilbm-v0.1.2) - 2026-08-27

### Other

- track Rust 1.98.0 ([#22](https://github.com/format198x/format198x/pull/22))

## [0.1.1](https://github.com/format198x/format198x/compare/format-commodore-amiga-ilbm-v0.1.0...format-commodore-amiga-ilbm-v0.1.1) - 2026-08-26

### Other

- release ([#12](https://github.com/format198x/format198x/pull/12))

## [0.1.0](https://github.com/format198x/format198x/releases/tag/format-commodore-amiga-ilbm-v0.1.0) - 2026-08-26

### Added

- add format-commodore-amiga-ilbm
