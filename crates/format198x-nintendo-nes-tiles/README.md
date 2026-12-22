# NES tile data

Encode and decode indexed 8×8 CHR patterns, 32×30 nametables and their
attribute tables, and 32-byte palette uploads for the Nintendo NES. The
functions accept palette indices or native colour numbers. The caller chooses
palettes, decides which tiles share a pattern and builds the cartridge.

The PPU layouts follow Ricoh's *RP2C02 Standard Development Specification*
(KA-A002-B, pp. 20–22) and NESdev's PPU pattern, attribute and palette tables.
The five-byte block record is the convention in Build198x's NES tile
converter plan. Games can include those records in their own tables.
