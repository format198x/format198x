# Compressed Square Wave (CSW)

Read standalone CSW 1.00 and 1.01 cassette recordings without decoding them to PCM. The reader validates the whole recording and borrows its bytes. Use `Recording::pulse_lengths` to read successive durations in samples and `Recording::as_bytes` to write back the original file. The consumer supplies its own playback clock.

Version 1.01 stores the initial polarity. Version 1.00 has no polarity field and this decoder starts it low. The decoder preserves reserved header fields and accepts either RLE representation of a positive run length. An empty recording has no pulses. Version 2 and Z-RLE are tracked in [Emu198x #1739](https://github.com/emu198x/emu198x/issues/1739).

The format follows the [Ramsoft CSW specification, sections 3 and 4](https://acorn.huininga.nl/pub/unsorted/software/pc/CSW/csw.html).
