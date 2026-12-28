# FAT12 disks are one crate for every machine

**Status:** Active, binding for `format198x-fat12`.

**Decided:** 2026-12-26. Folders added 2026-12-28.

`format198x-fat12` reads and writes the floppy layout that MS-DOS, MSX and Atari
ST disks share. Its first consumer is Build198x, which will use it to make an
MSX disk that starts a program by itself.

The name has no machine in it, as with `format198x-tzx`. One reader handles all
three machines' disks, and nothing in it asks which machine made one.
`format198x-atari-st-st` stays separate: it works out the shape of a raw `.st`
image, and knows nothing about files.

## What it owns

- The boot sector's description of the disk, the file table, the directories
  and what is in them. Folders came with the second consumer: an Atari ST
  starts programs from a folder called `AUTO`.
- The eight floppy formats from 160 to 720 KB. Other layouts with 512-byte
  sectors work too.

## What it leaves out

- **The boot sector's code.** Each machine starts a disk its own way, so the
  consumer supplies it.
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
- **A file or folder that isn't all there is an error**, and its disk doesn't
  read.
- **Folders go 32 deep at most.** That is far more than a floppy's owner would
  make, and it stops a damaged disk's folders leading back to themselves.
- **A folder that starts nowhere is empty.** Some disks use them as headings.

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
- A disk on which TOS 1.04 made folders, in MAME, is in the tests. In the other
  direction, TOS started a program from the `AUTO` folder of a disk this crate
  wrote and added more folders to it, and macOS read everything on it.
- Folders were compared with pyfatfs 1.1.0 on 300 Atari ST images from the same
  collection, by name, length and checksum. It read 254, and 205 of those could
  also be read by pyfatfs. 203 were the same, with 4,910 files
  in 598 folders. The other two are copies of a demo that keeps raw data where
  its directory should be.
- The images themselves aren't in this repository.
