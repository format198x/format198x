use format198x_atari_st_ym::{ATARI_ST_CLOCK, Effect, Error, Timer, Version, parse};

type Frames = Vec<[u8; 16]>;

/// A YM5 or YM6 file. Bit 0 of `attributes` says whether to interleave.
fn tune(name: &[u8; 4], attributes: u32, drums: &[&[u8]], frames: &Frames) -> Vec<u8> {
    let mut bytes = [&name[..], b"LeOnArD!"].concat();
    bytes.extend((frames.len() as u32).to_be_bytes());
    bytes.extend(attributes.to_be_bytes());
    bytes.extend((drums.len() as u16).to_be_bytes());
    bytes.extend(1_773_400_u32.to_be_bytes());
    bytes.extend(50_u16.to_be_bytes());
    bytes.extend(1_u32.to_be_bytes());
    bytes.extend([0, 2, 9, 9]);
    for drum in drums {
        bytes.extend((drum.len() as u32).to_be_bytes());
        bytes.extend(*drum);
    }
    bytes.extend(b"Title\0Author\0\0");
    if attributes & 1 != 0 {
        bytes.extend((0..16).flat_map(|register| frames.iter().map(move |frame| frame[register])));
    } else {
        bytes.extend(frames.iter().flatten());
    }
    bytes.extend(b"End!");
    bytes
}

fn numbered() -> Frames {
    (0..3)
        .map(|frame| std::array::from_fn(|register| frame * 16 + register as u8))
        .collect()
}

#[test]
fn reads_the_header_and_either_order() {
    for attributes in [0, 1] {
        let ym = parse(&tune(b"YM6!", attributes, &[], &numbered())).unwrap();
        assert_eq!(ym.version, Version::Ym6);
        assert_eq!((ym.clock, ym.rate, ym.loop_frame), (1_773_400, 50, 1));
        assert_eq!(ym.title, b"Title");
        assert_eq!(ym.author, b"Author");
        assert!(ym.comment.is_empty());
        assert_eq!(ym.frames, numbered());
    }
}

#[test]
fn keeps_only_the_bits_the_chip_has() {
    let ym = parse(&tune(b"YM5!", 1, &[], &vec![[0xFE; 16], [0xFF; 16]])).unwrap();
    let frame = ym.frame(0).unwrap();
    assert_eq!(
        frame.registers,
        [
            0xFE, 0x0E, 0xFE, 0x0E, 0xFE, 0x0E, 0x1E, 0x3E, 0x1E, 0x1E, 0x1E, 0xFE, 0xFE
        ]
    );
    assert_eq!(frame.envelope, Some(0x0E));
    assert_eq!(ym.frame(1).unwrap().envelope, None);
    assert_eq!(ym.frame(2), None);
}

/// One frame whose first effect is `one` and second is `two`, on a tune with
/// one drum. Both volumes ask for 0x10 plus a level, or for drum 0.
fn effects(name: &[u8; 4], one: u8, two: u8, volume: u8) -> [Option<Effect>; 2] {
    let mut frame = [0; 16];
    (frame[1], frame[6], frame[14]) = (one, 0x20, 28);
    (frame[3], frame[8], frame[15]) = (two, 0xE0 | volume, 1);
    (frame[9], frame[10]) = (volume, volume);
    let ym = parse(&tune(name, 1, &[&[1, 2]], &vec![frame])).expect("a whole tune");
    ym.frame(0).expect("its one frame").effects
}

#[test]
fn reads_ym6_effects() {
    let fast = Timer {
        divider: 4,
        count: 28,
    };
    let slow = Timer {
        divider: 200,
        count: 1,
    };
    assert_eq!((fast.period(), slow.period()), (112, 200));
    assert_eq!(
        effects(b"YM6!", 0x10, 0xE0, 0x1A),
        [
            Some(Effect::Sid {
                voice: 0,
                level: 10,
                timer: fast
            }),
            Some(Effect::SyncBuzzer {
                voice: 1,
                shape: 10,
                timer: slow
            }),
        ]
    );
    assert_eq!(
        effects(b"YM6!", 0x70, 0xB0, 0),
        [
            Some(Effect::Drum {
                voice: 2,
                sample: 0,
                timer: fast
            }),
            Some(Effect::SinusSid {
                voice: 2,
                level: 0,
                timer: slow
            }),
        ]
    );
    // No voice, then a drum the tune doesn't have.
    assert_eq!(effects(b"YM6!", 0x40, 0x50, 1), [None; 2]);
}

#[test]
fn ym5_has_one_place_for_each_effect() {
    let fast = Timer {
        divider: 4,
        count: 28,
    };
    let slow = Timer {
        divider: 200,
        count: 1,
    };
    // The top two bits mean something else in YM5.
    assert_eq!(
        effects(b"YM5!", 0xD0, 0xA0, 0),
        [
            Some(Effect::Sid {
                voice: 0,
                level: 0,
                timer: fast
            }),
            Some(Effect::Drum {
                voice: 1,
                sample: 0,
                timer: slow
            }),
        ]
    );
}

