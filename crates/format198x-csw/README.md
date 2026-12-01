# Compressed Square Wave (CSW)

Read standalone CSW 1.00, 1.01 and 2.00 cassette recordings as successive run lengths in samples. The consumer supplies its own playback clock. The codec borrows uncompressed RLE and uses `format198x-deflate` for bounded inflation of v2 Z-RLE. `Recording::as_bytes` returns the original recording for a byte-for-byte copy, including any v2 header extension.

Versions 1.01 and 2.00 store the initial polarity. Version 1.00 starts low. An empty recording has no pulses. The decoder preserves reserved header fields and accepts either RLE representation of a positive run length.

`decode` accepts up to four million pulses. `decode_with_limit` supplies an explicit pulse limit. Version 2 declares the pulse count, which must equal the number of runs. Writers that put the uncompressed RLE byte length in that field produce mismatches when they use extended runs.

`Recording` implements `Clone`. The pulse iterator borrows the recording because it may read its owned Z-RLE data.

The format follows the [Ramsoft CSW specification, sections 3 and 4](https://acorn.huininga.nl/pub/unsorted/software/pc/CSW/csw.html).
