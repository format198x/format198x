# Changelog

## [0.1.2](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-hdf-v0.1.1...format198x-commodore-amiga-hdf-v0.1.2) - 2026-12-23

### Added

- *(commodore-amiga-adf)* write names with accented letters

## [0.1.1](https://github.com/format198x/format198x/compare/format198x-commodore-amiga-hdf-v0.1.0...format198x-commodore-amiga-hdf-v0.1.1) - 2026-12-23

- Require `format198x-commodore-amiga-dos` 0.1.1. The images are unchanged.

## [0.1.0]

- Master a deterministic 2 MiB Amiga hard disk with an RDB and one automounting
  FFS data partition. The volume accepts nested directories and files spanning
  multiple extension blocks.
- Verified the generated image with amitools 0.10.2 and an Amiga 1200 guest
  using the internal IDE controller. See the
  [qualification record](../../decisions/commodore-amiga-hdf.md).
