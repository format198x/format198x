# Format198x owns the tile byte layouts

**Status:** Active.

**Decided:** 2026-12-22.

Build198x #136 needs the byte layouts for NES graphics and a Master System
layout to check that its conversion pipeline can use a different machine
profile. We agreed to keep the split between the projects. The tile codecs
start here so Build198x can use them without owning the byte layouts.
This is a specific exception to the usual graduation sequence.

Build198x owns palette assignment, image conversion, deduplication, and
budgets. These codecs take indexed pixels and map or palette entries. The
NES crate also reads and writes the converter's five-byte block records.
The Master System codec gives the converter a second layout for tests.
Build198x ships the NES profile under its existing demand gate.

The NES layout follows Ricoh's *RP2C02 Standard Development Specification*
(KA-A002-B, pp. 20–22) and the NESdev PPU tables. The Mode 4 layout follows
Sega's *Software Reference Manual for the Sega Mark III* (1986).
