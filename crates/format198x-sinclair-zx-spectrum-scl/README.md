# SCL archives of TR-DOS files

SCL stores a catalogue followed by the files' whole sectors. It starts with
`SINCLAIR`, a one-byte file count, and one 14-byte TR-DOS descriptor per file.
The descriptor's last byte is its sector count. Each file retains its final
sector padding. Disk geometry, labels, and allocation are properties of the
destination disk.

The [Playing AMD Copier guide reproduced in Virtual Worlds #1](https://zxpress.ru/en/ezines/virtual-worlds/01/complete-analysis-of-zx-spectrum-file-formats-used-on-the-internet-and-emulators-description-of-trd)
describes the trailing sum of all preceding bytes. The four-byte sum is
little-endian. [Spectron's writer](https://github.com/oldbit-com/Spectron/blob/main/src/Spectron.Emulation/Devices/Beta128/Image/SclDiskImage.cs)
writes the same layout with the trailer absent. The decoder accepts both
variants when their lengths match the catalogue exactly. A present checksum
must match, and partial or additional trailer bytes are rejected. The archive
reports which variant it used so a caller can reproduce it. The decoder
accepts ASCII case variants of the signature. The encoder writes `SINCLAIR`.

The codec preserves descriptors and sector data in order. The consumer
chooses the target disk geometry and checks its catalogue and sector capacity
when packing those files.
