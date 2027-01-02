# DMS archives are read whole, and only read

**Status:** Active, binding for `format198x-commodore-amiga-dms`.

**Decided:** 2027-01-02.

`format198x-commodore-amiga-dms` reads the disk in a DMS (Disk Masher System)
archive, which is how Amiga disks were sent over modems. Its first consumer is
Emu198x, which will use it to open `.dms` files.

DMS has no published specification. The reference is xDMS 1.3, whose author
placed it in the public domain. The code here was written from its algorithms.

## What it owns

- All seven ways of packing a track, and the encryption.
- Putting the tracks together as the bytes of an ADF.
- The banner and the `FILE_ID.DIZ` text, as bytes.

## What it leaves out

- **Making archives.** Nothing in the family needs to.
- **The files on the disk.** `format198x-commodore-amiga-adf` reads those.
- **DMS archives of files rather than disks.** They are refused.

## Judgement calls

- **The disk is always 80 cylinders.** Large disks were often sent as two
  archives, so cylinders an archive doesn't cover read as zeros, and `missing`
  lists them. The caller decides whether half a disk is any use.
- **A cylinder inside the archive's own range that isn't there is an error.**
  DMS writes a blank for a cylinder with nothing on it, so a gap is damage.
- **The last copy of a cylinder wins.** Two of the archives tried hold cylinder 0
  twice, and the same disks are known as ADFs that have the second one.
- **Everything is checked.** A wrong checksum in the header, a track's header,
  its packed data or what it unpacks to is an error, and no disk is returned.
- **A damaged banner or text is left out** and the disk still reads.
- **Bytes after the last track are ignored.** Many files have padding or an
  advert there.
- **The password is needed only for the first bytes.** Each byte's key comes
  from the ones before it, so a wrong password spoils about 16 bytes and the
  rest still decrypts. The checksums catch it when those bytes matter.
- **An unpacked track can be at most 32,000 bytes, and an archive 256
  tracks**, so a small hostile file can't ask for much memory.

## Evidence

- Disk Masher 1.03, 1.11 and 1.53, running in Emu198x, packed a disk of test
  data made for this crate. Those archives are in the tests. Between them they
  cover every mode, a banner, a password, and tracks added later.
- On 161 archives picked from Aminet, it was compared with xDMS 1.3.2. Both
  unpacked 159, with 11,402 tracks in all seven modes, and every byte was the
  same. Both refused the other two. One was cut short in downloading, and a full
  copy also matches. The other has a wrong checksum in track 59.
- 126 of the 128 whole disks among them match an ADF in TOSEC's lists by size and
  CRC-32.
- CI unpacks the test archives with xDMS too, and a high density one built by
  hand. No real high density archive was found to try.
- The Aminet archives aren't in this repository.
