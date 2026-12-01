use format198x_sinclair_zx_spectrum_pzx::{Block, Error, Kind, PulseRun, decode, encode};

#[test]
fn independently_authored_tape_preserves_pilots_and_data() {
    let source = include_bytes!("fixtures/replay.pzx");
    let blocks = decode(source).expect("reference tape");
    assert_eq!(blocks.len(), 9);
    let Kind::Pulses(pilot) = blocks[1].kind() else {
        panic!("first pilot");
    };
    assert_eq!(
        pilot.runs().collect::<Vec<_>>(),
        [
            PulseRun {
                count: 8063,
                duration: 2168
            },
            PulseRun {
                count: 1,
                duration: 667
            },
            PulseRun {
                count: 1,
                duration: 735
            },
        ]
    );
    let Kind::Data(data) = blocks[8].kind() else {
        panic!("code data");
    };
    assert_eq!(data.bit_count, 64);
    assert!(data.high);
    assert_eq!(data.tail, 945);
    assert_eq!(data.bytes(), [0xff, 0x3e, 0xc7, 0x32, 0, 0x90, 0xc9, 0x6d]);
    assert_eq!(data.symbol(false).collect::<Vec<_>>(), [855, 855]);
    assert_eq!(data.symbol(true).collect::<Vec<_>>(), [1710, 1710]);
    assert_eq!(encode(&blocks).expect("valid tape"), source);
}

#[test]
fn extended_pulses_zero_edges_and_partial_bits_remain_explicit() {
    let encoded_runs = [0x8003u16, 0, 0x8000, 0xfedc, 0xffff, 0xffff, 0xabcd];
    let runs = encoded_runs
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    let pulse_block = Block::new(*b"PULS", &runs).expect("pulses");
    let Kind::Pulses(pulses) = pulse_block.kind() else {
        panic!("pulses");
    };
    assert_eq!(
        pulses.runs().collect::<Vec<_>>(),
        [
            PulseRun {
                count: 3,
                duration: 0
            },
            PulseRun {
                count: 1,
                duration: 0xfedc
            },
            PulseRun {
                count: 0x7fff,
                duration: 0x7fff_abcd
            },
        ]
    );

    let encoded_data = [
        3,
        0,
        0,
        0x80, // high initial level, 3 bits
        0,
        0, // no tail
        2,
        1, // two pulses for 0, one for 1
        0,
        0,
        1,
        0,
        2,
        0,           // symbols
        0b101_11111, // unused low bits are not emitted
    ];
    let data_block = Block::new(*b"DATA", &encoded_data).expect("data");
    let Kind::Data(data) = data_block.kind() else {
        panic!("data");
    };
    assert!(data.high);
    assert_eq!(data.tail, 0);
    assert_eq!(data.bits().collect::<Vec<_>>(), [true, false, true]);
    assert_eq!(data.symbol(false).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(data.symbol(true).collect::<Vec<_>>(), [2]);
}

#[test]
fn metadata_pause_stop_and_unknown_blocks_round_trip() {
    let blocks = [
        Block::new(*b"PZXT", &[1, 20, b'T']).expect("future minor"),
        Block::new(*b"PAUS", &[1, 0, 0, 0x80, 9]).expect("high pause"),
        Block::new(*b"BRWS", b"Game").expect("browse"),
        Block::new(*b"STOP", &[1, 0]).expect("conditional stop"),
        Block::new(*b"STOP", &[2, 0]).expect("unknown stop flags"),
        Block::new(*b"xtra", b"opaque").expect("extension"),
    ];
    let bytes = encode(&blocks).expect("v1 tape");
    assert_eq!(decode(&bytes).expect("reopen"), blocks);
    assert_eq!(
        blocks[1].kind(),
        Kind::Pause {
            high: true,
            duration: 1
        }
    );
    assert_eq!(blocks[2].kind(), Kind::Browse(b"Game"));
    assert_eq!(blocks[3].kind(), Kind::Stop { only_48k: true });
    assert_eq!(blocks[4].kind(), Kind::Stop { only_48k: false });
    assert_eq!(blocks[5].kind(), Kind::Unknown);
}

#[test]
fn rejects_truncation_and_unsupported_appended_versions() {
    assert_eq!(decode(b"TAP!"), Err(Error::MissingHeader));
    assert_eq!(
        decode(b"PZXT\x02\0\0\0\x01"),
        Err(Error::Truncated { offset: 0 })
    );
    assert_eq!(
        decode(b"PZXT\x02\0\0\0\x01\0PZXT\x02\0\0\0\x02\0"),
        Err(Error::UnsupportedMajor(2)),
    );
    for (tag, payload) in [
        (*b"PZXT", &b"\x01"[..]),
        (*b"PULS", b"\x00\x80"),
        (*b"PULS", b"\x01\x80"),
        (*b"DATA", b"\xff\xff\xff\x7f\0\0\0\0"),
        (*b"DATA", b"\0\0\0\0\0\0\x01\0"),
        (*b"PAUS", b"\0"),
        (*b"STOP", b""),
    ] {
        assert_eq!(Block::new(tag, payload), Err(Error::Malformed(tag)));
    }
    assert_eq!(encode(&[]), Err(Error::MissingHeader));
}
