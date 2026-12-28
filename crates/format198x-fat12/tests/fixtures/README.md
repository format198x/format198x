# Test disks

These were made for these tests, and hold only files written for them. The boot code is
blanked, and each image stops soon after its last file.

- `msx-rom.img`: formatted by `CALL FORMAT` in a Panasonic CF-3300's disk ROM, running in
  MAME, as one side of 80 tracks. BASIC then saved `HELLO.BAS`, saved and deleted
  `TEXT.ASC`, and saved `AGAIN.ASC` and `MEM.BIN` (`BSAVE` of `&HA000` to `&HAFFF`).
- `macos.img`: a 360 KB disk formatted by macOS, which wrote a label, a folder, a long file
  name, an empty file and a 50,000-byte file.
- `atari-st-tos.img`: a 720 KB disk whose first sector, file tables and `AUTO` folder were
  made by a script. A program in that folder, run by TOS 1.04 in MAME, then had GEMDOS make
  the `DATA` folder, the `LEVELS` folder inside it and five files, and delete a sixth.
