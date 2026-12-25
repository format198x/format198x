# format198x-microsoft-msx-cassette

Reads and writes the files on MSX cassettes, in the format of the machines' own
BASIC, and the `.cas` images that hold them. No dependencies.

```rust
use format198x_microsoft_msx_cassette::{CassetteFile, Contents, read_cas, write_cas};

let file = CassetteFile {
    name: b"GAME".to_vec(),
    contents: Contents::Binary {
        load_address: 0x9000,
        entry_address: 0x9000,
        data: vec![0xc9; 100],
    },
};
let image = write_cas(&file.to_records()?)?;
assert_eq!(CassetteFile::read_all(&read_cas(&image)?), [Ok(file)]);
# Ok::<(), format198x_microsoft_msx_cassette::Error>(())
```

There are three kinds of file: BASIC programs as `CSAVE` stores them, text such
as `SAVE"CAS:"` writes, and machine code from `BSAVE`.

An MSX tape has no checksums, so damage can't be detected. The crate reports a
file whose contents don't reach their own end.

Many commercial tapes load a small file like these, which then reads the rest in
a format of its own. Those records are read from the image but aren't files.

`Speed` gives the length of each wave and leader, and `GAP_MS` the silence
between records, for turning a tape into sound. Sample at
48,000 Hz: at 44,100 Hz the waves don't divide evenly, and 2400 baud tapes fail
to load. The crate doesn't read sound.