#[test]
fn a_stopped_timer_is_no_effect() {
    let mut frame = [0; 16];
    (frame[1], frame[6], frame[14]) = (0x10, 0x20, 0);
    (frame[3], frame[8], frame[15]) = (0x10, 0, 9);
    let ym = parse(&tune(b"YM6!", 1, &[], &vec![frame])).unwrap();
    assert_eq!(ym.frame(0).unwrap().effects, [None; 2]);
}

#[test]
fn drums_come_out_one_way() {
    let drums = |attributes| {
        let ym = parse(&tune(
            b"YM6!",
            attributes,
            &[&[0x00, 0x7F, 0xF3], &[]],
            &numbered(),
        ));
        let ym = ym.unwrap();
        assert!(ym.drums[1].is_empty());
        (ym.drums[0].clone(), ym.drums_are_levels)
    };
    assert_eq!(drums(1), (vec![0x00, 0x7F, 0xF3], false));
    assert_eq!(drums(3), (vec![0x80, 0xFF, 0x73], false));
    assert_eq!(drums(5), (vec![0x0, 0xF, 0x3], true));
}

/// Registers of two frames, in the order YM2 and YM3 use.
fn dump(name: &[u8; 4], frames: [[u8; 14]; 2]) -> Vec<u8> {
    let registers = (0..14).flat_map(|register| frames.map(|frame| frame[register]));
    name.iter().copied().chain(registers).collect()
}

#[test]
fn reads_ym3_with_and_without_a_loop() {
    let frames = [[1; 14], [2; 14]];
    let ym = parse(&dump(b"YM3!", frames)).unwrap();
    assert_eq!(
        (ym.version, ym.clock, ym.rate),
        (Version::Ym3, ATARI_ST_CLOCK, 50)
    );
    assert_eq!((ym.frames.len(), ym.loop_frame), (2, 0));
    assert_eq!(
        ym.frames[1],
        [2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0]
    );
    assert_eq!(ym.frame(1).unwrap().effects, [None; 2]);

    let looped = |to: u32| [dump(b"YM3b", frames), to.to_le_bytes().to_vec()].concat();
    let ym = parse(&looped(1)).unwrap();
    assert_eq!((ym.frames.len(), ym.loop_frame), (2, 1));
    assert_eq!(parse(&looped(2)).unwrap().loop_frame, 0, "past the end");
}

#[test]
fn ym2_names_the_drums_it_lacks() {
    let mut frames = [[0xFF; 14], [0; 14]];
    (frames[0][10], frames[0][12]) = (0x85, 77);
    (frames[1][11], frames[1][12], frames[1][13]) = (3, 4, 0);
    let ym = parse(&dump(b"YM2!", frames)).unwrap();
    let [first, second] = [0, 1].map(|index| ym.frame(index).unwrap());
    let timer = Some(Timer {
        divider: 4,
        count: 77,
    });
    assert_eq!(
        first.effects[0],
        Some(Effect::MissingDrum { number: 5, timer })
    );
    assert_eq!((first.envelope, second.envelope), (None, Some(10)));
    assert_eq!((second.registers[11], second.registers[12]), (3, 0));
    assert_eq!(second.effects, [None; 2]);
}

#[test]
fn allows_missing_effect_registers() {
    let whole = tune(b"YM5!", 1, &[], &numbered());
    let body = whole.len() - 4 - 3 * 16;
    let ym = parse(&whole[..body + 14 * 3 + 1]).unwrap();
    assert_eq!(ym.frames[0][13..], [13, 14, 0]);
    assert_eq!(ym.frames[2][13..], [45, 0, 0]);
    assert_eq!(parse(&whole[..body + 14 * 3 - 1]), Err(Error::Truncated));
}

#[test]
fn refuses_what_it_cannot_read() {
    assert_eq!(parse(b""), Err(Error::NotYm));
    assert_eq!(parse(b"YM7!LeOnArD!"), Err(Error::NotYm));
    assert_eq!(parse(b"YM6!LeOnArd!"), Err(Error::NotYm));
    assert_eq!(parse(b"YM3!"), Err(Error::Truncated));
    assert_eq!(parse(b"YM4!LeOnArD!"), Err(Error::Unsupported("YM4")));
    for name in ["MIX1", "YMT1", "YMT2"] {
        let bytes = [name.as_bytes(), b"LeOnArD!"].concat();
        assert_eq!(parse(&bytes), Err(Error::Unsupported(name)));
    }
    let good = tune(b"YM6!", 0, &[&[1, 2, 3]], &numbered());
    for len in 12..good.len() - 4 {
        assert_eq!(parse(&good[..len]), Err(Error::Truncated), "{len}");
    }
    for field in [22..26, 26..28, 12..16] {
        let mut bytes = good.clone();
        bytes[field.clone()].fill(0);
        let error = if field.start == 12 {
            Error::Truncated
        } else {
            Error::BadHeader
        };
        assert_eq!(parse(&bytes), Err(error));
    }
    let mut endless = good;
    endless[12..16].fill(0xFF);
    assert_eq!(parse(&endless), Err(Error::Truncated));
}
