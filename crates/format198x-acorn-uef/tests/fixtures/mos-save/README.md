# A tape the BBC Micro saved

`fairway.uef` is what a Model B's own MOS 1.20 recorded when `fairway.bas` was
typed into BASIC II and saved with `SAVE "FAIRWAY"`. `tests/mos_save.rs` reads
it and checks that this crate writes the same blocks, byte for byte. The
program is original to this project.

The capture script lives with the BBC BASIC crate. See
[its README](../../../../format198x-acorn-bbc-micro-bas/tests/fixtures/rom/README.md)
for the ROMs and the emulator it needs. From the workspace root:

```bash
FIXTURES=crates/format198x-acorn-uef/tests/fixtures/mos-save
python3 crates/format198x-acorn-bbc-micro-bas/tests/fixtures/rom/capture.py \
  $FIXTURES/fairway.bas --save FAIRWAY $FIXTURES/fairway.uef \
  --emulator <emu198x-acorn-bbc-micro> --mos <MOS 1.20> --basic <BASIC II>
```

Captured on 2026-12-16 with Emu198x 0.56.0. That version sometimes records the
first block's name wrongly, depending on when RETURN is pressed. If the name
reads `*AIRWAY`, the test fails; capture again with a different pause.
