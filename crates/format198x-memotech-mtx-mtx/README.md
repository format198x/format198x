# format198x-memotech-mtx-mtx

Read and write **Memotech MTX `.mtx` tape images and `.RUN` programs** in Rust.

A `.mtx` file is what an MTX cassette carries: an `$FF` byte and 15-byte name (absent in a common headerless variant), the system-variables base, the system variables and the BASIC program from `$4000`. A quarter of files with this extension are something else, so the reader validates rather than trusts. `.RUN` programs — a load address, a length and the code — are covered too. The crate is dependency-free and returns typed errors for malformed input. The writer refuses what its own reader would read back differently, such as a tape name ending in a space (the name field is space padded, so the reader trims it).

```rust
use format198x_memotech_mtx_mtx::RunProgram;

let run = RunProgram { code_base: 0x8000, code: vec![0xC3, 0x00, 0x80] };
assert_eq!(RunProgram::parse(&run.encode()?)?, run);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Layouts: Andy Key (MEMU's author), "Formats" <http://www.nyangau.org/memu/formats.htm>, and the project's own measurements (unpublished): classifying the 114 files of the TOSEC Memotech MTX (MTX) game set. The `.RUN` layout is documented by MEMU's author but not checked against a real file.

## Provenance

Graduated from Emu198x's `format-memotech-mtx` crate (emu198x/emu198x@c7b3834297), whose history of 1 commit stays in that repository.

## Licence

GPL-2.0-or-later.
