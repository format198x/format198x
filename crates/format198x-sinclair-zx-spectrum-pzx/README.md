# Perfect ZX Tape (PZX)

This crate reads and writes the PZX v1 block layout. It gives a tape player
the pulse runs, data symbols, pause levels and stop condition in reference
T-states. It keeps unknown blocks and metadata intact when rewriting a file.

The codec validates lengths and major versions and leaves compressed
repetitions in place. The player chooses the playback clock, resolves
48K-only stops and limits expansion according to its own resources.

The fixture in `tests/fixtures` was assembled with Asm198x 0.0.74 and
converted from TAP using Patrik Rak's
[PZX tools](https://github.com/kounch/pzxtools/tree/b04a0bbc32f5db1370dae4a1c09740c0719f950e).
To regenerate it from the fixture directory:

```sh
asm198x --dialect pasmonext --tapbas replay.asm -o replay.tap
tap2pzx replay.tap > replay.pzx
pzx2txt replay.pzx
```

The source program stores `$C7` at `$9000` when run. The integration test
checks the pilot and data bytes reported by the independent tool and the
complete tape round-trip. These checks qualify the file layout.
