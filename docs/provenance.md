# Where each package's code comes from

A package moves from GPL-2.0-or-later to MIT OR Apache-2.0 after someone has read it
and looked for borrowed code. This page records those checks.

"Clear" means we read the package's code and found nothing taken from a copyleft
program. It is not proof that the code is original, and we don't claim a clean room:
the code was written with the help of language models, which may have seen other
people's programs. Facts about a format, such as a field's offset, aren't code.

Versions published before the change keep the licence they came with.

## Checked on 24 December 2026, at `c1cef61`

All of `src/` was read in each package. Every one was clear.

| Package | Where its facts come from |
|---|---|
| `tzx` | The TZX 1.20 specification |
| `z80` | World of Spectrum's page on Gerton Lunter's `.z80` format |
| `sna` | World of Spectrum's snapshot format page |
| `tap` | Logan and O'Hara, *The Complete Spectrum ROM Disassembly* (Melbourne House, 1983); the Sinclair BASIC manual |
| `mdr` | The Interface 1 ROM, for the checksum. We have found no published document for the file layout, the size limits or the write-protect byte, so those facts come from libspectrum's behaviour |
| `pzx` | Patrik Rak's PZX specification |
| `scl` | The AMD Copier guide reproduced in *Virtual Worlds* 1 |
| `trd` | The Sinclair Wiki's TR-DOS filesystem page |
| `bas` | *The Complete Spectrum ROM Disassembly* and what the 48K ROM itself prints and stores |
| `csw` | Ramsoft's CSW specification |
| `deflate` | RFC 1950, 1951 and 1952. The encoder's search settings are zlib's values, credited in the code |
| `amstrad-cpc-dsk` | Marco Vieth's *CPCEMU documentation* v1.6 beta (2001); the Extended DSK Rev. 5 definition; Amstrad's *ZX Spectrum +3 User Manual* |

The three `tests/corpus.rs` files in `tzx`, `z80` and `sna` are the exception. They
build the report that Fuse's `tzxlist` or `snapdump` should print, and follow those
tools' own code to do it. They stay GPL-2.0-or-later, say so at the top, and are left
out of the published packages. Versions up to `tzx` 0.2.0, `z80` 0.4.1 and `sna` 0.2.0
include them.

The tests in the other packages were read in part. They hold output from other tools
for our own files, and no code from them.
