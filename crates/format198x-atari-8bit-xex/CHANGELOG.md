# Changelog

## [Unreleased]

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-atari-8bit-xex-v0.1.0...format198x-atari-8bit-xex-v0.1.1) - 2026-11-30

### Added

- Write an XEX file with `encode(segments)`. It emits one leading `$FFFF`
  marker, then each load segment in the order given. Overlapping segments and
  explicit writes to `RUNAD` and `INITAD` are kept as supplied, so a build
  tool controls exactly what the loader sees.
- Report bad input with a typed `EncodeError`: an empty segment list, a
  segment starting at the reserved `$FFFF` address, a range that ends before
  it starts, or a payload whose length doesn't match its address range.

Parsing is unchanged. This is an additive patch release; existing `0.1.0`
Cargo requirements accept it.

## [0.1.0] - 2026-08-31

### Added

- Add zero-copy parsing for Atari 8-bit segmented executables.
