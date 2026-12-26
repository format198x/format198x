# DEGAS and NEOchrome are two crates that only read

**Status:** Active, binding for `format198x-atari-st-degas` and
`format198x-atari-st-neochrome`.

**Decided:** 2026-12-26.

Play198x wants to show Atari ST pictures, and these are the two formats most of
them are in. New formats start here, with Play198x as the first consumer.

## Two crates

One crate per format is the rule here. They share a screen layout, which is
the ST's own and about twenty lines, so each has its own copy rather than a
third crate to depend on.

## What they own

- The header, palette words, screen bytes and colour cycles, as the file has
  them.
- Unpacking DEGAS Elite's compressed screens.
- Turning screen memory into palette registers.

## What they leave out

- **Colours.** Palettes stay as the stored words. Some files use the STE's extra
  bits, and others hold junk in the same place. Which to believe depends on
  what the picture is for.
- **Whether to animate.** They report the cycles. The program showing the
  picture decides.
- **Writing.** Nothing needs it.
- **Pictures squeezed by a packer.** Many ST disks hold `.pi1` files that a
  packer such as Ice has compressed whole. They are the packer's format, and
  are refused here.

## Judgement calls

- **Data after the picture is ignored**, because files sent by modem are often
  padded to a round length.
- **Cycles need sensible values.** If any of the 16 words is out of range the
  bytes are taken for padding, and the picture has no cycles.
- **NEOchrome's valid bits mean valid when set.** The sources disagree. Files
  that cycle have them set, and files with zeros there don't.

## Evidence

- **Netpbm**, an independent reader, sees the same pixels in files our tests
  write. CI runs this, so both crates start at level 1.
- **Real pictures:** Netpbm agrees on all 624 DEGAS and 153 NEOchrome pictures
  it can read, among 1,041 files from ST disks and public collections. Twelve of
  the files are duplicates. It has no reader for medium resolution, compressed high
  resolution, or NEOchrome above low resolution. We read 52 of those, without
  another program to compare with.
