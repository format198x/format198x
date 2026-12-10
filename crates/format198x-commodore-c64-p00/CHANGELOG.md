# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-commodore-c64-p00-v0.1.0...format198x-commodore-c64-p00-v0.1.1) - 2026-12-10

### Fixed

- The reader strips only the trailing `$00` padding from the name, as the docs
  describe. It used to strip spaces as well, so parse, encode, parse could
  disagree. A trailing space in a name is now kept: `"A "` reads back as
  `"A "`, not `"A"`.

## [0.1.0] - 2026-10-27

### Added

- Dependency-free crate graduated from Emu198x's `format-commodore-c64-p00` at
  emu198x/emu198x@63fac19e77, with no `serde` or `thiserror`.
- Decode and encode PC64 P00 containers.

Independent versions start at 0.1.0.
