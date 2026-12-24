# LHA is a cross-system crate that only reads

**Status:** Active, binding for `format198x-lha`.

**Decided:** 2026-12-24.

Play198x needs to look inside LHA archives, as it does ZIPs. The Atari ST's
packed YM tunes and Emu198x's plan for WHDLoad games need the same thing. New
formats start here, with Play198x as the first consumer.

## The name

`format198x-lha`, with no system in it. An archive reads the same way whichever
machine made it, so it passes the test that named `format198x-tzx`
([`tzx-is-a-cross-system-standard.md`](tzx-is-a-cross-system-standard.md)).
One header rule does look at the byte that says which program wrote the
archive, but it corrects that program's mistake and changes nothing after it.

## What it owns

- Header levels 0, 1 and 2, and their checksums.
- Unpacking `-lh0-`, `-lh1-`, `-lh4-`, `-lh5-`, `-lh6-`, `-lh7-` and `-lz4-`.
- Whether a path stays inside the folder being unpacked into.

## What it leaves out

- **Writing.** Nothing needs it.
- **Level 3 headers, and the `-lh2-`, `-lh3-`, `-lz5-`, `-lzs-` and `-pm?-`
  methods.** All are rare. The error names what was found, so a real file that
  needs one will say so.
- **Unwrapping MacBinary.** The CRC covers the wrapped file.

## Judgement calls

- **`-lh1-` is in**, though the first sample of WHDLoad archives has none.
  LHarc wrote nothing else that packed, so early archives need it.
- **Paths keep their original bytes.** The archive doesn't say which character
  set they use, and guessing would lose names.
- **LHA for OS-9/68K gives level 2 header sizes two bytes short.** We add them
  back for archives marked `K`.
- **LHARK's own `-lh7-` is reported as damaged.** Nothing in the header tells it
  from the real one.

## Evidence

- **Lhasa**, an independent reader, unpacks the same files from archives our
  tests write, for every method and header level. CI runs this, so the crate
  starts at level 1.
- **Real archives:** 969 WHDLoad archives, holding 36,251 files, unpack to the
  same bytes as Lhasa's, with every CRC right. All are level 1, `-lh0-` and
  `-lh5-`.
- **Other archivers:** Lhasa's own test archives, from LHA programs on eleven
  systems, agree wherever the method and header are ones we read, apart from
  MacBinary files and paths we refuse.
