# format198x-atari-st-ym

Read **YM tunes** (`.ym`) in Rust: what a program sent to a sound chip, frame
by frame. It has no dependencies, needs only `core` and `alloc`, and returns an
error rather than panicking on a damaged file.

Arnaud Carré made the format for his ST-Sound player. Most tunes come from the
Atari ST, and others from the Amstrad CPC or ZX Spectrum.

## Read a tune

```rust,no_run
let bytes = std::fs::read("TUNE.YM")?;
let ym = format198x_atari_st_ym::parse(&bytes)?;
println!("{} frames at {} Hz", ym.frames.len(), ym.rate);
if let Some(frame) = ym.frame(0) {
    println!("volumes: {:?}", &frame.registers[8..11]);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

Almost every `.ym` file is packed as an LHA archive with one file in it. Unpack
it first, with
[`format198x-lha`](https://crates.io/crates/format198x-lha) for example.

This crate makes no sound. It gives you the registers and effects, and an
emulated chip can play them.

## What it reads

| Version | |
|---|---|
| YM3, YM3b | registers |
| YM5, YM6 | registers, title, author, comment, drum samples and timer effects |
| YM2 | registers. Its drums were part of the player, so the file only numbers them. |

The effects are what ST programs did with the machine's timers: SID voices,
digital drums, sinus SIDs and sync-buzzers.

YM4, `MIX1` and YM-Tracker files are refused by name.

## Sources

The layout follows Arnaud Carré's description of the format and the source of
his ST-Sound library.

## Licence

GPL-2.0-or-later.
