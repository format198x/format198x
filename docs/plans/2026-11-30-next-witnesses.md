# Next witnesses: D64, C64 BASIC and MOD

Approved 2026-11-30, following `2026-11-30-evidence-levels.md`. One PR per
step, each verified before the next.

1. **D64 against VICE `c1541`.** Port the D81 test to D64's capacity: our
   mastered image listed, extracted and validated by `c1541` without repairs,
   a damaged BAM repaired back to ours, and a `c1541`-formatted image read
   here. Add `d64` to `scripts/check-reference.py` and raise D64 to level 1.
   *Verify:* passes locally and in CI; a do-nothing `c1541` fails it.
2. **C64 BASIC against VICE `petcat`, live.** Replace the frozen petcat bytes
   as evidence with a test that runs `petcat`: a set of programs tokenised by
   petcat must equal this crate's bytes, and this crate's PRGs must list
   through petcat back to the source. The one documented difference, `?`
   (stored as PRINT, as the ROM does; petcat stores the character), is
   asserted, not skipped. Add `c64-bas`, raise to level 1. *Verify:* passes;
   a wrong keyword token fails it.
3. **MOD: decode truncated modules (#119).** Additive, 0.1.3: `decode` still
   refuses a truncated file and its error names the alternative;
   `decode_truncated` returns the module and a `Truncation` holding each cut
   sample's declared length; `encode_truncated` writes the original bytes
   back. A file cut short of its pattern data stays an error. The corpus test
   falls back to `decode_truncated`, counts truncated modules and checks they
   round-trip exactly. *Verify:* synthetic cuts inside one sample and across
   several round-trip byte for byte; the real 15-module corpus passes, with
   the record posted on #119.
4. **MOD against OpenMPT and xmp, one way.** Modules this crate encodes must
   load in `openmpt123` and `xmp` with the same title, order count, pattern
   count and sample count. No independent MOD writer runs in CI, so
   `decisions/commodore-amiga-mod.md` records the exemption for the other
   direction, which the real-module corpus covers instead. Add `mod-encode`,
   raise MOD to level 1. *Verify:* passes in CI; a wrong pattern count fails
   it.

## Verification

All four steps landed on 2026-11-30: #128 (D64), #129 (C64 BASIC), #130
(MOD truncation, #119), #131 (MOD witness), and MOD 0.1.3 released.

- D64 and C64 BASIC passed against VICE 3.10 locally and VICE 3.9 in CI.
  Do-nothing `c1541` and `petcat` fail them; a wrong `WAIT` token fails the
  BASIC checks.
- Step 3 changed during review. The plan's "count patterns from the order
  table" would trust junk in unplayed entries, as ProTracker 2.3F's
  `mt_init` and pt2-clone do (checked in `protracker-23f-replay-cia.s`,
  lines 255–265, and pt2-clone's loaders). `decode_truncated` instead lets
  played entries set the minimum and extends only over blocks that read as
  pattern data. Tests fail if the guard is removed and if the count never
  extends, and they check sample bytes, not only round trips.
- On the 15 Gathering '95 modules, all decode and round-trip;
  `let_it_linger.mod` reads as 21 patterns and 34 orders, as OpenMPT reports,
  with 4,454 bytes missing.
- `mod-encode` passed with OpenMPT 1.32.12 and xmp 4.3.1 locally, and 1.32.06
  and 4.2.0 in CI. Writing the song length one too long, or swapping volume
  and finetune, fails it.
- Levels on `main`: 43 graduated, 8 witnessed, 1 grounded.
