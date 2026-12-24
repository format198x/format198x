# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-acorn-uef-v0.1.1...format198x-acorn-uef-v0.1.2) - 2026-12-24

### Dependencies

- updated the following local packages: format198x-deflate

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-acorn-uef-v0.1.0...format198x-acorn-uef-v0.1.1) - 2026-12-16

### Added

- `cassette::CassetteFile` reads and writes the files on a BBC Micro or
  Electron tape: the named, checksummed blocks that MOS's cassette filing
  system loads. `to_chunks` gives the tape chunks for one file, and
  `read_all` finds every file on a tape. Until now the crate wrote only the
  container, not what goes inside it.
- A test checks the blocks against a tape MOS 1.20 saved, byte for byte.

## [0.1.0] - 2026-10-27

### Added

- UEF container, split from Emu198x's `format-acorn-uef` at
  emu198x/emu198x@1d70a0a216: lossless chunk reading and writing, typed
  views and constructors for the common tape chunks.
- Gzipped images are read by `Uef::parse` and written by
  `Uef::encode_gzipped`, with `format198x-deflate` as the one dependency.
  `Uef::parse_with` caps the inflated size and `Uef::parse_uncompressed`
  skips the gzip check.
- UEF floats are read as IEEE 754 singles with `f32::from_le_bytes`, so
  zero and subnormal values read correctly; Emu198x's decoder assumed a
  normal number.

Independent versions start at 0.1.0. Emu198x's crate never kept a changelog.
