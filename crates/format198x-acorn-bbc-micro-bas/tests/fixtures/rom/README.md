# Lines typed into BBC BASIC II

What a BBC Micro Model B's own BASIC stores and lists when each line is typed
in. `tests/rom.rs` checks this crate against it, so the ROM, not our reading
of it, decides.

| File | Holds |
|---|---|
| `*.bas` | The lines as typed |
| `*.hex` | Each stored line: its number, then its text in hex |
| `*.list` | What `LIST` prints |

`cases.bas` is written by hand, around the places the tokeniser changes state:
abbreviations, names that start with a keyword, star commands, line numbers
after GOTO, strings left open. `random.bas` is 500 lines of keywords, scraps
of keywords, punctuation and numbers put together at random. Most are not
valid BASIC, but the machine stores them all the same. Edit the `.bas` files
only, and capture the others again.

## Capture

| | |
|---|---|
| MOS 1.20 | SHA-256 `2d9fea69017864f6962704481829f95fee08446c8c3a13826d5d4e44000ac9de` |
| BASIC II | SHA-256 `45bd55dc0f6f0f8f1fe9e2481de7def206565eec8f600ba3068b849ca4132079` |
| Emulator | Emu198x 0.56.0, `emu198x-acorn-bbc-micro` |
| Captured | 2026-12-16 |

```bash
python3 capture.py cases.bas \
  --emulator <emu198x-acorn-bbc-micro> --mos <MOS 1.20> --basic <BASIC II>
```

The script refuses any other ROMs, and neither is included here. It types each
line through MOS's keyboard buffer, so BASIC reads it as it reads the
keyboard, then reads the program back from memory. It takes over the print
vector to collect `LIST`'s output as characters instead of reading the screen.

With `--save NAME TAPE` it has the machine save the program instead, and keeps
the tape. The UEF crate's fixture was made that way.
