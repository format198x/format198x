# FAT12 disks are one crate for every machine

**Status:** Active, binding for `format198x-fat12`.

**Decided:** 2026-12-26.

`format198x-fat12` reads and writes the floppy layout that MS-DOS, MSX and Atari
ST disks share. Its first consumer is Build198x, which will use it to make an
MSX disk that starts a program by itself.

The name has no machine in it, as with `format198x-tzx`. One reader handles all
three machines' disks, and nothing in it asks which machine made one.
`format198x-atari-st-st` stays separate: it works out the shape of a raw `.st`
image, and knows nothing about files.

## What it owns

- The boot sector's description of the disk, the file table and the root
  directory.
- The eight floppy formats from 160 to 720 KB. Other layouts with 512-byte
  sectors work too.

## What it leaves out

- **The boot sector's code.** Each machine starts a disk its own way, so the
  consumer supplies it.
- **Folders.** They are named but not read, and a disk with any can't be
  written, so nothing is lost without a word.
- **Long file names, FAT16 and FAT32.**
- **Changing a disk in place.** A caller reads a disk, changes its files and
  writes it again, which also packs them.

## Judgement calls

- **The boot sector describes the disk, when it makes sense.** Otherwise the
  first byte of the file table picks one of the eight formats, as MS-DOS 1 did.
- **Gaps in the boot sector are filled in.** Some Atari ST formatters leave the
  reserved sectors, table count or media byte as zero. These are read as one,
  two and zero.
- **Bytes 20 and 21 of a directory entry are ignored.** FAT32 keeps part of the
  file's position there, but the MSX leaves other values in them.
- **A file that isn't all there is an error**, and its disk doesn't read.

## Evidence

- A disk formatted and saved to by a Panasonic CF-3300's disk ROM in MAME, and
  one written by macOS, are in the tests.
- macOS mounted disks written in all eight formats, and read back the files.
- On 499 MSX and 300 Atari ST images sampled at random from the TOSEC
  collection, it was compared with pyfatfs 1.1.0, by the length and checksum of
  each file in the root directory. The images' boot sectors were first filled in
  where pyfatfs insists on PC values. It read 442 and 258, and all 440 and 256
  that pyfatfs could also read were the same. The rest were refused: most keep
  raw data where the directory should be, and some have a damaged or false entry.
- The images themselves aren't in this repository, and folders weren't compared.
