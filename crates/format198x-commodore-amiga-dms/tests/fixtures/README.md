# Test archives

Disk Masher made these in an emulated A1200 (`quick` in an A600), from a disk
of test data that `support::disk` builds. They hold nothing else.

| Archive | Made by | Command, after `DMS READ name FROM df1:` |
|---|---|---|
| `no-compression` | 1.03 | `LOW 0 HIGH 1 CMODE 0` |
| `simple` | 1.03 | `LOW 0 HIGH 5 CMODE 1` |
| `quick` | 1.03 | `LOW 0 HIGH 5 CMODE 2` |
| `medium` | 1.03 | `LOW 0 HIGH 5 CMODE 3` |
| `deep` | 1.03 | `LOW 0 HIGH 5 CMODE 4` |
| `heavy-1` | 1.11 | `LOW 0 HIGH 5 CMODE HEAVY1` |
| `heavy-2` | 1.53 | `LOW 0 HIGH 5 CMODE HEAVY2` |
| `banner` | 1.11 | `LOW 78 HIGH 79 CMODE HEAVY1 TEXT banner.txt` |
| `encrypted` | 1.11 | `LOW 40 HIGH 42 CMODE HEAVY1 ENCRYPT Amiga500` |
| `banner-encrypted` | 1.11 | as `banner`, with `ENCRYPT Amiga500` |
| `added` | 1.53 | `LOW 0 HIGH 1 CMODE HEAVY2`, then `APPEND` with `LOW 4 HIGH 5` |
