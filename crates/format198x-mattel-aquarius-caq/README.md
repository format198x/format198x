# format198x-mattel-aquarius-caq

Reads and writes `.caq` images of Mattel Aquarius cassettes. No dependencies.

```rust
use format198x_mattel_aquarius_caq::{Recording, read_caq, write_caq};

// 10 CLS, as it sits in memory from $3901.
let program = Recording::Program {
    name: b"HELLO".to_vec(),
    data: b"\x07\x39\x0a\x00\x8c\x00\x00\x00".to_vec(),
};
let tape = [program, Recording::Array(vec![0x20; 8])];
let image = write_caq(&tape)?;
assert_eq!(read_caq(&image)?, tape);
# Ok::<(), format198x_mattel_aquarius_caq::Error>(())
```

A `.caq` file is the bytes on the tape and nothing else. There are two kinds of
recording:

| Recording | Saved by | Bytes |
|---|---|---|
| Program | `CSAVE "NAME"` | leader, six-byte name, leader, program, 15 zeros |
| Array | `CSAVE* A` | leader, `######`, array, 15 zeros |

A leader is twelve `$FF` bytes and a zero.

Most machine-code games come as two files. The first is a short BASIC program,
and the second is an array that holds the machine code. A file can also hold
several recordings, one after another.

Nothing on the tape gives an array's length or checks any byte. The machine
reads as many bytes as its `DIM` asks for. So an array here is everything up to
the next recording, without the closing zeros, and damage can't be detected.

The crate works in bytes. It doesn't make or read sound.
