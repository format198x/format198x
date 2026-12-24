# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.5](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-bas-v0.1.4...format198x-sinclair-zx-spectrum-bas-v0.1.5) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.1.4](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-bas-v0.1.3...format198x-sinclair-zx-spectrum-bas-v0.1.4) - 2026-12-10

### Fixed

- Tokenising text refuses a number the Spectrum ROM reports as "Number too
  big", such as `2.4E644`, and a `BIN` number of more than 16 digits. Both
  overflowed: a panic in a debug build, a wrong byte in a release build.
- A word such as `inf` after `DATA` is a variable, as on a Spectrum, not
  infinity.

## [0.1.3](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-bas-v0.1.2...format198x-sinclair-zx-spectrum-bas-v0.1.3) - 2026-09-26

### Fixed

- **Every out-of-range line number gets one message**
  ([#53](https://github.com/format198x/format198x/pull/53)). A line number
  outside 1 to 9999 was reported two different ways depending on how many
  digits it had; it is now always "line number must be 1 to 9999".

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-bas-v0.1.1...format198x-sinclair-zx-spectrum-bas-v0.1.2) - 2026-09-26

### Fixed

All three changes make the stored bytes match what the genuine 48K ROM's
editor stores, checked byte for byte against lines typed into it
([#51](https://github.com/format198x/format198x/pull/51)).

- **Colour items after PLOT, DRAW and CIRCLE are keywords.** The ROM lets
  INK, PAPER, FLASH, BRIGHT, INVERSE and OVER come before the coordinates of
  these three statements (syntax class CLASS-09, `$1CBE`), so
  `PLOT INK 7; 10,10` now stores INK as a token rather than as letters of a
  variable name.
- **Hidden numbers use the ROM's own arithmetic.** The five-byte value stored
  after each number now comes from a step-by-step copy of the ROM's DEC-TO-FP
  (`$2C9B`) and its calculator's addition, multiplication and division, not
  from exact decimal conversion. So `.5` is stored as `7F 7F FF FF FF`, just
  under a half, as on the machine; `INT (x+.5)` behaves as it does there.
  Checked against the ROM's result for 1,620 number spellings.
- **A bare `BIN` stores a hidden zero**, `0E 00 00 00 00 00`, as the ROM does.

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-bas-v0.1.0...format198x-sinclair-zx-spectrum-bas-v0.1.1) - 2026-09-26

### Fixed

- **Spaces inside numbers and names now read as the 48K ROM reads them**
  ([#49](https://github.com/format198x/format198x/pull/49)). The ROM skips a
  space after a decimal point and around an exponent's `E`, so `1. 5` and
  `1.5 E3` are single numbers, but it refuses a space among a number's
  whole-part digits: `1 000`, `1 .5` and `1E3 3` are now errors rather than
  two numbers. A numeric variable name continues across spaces, so `a 1` is
  the variable `a1`, stored with its space. Spaces after a number are stored
  before its hidden five-byte value, where the ROM puts them. Each case is
  checked against what the genuine ROM's editor stores, and against the
  output of a tape built from this crate's bytes and run on it.

## [0.1.0](https://github.com/format198x/format198x/releases/tag/format198x-sinclair-zx-spectrum-bas-v0.1.0) - 2026-09-26

### Added

- Dependency-free tokenising of numbered ZX Spectrum BASIC listings into the
  bytes the 48K ROM stores, keeping strings, `REM` text, typos and number
  spellings as typed, with each number's hidden five-byte value.
- `list` and `list_line`, which print a stored program as the 48K ROM's LIST
  does, checked against LIST output captured from the genuine ROM, and
  `listed_form`, which gives what LIST would print for a source listing.
- `lex_line`, which splits a source line into positioned, classified pieces.
- `ListingError`, a typed error carrying the 1-based source line apart from
  its message, returned by every listing function including `list`.
- `tokenise` and `parse`, an analysis route from a listing through an AST.
