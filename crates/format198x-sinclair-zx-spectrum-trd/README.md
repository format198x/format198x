# TR-DOS disk images

This crate checks the TR-DOS information sector and exposes raw 256-byte
sectors from TRD images. It supports 40- and 80-track media
with one or two sides. Double-sided images interleave sides within each
physical track.

Sector numbers in the API are zero-based. A guest controller can translate
its one-based sector register when calling the codec. A validated image can be
copied byte for byte, including unused sectors and directory records.

Many TRD files leave out the unused end of the disk. `decode` accepts only
full-size images. `Disk::from_bytes` also reads a short one, with zeros for the
missing sectors, as long as it has the whole first track. If a file in the
catalogue has data past the end of the image, the image is damaged and is
refused; deleted files don't count.

`pack_files` builds a new disk from TR-DOS file descriptors and whole data
sectors, including the catalogue and disk information. It preserves the
metadata on each file and allocates its sectors consecutively. The caller
controls the geometry and the disk label.

`Disk` changes the files on an image: it adds one, deletes one, or adds data to
the end of one, and keeps the catalogue and the disk information in step.

`directory` reads the catalogue alone, from a full-size or a short image, and
does not check the files.
`hobeta_header` makes the header of a Hobeta file, which keeps one TR-DOS file
outside a disk image. Its layout is from the *comp.sys.sinclair ZX Spectrum FAQ:
File Formats* (2 May 2000).

See the Sinclair Wiki's [TR-DOS filesystem](https://sinclair.wiki.zxnet.co.uk/wiki/TR-DOS_filesystem)
page and the Kaitai Struct grammar `tr_dos_image.ksy` in `kaitai_struct_formats`
for the logical track order and information-sector fields.
