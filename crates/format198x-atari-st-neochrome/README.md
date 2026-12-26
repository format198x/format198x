# format198x-atari-st-neochrome

Read **NEOchrome** pictures (`.neo`) from the Atari ST in Rust. It has no
dependencies, needs only `core` and `alloc`, and returns an error rather than
panicking on a damaged file.

NEOchrome was Atari's own paint program for the ST. It could make a waterfall
run by moving a range of colours round, and its files keep that range and its
speed.

## Read a picture

```rust,no_run
let bytes = std::fs::read("PICTURE.NEO")?;
let picture = format198x_atari_st_neochrome::decode(&bytes)?;
for register in picture.pixels() {
    let colour = picture.palette[usize::from(register)];
}
if let Some(cycle) = picture.cycle {
    println!("registers {} to {} move", cycle.first, cycle.last);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

NEOchrome itself saved 320 by 200 in 16 colours. Other programs wrote the
format in the ST's two higher resolutions, and those are read too. The crate
doesn't write files.

## What the file can't tell you

- **Whether it is a NEOchrome picture.** There is no signature. `decode` checks
  the first two words and the length, and other files can pass both.
- **Whether its colours are for an STE.** Palettes come out as the words in the
  file. On an STE, bits 3, 7 and 11 make a finer shade. On an ST they mean
  nothing, and some files hold junk there.

In high resolution only bit 0 of the first palette word counts: set, pixels of
0 are white; clear, they are black.

## Sources

The layout follows the NEOchrome chapter of Atari's *Discovery Pack* manual
(Atari Corp. (UK), 1990) and the *Encyclopedia of Graphics File Formats*. They
disagree on whether a set or a clear top bit marks the colour cycle as valid.
Real files settle it: set.

[Netpbm](https://netpbm.sourceforge.net/) is the independent check. On every
change, it and this crate must see the same pixels in the same low-resolution
files.

## Licence

GPL-2.0-or-later.
