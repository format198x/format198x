# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Renamed on 2026-08-26.** This crate was published as `format-commodore-amiga-mod` up to
> and including 0.1.1. Every entry below that point was released under the
> old name, and its links point at tags that still carry it — they are left
> as they were so they keep resolving. The version numbering continues
> unbroken across the rename.

## [Unreleased]

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-mod-v0.1.4...format198x-commodore-amiga-mod-v0.2.0) - 2026-11-30

### Changed (breaking)

- `encode` and `encode_truncated` refuse a module whose song plays a
  pattern it does not hold: an order-table entry within the song length
  that names a pattern past the end of `patterns`. They return the new
  `EncodeError::MissingPattern { position, pattern }`. Since 0.1.4
  `decode` refuses such bytes as truncated, so `encode` could write a
  module this crate would not read back; this closes 0.1.4's known gap.
  Entries past the song length are still written as given, since real
  modules leave junk there.
- `DecodeError` and `EncodeError` are `#[non_exhaustive]`, so a future
  variant will not be a breaking change. A `match` on either needs a
  wildcard arm.

## [0.1.4](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-mod-v0.1.3...format198x-commodore-amiga-mod-v0.1.4) - 2026-11-30

### Fixed

- `decode` no longer misreads a module cut short by exactly 1,024 bytes
  (one pattern) or a multiple of that. Such a file still divides into whole
  patterns, so `decode` used to count too few patterns and return every
  sample read from the wrong place, with no error. It now returns
  `DecodeError::Truncated` when the song plays a pattern the file has no
  room for, and `decode_truncated` reads the file correctly. A cut that
  removes only patterns the song never plays still cannot be detected:
  nothing in the file says those patterns should be there.
- A module with a song length of 0 no longer counts as needing a pattern.

### Known gap

- `encode` still writes a module whose song plays a pattern it does not
  hold, and `decode` now refuses those bytes.

## [0.1.3](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-mod-v0.1.2...format198x-commodore-amiga-mod-v0.1.3) - 2026-11-30

### Added

- `decode_truncated` reads a module whose sample data stops short of the
  lengths its header declares, as OpenMPT and xmp do. It returns the module
  and a `Truncation` with each declared length and the bytes missing.
  `encode_truncated` writes the same short file back byte for byte. Nothing
  is padded or repaired. `decode` still refuses such a file, and its error
  now names `decode_truncated`.
- The pattern count of a short file comes from the order table, but junk in
  entries the song never plays cannot inflate it: the played entries set
  the minimum, and each further block counts only while it reads as pattern
  data.

Additive: `Module`, `Sample`, `decode` and `encode` are unchanged. All 15
modules from TOSEC's Gathering '95 archive decode and round-trip byte for
byte, one of them truncated by 4,454 bytes; that is a local run over private
media, recorded in [#130](https://github.com/format198x/format198x/pull/130).
OpenMPT and xmp loading this crate's modules runs in CI.

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-mod-v0.1.1...format198x-commodore-amiga-mod-v0.1.2) - 2026-08-27

### Other

- track Rust 1.98.0 ([#22](https://github.com/format198x/format198x/pull/22))

## [0.1.1](https://github.com/format198x/format198x/compare/format-commodore-amiga-mod-v0.1.0...format-commodore-amiga-mod-v0.1.1) - 2026-08-26

### Other

- release ([#13](https://github.com/format198x/format198x/pull/13))

## [0.1.0](https://github.com/format198x/format198x/releases/tag/format-commodore-amiga-mod-v0.1.0) - 2026-08-26

### Added

- export the MOD layout constants and close the API gaps consumers need
- recognise Startrekker's FLT8 8-channel magic
- add format-commodore-amiga-mod

### Fixed

- *(mod)* read a module's own bytes to tell an extra pattern from a tail
- read MOD titles and sample names as Latin-1, not UTF-8
- name the real ambiguity when a MOD's size doesn't divide evenly
- stop trailing bytes being misread as MOD pattern data
- derive MOD pattern count from file size, not the order table
- the MOD Module struct must be lossless

### Other

- *(mod)* drop an unused dev-dependency and correct two stale notes
- *(mod)* make the corpus run measure the pattern rule, not just round-trip
- store Sample::data as raw bytes, add data_i8 for the signed view
- close the gaps the final review found in both crates
- make the MOD sample and row counts type-level invariants
- cover the pattern-count arithmetic malformed_input_never_panics missed
