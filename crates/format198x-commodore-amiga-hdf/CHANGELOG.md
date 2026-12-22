# Changelog

## [0.1.0]

- Master a deterministic 2 MiB Amiga hard disk with an RDB and one automounting
  FFS data partition. The volume accepts nested directories and files spanning
  multiple extension blocks.
- Verified the generated image with amitools 0.10.2 and an Amiga 1200 guest
  using the internal IDE controller. See the
  [qualification record](../../decisions/commodore-amiga-hdf.md).
