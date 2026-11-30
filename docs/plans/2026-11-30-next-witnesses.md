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
