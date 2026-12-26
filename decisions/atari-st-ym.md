# YM tunes are read here and played elsewhere

**Status:** Active, binding for `format198x-atari-st-ym`.

**Decided:** 2026-12-26.

Play198x wants to play Atari ST music, and most of it is kept as YM files. New
formats start here, with Play198x as the first consumer.

## What it owns

- The header, text, drum samples and every frame's registers, for YM2, YM3,
  YM3b, YM5 and YM6.
- Turning the spare register bits into named timer effects.

## What it leaves out

- **Sound.** Playing a tune needs an emulated chip, which is the player's job.
- **The LHA layer** most files are wrapped in. `format198x-lha` reads that.
- **YM2's drums.** They were part of the player and not the file. The crate
  reports their number and speed.
- **YM4, `MIX1`, `YMT1` and `YMT2`.** They are refused by name. The last three
  hold samples and no chip registers.
- **Writing.** Nothing needs it.

## Judgement calls

- **Some interleaved files stop early**, inside the two registers that only
  effects use. Those read as zero. Two of the files below do this.
- **A loop frame past the end** means the start.
- **A drum the file doesn't have** is no effect.
- **YM2 and YM3 don't give a clock.** They are taken to be from the ST.

## Evidence

The crate starts at level 0. No independent reader has been run against it yet.

It was tried on 610 files, up to five from each of 157 composers in a public
collection. It reads 609: 459 YM5, 130 YM6, 14 YM3, two YM3b and four YM2. The
other is a `MIX1`. That shows the files parse, not that they are read
correctly.
