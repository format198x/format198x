# format198x-commodore-cassette

Reads and writes program files on Commodore 64 and VIC-20 cassettes, in the
format of the machines' own KERNAL. No dependencies.

A program is a header, which gives its name and addresses, then its bytes. The
KERNAL writes each of them twice. Every byte has a parity bit and every block a
checksum, so damage is reported, not returned as data.

```rust
use format198x_commodore_cassette::{Program, ProgramKind, Timing};

let program = Program {
    kind: ProgramKind::Relocatable,
    name: b"GAME".to_vec(),
    load_address: 0x0801,
    data: vec![0x60; 100],
};
let pulses = program.to_pulses(&Timing::C64_PAL)?;
assert_eq!(Program::read_all(&pulses), [Ok(program)]);
# Ok::<(), format198x_commodore_cassette::Error>(())
```

The tape is a list of pulse lengths, in cycles of the machine's clock. That is
what a `.tap` image holds, so
[`format198x-commodore-c64-tap`](https://crates.io/crates/format198x-commodore-c64-tap)
reads and writes them as they are.

`Block::read_all` gives each copy of each block, and says whether it is intact.

Many commercial tapes load a small program like these, which then reads the rest
in a faster format of its own. Those fast formats are passed over. So are
sequential files.

The two machines record programs in the same way, at slightly different speeds:
`Timing::C64_PAL` and `Timing::VIC_20`. The PET's tapes are closely related, but
nothing here has been tested with them.
