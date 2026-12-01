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

## [0.3.0](https://github.com/format198x/format198x/compare/format198x-sinclair-zx-spectrum-tap-v0.2.0...format198x-sinclair-zx-spectrum-tap-v0.3.0) - 2026-12-01

### Fixed

- *(tap)* [**breaking**] keep a flag-only block one byte long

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
