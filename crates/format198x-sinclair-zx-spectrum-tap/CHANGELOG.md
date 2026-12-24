# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Renamed on 2026-08-26.** This crate was published as
> `format-sinclair-zx-spectrum-tap` at 0.1.0, tagged
> [`format-sinclair-zx-spectrum-tap-v0.1.0`](https://github.com/format198x/format198x/releases/tag/format-sinclair-zx-spectrum-tap-v0.1.0).
> That release predates this file; the single entry below records the reissue
> under the new name, not a change to the crate. The version
> numbering continues unbroken across the rename.

## [Unreleased]

## [0.4.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.4.0...format198x-sinclair-zx-spectrum-tap-v0.4.1) - 2026-12-24

### Added

- offer the twelve Spectrum format packages under MIT or Apache-2.0

## [0.4.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.3.0...format198x-sinclair-zx-spectrum-tap-v0.4.0) - 2026-12-23

### Fixed

- Keep every byte of a header's name. A name with a Spectrum graphic or BASIC
  keyword in it (`$80` and above) used to come back damaged from
  `Header::from_payload`, and `Header::block` then wrote three wrong bytes for
  each one. ASCII names do not change
  ([#247](https://github.com/format198x/format198x/issues/247)).
- Refuse a block over 65,535 bytes on tape, which is 65,533 bytes of payload
  with its flag and parity. `encode` used to cut its length to 16 bits and
  return a corrupt file with no error
  ([#248](https://github.com/format198x/format198x/issues/248)).

### Breaking changes

- `encode` returns `Result<Vec<u8>, EncodeError>`. To upgrade, handle the
  error, or add `?`. Blocks that came from `decode` always fit.
- `Header::name` holds one `char` for each byte on tape, `U+0000` to `U+00FF`,
  with the same number. A `char` above that is written as `?`; it used to be
  written as its UTF-8 bytes.
- Only spaces are trimmed from the end of a name. Control codes that Unicode
  counts as white space used to be trimmed too.

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.2.0...format198x-sinclair-zx-spectrum-tap-v0.3.0) - 2026-12-01

### Fixed

- Keep a block that is a flag byte alone, with no payload and no parity
  byte, one byte long. `decode` used to read it as needing a computed
  parity, so `encode` and `tape_bytes()` added a byte the tape never had:
  the file did not write back byte for byte, and a player heard an extra
  byte. Such blocks turn up in 260 of the 31,064 distinct tapes in TOSEC's
  Spectrum TAP sets.

### Breaking changes

- `TapBlock::stored_parity: Option<u8>` is now `TapBlock::parity: Parity`:
  `Parity::Computed` (what `new` and `data` give), `Parity::Stored(byte)`
  (as read, right or wrong) or `Parity::Missing` (no parity byte).
  `stored_parity: None` becomes `Parity::Computed`, and `Some(byte)` becomes
  `Parity::Stored(byte)`.
- `TapBlock` and `Parity` are `#[non_exhaustive]`. Build a block with
  `TapBlock::new` or `TapBlock::data`, and set a parity with
  `.with_parity(...)` rather than a struct literal.
- `written_parity()` returns `Option<u8>`: `None` for a block with no parity
  byte. `parity_ok()` is false for such a block, since the ROM loader waits
  for a parity byte that never comes.

## [0.2.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.1.1...format198x-sinclair-zx-spectrum-tap-v0.2.0) - 2026-11-07

### Fixed

- Preserve each decoded block's stored parity byte when encoding it again.
  A damaged tape now stays damaged instead of silently acquiring a valid
  checksum. `parity_ok()` checks the stored byte; `tape_bytes()` supplies the
  flag, payload and parity a tape loader should receive.

### Breaking changes

- `TapBlock` gains `stored_parity: Option<u8>`. Add `stored_parity: None` to
  existing struct literals, or use `TapBlock::new` / `TapBlock::data` to build
  a block with computed parity. Tape playback should use `tape_bytes()` rather
  than recomputing the checksum of a decoded block.

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.1.0...format198x-sinclair-zx-spectrum-tap-v0.1.1) - 2026-08-26

### Other

- release ([#18](https://github.com/format198x/format198x/pull/18))

## [0.1.0](https://github.com/format198x/format198x/releases/tag/format198x-sinclair-zx-spectrum-tap-v0.1.0) - 2026-08-26

First release under this name. The crate's code is unchanged from the 0.1.0
published as `format-sinclair-zx-spectrum-tap` on 2026-08-26 — only the package
name differs, so this is the same release reissued rather than a new one.
