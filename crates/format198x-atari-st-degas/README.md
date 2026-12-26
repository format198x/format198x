# format198x-atari-st-degas

Read **DEGAS** and **DEGAS Elite** pictures from the Atari ST in Rust. It has
no dependencies, needs only `core` and `alloc`, and returns an error rather
than panicking on a damaged file.

DEGAS was Tom Hudson's paint program for the ST, published by Batteries
Included. DEGAS Elite followed it, and added compression and colour cycling.

## Read a picture

```rust,no_run
let bytes = std::fs::read("PICTURE.PI1")?;
let picture = format198x_atari_st_degas::decode(&bytes)?;
println!("{} by {}", picture.resolution.width(), picture.resolution.height());
for register in picture.pixels() {
    let colour = picture.palette[usize::from(register)];
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

| Files | Mode | Size | Colours |
|---|---|---|---:|
| `.pi1`, `.pc1` | Low | 320 by 200 | 16 |
| `.pi2`, `.pc2` | Medium | 640 by 200 | 4 |
| `.pi3`, `.pc3` | High | 640 by 400 | 2 |

The crate doesn't write files.

## What the file can't tell you

- **Whether it is a DEGAS picture.** There is no signature. `decode` checks the
  first word and the length, and other files can pass both.
- **Whether its colours are for an STE.** Palettes come out as the words in the
  file. On an STE, bits 3, 7 and 11 make a finer shade. On an ST they mean
  nothing, and some files hold junk there.
- **Whether the artist wanted the colours to cycle.** DEGAS Elite writes four
  cycles with every picture, and most do nothing.

In high resolution only bit 0 of the first palette word counts: set, pixels of
0 are white; clear, they are black.

## Sources

The layout follows Jim Kent's *Cyber Paint* 1.0 manual (Antic, 1987), appendix
C; David Mumford's "ST Art Gallery: Data Compression Techniques", *Current
Notes* 7(6), July/August 1987; and the *Encyclopedia of Graphics File Formats*.

[Netpbm](https://netpbm.sourceforge.net/) is the independent check. On every
change, it and this crate must see the same pixels in the same files. It has no
reader for medium resolution, or for compressed high resolution.

## Licence

GPL-2.0-or-later.
