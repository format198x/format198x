use crate::{Seeds, noise, runs};

pub fn all(s: &mut Seeds) {
    basic(s);
    tape(s);
    tzx(s);
    pzx(s);
    snapshots(s);
    rzx_szx(s);
    zx80_zx81_scr(s);
    other_tapes(s);
    csw(s);
    deflate(s);
    snk(s);
    next(s);
}

const SPEC_TEXT: &str = "10 REM seed program\n20 LET a=1: LET b=2.5\n30 FOR i=1 TO 10: PRINT i;\" \";: NEXT i\n40 IF a=1 THEN GO TO 100\n50 PRINT \"HELLO\";TAB 5;a;AT 2,3;\"X\"\n100 BORDER 2: PAPER 0: INK 7: CLS\n110 LET a$=\"text\": LET c$=a$+\"more\"\n120 POKE 23606,0: PRINT PEEK 23606\n130 DIM d(3,3): DIM e$(5)\n140 DEF FN f(x)=x*x+1\n150 PRINT FN f(3)\n160 LET n=1E10+0.25-1/3\n170 PRINT n; ABS -5; INT 2.7; SQR 16\n180 GO SUB 1000\n190 RANDOMIZE USR 32768\n1000 RETURN\n";

fn basic(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_bas as b;
    let ok = |x: &[u8]| b::list(x).is_ok() || b::tokenise(&String::from_utf8_lossy(x)).is_ok();
    let prog = b::tokenise(SPEC_TEXT).expect("tokenise").bytes;
    let tiny = b::tokenise("10 PRINT 1\n").expect("tokenise").bytes;
    s.target(
        "sinclair-zx-spectrum-bas",
        ok,
        vec![
            ("program.bin", prog),
            ("tiny.bin", tiny),
            ("program.txt", SPEC_TEXT.as_bytes().to_vec()),
            ("small.txt", b"10 PRINT \"A\"\n20 GO TO 10\n".to_vec()),
        ],
    );
}

fn tape(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_tap as t;
    let hdr = |kind: t::HeaderKind, name: &str, len: u16, p1: u16, p2: u16| {
        t::Header::new(kind, name, len, p1, p2).block()
    };
    let prog = b"\x00\x0a\x05\x00\xf5\"hi\"\x0d".to_vec();
    let std = vec![
        hdr(
            t::HeaderKind::Program,
            "SEED",
            prog.len() as u16,
            10,
            prog.len() as u16,
        ),
        t::TapBlock::data(prog),
        hdr(t::HeaderKind::Code, "CODE", 100, 0x8000, 32768),
        t::TapBlock::data(noise(100, 1)),
        hdr(t::HeaderKind::NumberArray, "NUMS", 20, 0x4100, 32768),
        t::TapBlock::data(noise(20, 2)),
        hdr(t::HeaderKind::CharacterArray, "CHARS", 10, 0x4200, 32768),
        t::TapBlock::data(noise(10, 3)),
    ];
    let odd = vec![
        t::TapBlock::new(0x00, noise(17, 4)).with_parity(t::Parity::Stored(0x55)),
        t::TapBlock::new(0xFF, noise(5, 5)).with_parity(t::Parity::Missing),
        t::TapBlock::new(0x80, vec![]),
        t::TapBlock::new(0x07, noise(3000, 6)),
    ];
    let mut zero_len = t::encode(&std[..2]).expect("encode");
    zero_len.extend_from_slice(&[0, 0]);
    s.target(
        "sinclair-zx-spectrum-tap",
        |b| t::decode(b).is_ok(),
        vec![
            ("standard", t::encode(&std).expect("encode")),
            ("odd-blocks", t::encode(&odd).expect("encode")),
            ("zero-length-block", zero_len),
            ("empty", Vec::new()),
        ],
    );
}

fn tzx(s: &mut Seeds) {
    use format198x_tzx as z;
    let le16 = |n: u16| n.to_le_bytes().to_vec();
    let le24 = |n: u32| n.to_le_bytes()[..3].to_vec();
    let cat = |parts: &[&[u8]]| parts.concat();
    let data = noise(40, 1);
    let mut blocks = vec![
        z::Block::standard_speed(1000, &data).expect("blk"),
        z::Block::new(
            0x11,
            cat(&[
                &le16(2168),
                &le16(667),
                &le16(735),
                &le16(855),
                &le16(1710),
                &le16(3223),
                &[8],
                &le16(1000),
                &le24(40),
                &data,
            ]),
        )
        .expect("0x11"),
        z::Block::new(0x12, cat(&[&le16(2168), &le16(8063)])).expect("0x12"),
        z::Block::new(0x13, cat(&[&[3], &le16(667), &le16(735), &le16(855)])).expect("0x13"),
        z::Block::new(
            0x14,
            cat(&[&le16(855), &le16(1710), &[8], &le16(500), &le24(40), &data]),
        )
        .expect("0x14"),
        z::Block::new(0x15, cat(&[&le16(79), &le16(100), &[8], &le24(40), &data])).expect("0x15"),
        z::Block::new(0x18, cat(&[&(12u32 + 0).to_le_bytes(), &[0u8; 12]])).expect("0x18"),
        z::Block::new(0x20, le16(2000)).expect("0x20"),
        z::Block::new(0x21, cat(&[&[5], b"Group"])).expect("0x21"),
        z::Block::new(0x22, vec![]).expect("0x22"),
        z::Block::new(0x23, le16(2)).expect("0x23"),
        z::Block::new(0x24, le16(3)).expect("0x24"),
        z::Block::new(0x25, vec![]).expect("0x25"),
        z::Block::new(0x26, cat(&[&le16(2), &le16(1), &le16(2)])).expect("0x26"),
        z::Block::new(0x27, vec![]).expect("0x27"),
        z::Block::new(0x28, cat(&[&le16(9), &[1], &le16(1), &[5], b"hello"])).expect("0x28"),
        z::Block::new(0x2A, vec![0, 0, 0, 0]).expect("0x2A"),
        z::Block::new(0x2B, vec![1, 0, 0, 0, 1]).expect("0x2B"),
        z::Block::new(0x30, cat(&[&[4], b"Text"])).expect("0x30"),
        z::Block::new(0x31, cat(&[&[5, 7], b"Hello w"])).expect("0x31"),
        z::Block::new(0x32, cat(&[&le16(11), &[1, 0, 8], b"Seed tap"])).expect("0x32"),
        z::Block::new(0x33, cat(&[&[2], &[0, 1, 1], &[1, 2, 3]])).expect("0x33"),
        z::Block::new(
            0x35,
            cat(&[b"SEEDGEN CUSTOM  ", &4u32.to_le_bytes(), b"data"]),
        )
        .expect("0x35"),
        z::Block::new(0x5A, b"XTape!\x1a\x01\x14".to_vec()).expect("0x5A"),
        z::Block::new(0x77, cat(&[&3u32.to_le_bytes(), b"???"])).expect("unknown"),
    ];
    let all = z::encode(&z::Tzx::new(z::Version::new(1, 20), blocks.clone()));
    blocks.truncate(1);
    s.target(
        "tzx",
        |b| z::decode(b).is_ok(),
        vec![
            ("all-block-kinds", all),
            (
                "one-standard-block",
                z::encode(&z::Tzx::new(z::Version::new(1, 13), blocks)),
            ),
            (
                "empty-v1-10",
                z::encode(&z::Tzx::new(z::Version::new(1, 10), vec![])),
            ),
        ],
    );
}

fn pzx(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_pzx as p;
    let block = |tag: &[u8; 4], payload: &[u8]| {
        let mut v = tag.to_vec();
        v.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        v.extend_from_slice(payload);
        v
    };
    let le16 = |n: u16| n.to_le_bytes().to_vec();
    let header = block(
        b"PZXT",
        &[1, 0, b'T', b'i', b't', b'l', b'e', 0, 0, b'P', 0],
    );
    let puls = block(
        b"PULS",
        &[
            le16(0x8000 | 100),
            le16(2168),
            le16(667),
            le16(735),
            le16(0x8000 | 2),
            le16(0x8001),
            le16(0x0003),
            le16(0x8000 | 5),
            le16(855),
        ]
        .concat(),
    );
    let mut data_payload = (0x8000_0000u32 | 21).to_le_bytes().to_vec();
    data_payload.extend_from_slice(&le16(945));
    data_payload.extend_from_slice(&[2, 2]);
    data_payload.extend([le16(855), le16(855), le16(1710), le16(1710)].concat());
    data_payload.extend_from_slice(&[0xA5, 0x5A, 0xF0]);
    let data = block(b"DATA", &data_payload);
    let paus = block(b"PAUS", &(0x8000_0000u32 | 3_500_000).to_le_bytes());
    let paus_low = block(b"PAUS", &1000u32.to_le_bytes());
    let brws = block(b"BRWS", b"Browse text\0");
    let stop = block(b"STOP", &le16(1));
    let stop_any = block(b"STOP", &le16(0));
    let unknown = block(b"ZZZZ", &[1, 2, 3]);
    let all: Vec<u8> = [
        &header, &puls, &data, &paus, &brws, &stop, &unknown, &paus_low, &stop_any,
    ]
    .into_iter()
    .flatten()
    .copied()
    .collect();
    let min: Vec<u8> = header.clone();
    s.target(
        "sinclair-zx-spectrum-pzx",
        |b| p::decode(b).is_ok(),
        vec![("all-blocks", all), ("header-only", min)],
    );
}

fn snapshots(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_sna as sna;
    use format198x_sinclair_zx_spectrum_z80 as z80;
    let regs = sna::Registers {
        i: 0x3F,
        r: 0x55,
        im: 1,
        iff2: true,
        af: 0x1234,
        bc: 0x2345,
        de: 0x3456,
        hl: 0x4567,
        af_alt: 0x5678,
        bc_alt: 0x6789,
        de_alt: 0x789A,
        hl_alt: 0x89AB,
        ix: 0x9ABC,
        iy: 0x5C3A,
        sp: 0xFF00,
    };
    let bank = |seed: u64| runs(16384, seed);
    let s48 = sna::Sna::new_48k(regs, 0x8000, 2, [bank(1), bank(2), bank(3)].concat())
        .expect("sna48")
        .encode()
        .expect("sna48");
    let mk128 = |port: u8, trdos: u8| {
        let paged = port & 7;
        let ram = [
            bank(5),
            bank(2),
            if paged == 5 {
                bank(5)
            } else if paged == 2 {
                bank(2)
            } else {
                bank(10 + u64::from(paged))
            },
        ]
        .concat();
        let others: Vec<u8> = (0..8u8)
            .filter(|b| !(*b == 5 || *b == 2 || *b == paged))
            .collect();
        sna::Sna {
            registers: regs,
            border: 1,
            ram,
            extension: Some(sna::Extension128 {
                pc: 0xC000,
                port_7ffd: port,
                trdos,
                other_banks: others.iter().map(|&b| bank(20 + u64::from(b))).collect(),
            }),
        }
        .encode()
        .expect("sna128")
    };
    s.target(
        "sinclair-zx-spectrum-sna",
        |b| sna::Sna::parse(b).is_ok(),
        vec![
            ("48k", s48),
            ("128k-bank0", mk128(0, 0)),
            ("128k-bank7-trdos", mk128(7, 1)),
            ("128k-bank5-dup", mk128(5, 0)),
            ("128k-bank2-dup", mk128(2, 0)),
        ],
    );

    let zr = |pc: u16| z80::Registers {
        af: 0x1234,
        bc: 2,
        de: 3,
        hl: 4,
        af_alt: 5,
        bc_alt: 6,
        de_alt: 7,
        hl_alt: 8,
        ix: 9,
        iy: 10,
        sp: 0xFF00,
        pc,
        i: 0x3F,
        r: 0xD5,
        iff1: true,
        iff2: false,
        im: 1,
    };
    let page = |seed: u64| runs(16384, seed);
    let ext = |version: z80::Version, hw: u8, port: u8, flags: u8| {
        let mut e = vec![0u8; version.extension_len().expect("ext") - 2];
        e[0] = hw;
        e[1] = port;
        e[3] = flags;
        e
    };
    let snap = |version: z80::Version,
                regs: z80::Registers,
                ext: Vec<u8>,
                pages: Vec<(u8, Vec<u8>)>,
                slt: Option<Vec<z80::SltBlock>>| z80::Z80Snapshot {
        version,
        registers: regs,
        border: 3,
        samrom: false,
        emulator_flags: 0x40,
        extension: ext,
        pages,
        slt,
    };
    let p48: Vec<(u8, Vec<u8>)> = vec![(8, page(1)), (4, page(2)), (5, page(3))];
    let p128: Vec<(u8, Vec<u8>)> = (3..=10).map(|n| (n, page(u64::from(n)))).collect();
    let v1 = snap(z80::Version::V1, zr(0x8000), vec![], p48.clone(), None);
    use z80::Version::{V2, V3, V3Plus3};
    let mut items = vec![
        ("v1-raw", v1.encode(false).expect("z80")),
        ("v1-compressed", v1.encode(true).expect("z80")),
        (
            "v2-48k-compressed",
            snap(V2, zr(0x8000), ext(V2, 0, 0, 0), p48.clone(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v2-48k-raw",
            snap(V2, zr(0x8000), ext(V2, 0, 0, 0), p48.clone(), None)
                .encode(false)
                .expect("z80"),
        ),
        (
            "v2-128k",
            snap(V2, zr(0xC000), ext(V2, 3, 0x10, 0), p128.clone(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v3-48k",
            snap(V3, zr(0x8000), ext(V3, 0, 0, 0), p48.clone(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v3-16k-mod-hw",
            snap(V3, zr(0x8000), ext(V3, 0, 0, 0x80), p48[..1].to_vec(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v3-128k",
            snap(V3, zr(0xC000), ext(V3, 4, 0x17, 0), p128.clone(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v3-128k-if1",
            snap(V3, zr(0xC000), ext(V3, 5, 0, 0), p128.clone(), None)
                .encode(false)
                .expect("z80"),
        ),
        (
            "v3-pentagon",
            snap(V3, zr(0xC000), ext(V3, 9, 0, 0), p128.clone(), None)
                .encode(true)
                .expect("z80"),
        ),
        (
            "v3-plus3",
            snap(
                V3Plus3,
                zr(0xC000),
                {
                    let mut e = ext(V3Plus3, 7, 0x10, 0);
                    e[52 - 0] = 0x04;
                    e
                },
                p128.clone(),
                None,
            )
            .encode(true)
            .expect("z80"),
        ),
        (
            "v3-plus2a",
            snap(
                V3Plus3,
                zr(0xC000),
                ext(V3Plus3, 13, 0, 0),
                p128.clone(),
                None,
            )
            .encode(true)
            .expect("z80"),
        ),
    ];
    let slt = vec![
        z80::SltBlock {
            kind: 1,
            id: 0,
            data: noise(64, 1),
        },
        z80::SltBlock {
            kind: 2,
            id: 1,
            data: noise(10, 2),
        },
    ];
    items.push((
        "v3-slt",
        snap(V3, zr(0x8000), ext(V3, 0, 0, 0), p48.clone(), Some(slt))
            .encode(true)
            .expect("z80"),
    ));
    let mut ay = ext(V3, 0, 0, 0);
    ay[4] = 7;
    for (i, b) in ay[5..21].iter_mut().enumerate() {
        *b = i as u8 * 3;
    }
    items.push((
        "v3-ay-regs",
        snap(V3, zr(0x8000), ay, p48.clone(), None)
            .encode(true)
            .expect("z80"),
    ));
    s.target(
        "sinclair-zx-spectrum-z80",
        |b| z80::Z80Snapshot::parse(b).is_ok(),
        items,
    );
}

fn rzx_szx(s: &mut Seeds) {
    use format198x_deflate::Level;
    use format198x_sinclair_zx_spectrum_rzx as r;
    use format198x_sinclair_zx_spectrum_szx as z;
    let frames: Vec<r::Frame> = (0..60u16)
        .map(|i| r::Frame {
            fetch_count: 100 + i,
            inputs: if i % 5 == 0 {
                vec![0xBF, 0xFE]
            } else if i % 3 == 0 {
                vec![]
            } else {
                vec![0xFF]
            },
        })
        .collect();
    let creator = r::Block::Creator(r::Creator {
        name: *b"seedgen\0\0\0\0\0\0\0\0\0\0\0\0\0",
        version_major: 1,
        version_minor: 2,
        custom: vec![1, 2, 3],
    });
    let snap_raw =
        r::Block::Snapshot(r::SnapshotBlock::embedded(*b"z80\0", noise(300, 1)).expect("snap"));
    let snap_z = r::Block::Snapshot(
        r::SnapshotBlock::compressed(*b"sna\0", &runs(20000, 2), Level::DEFAULT).expect("snap"),
    );
    let input = r::Block::Input(r::InputBlock::from_frames(0, &frames).expect("input"));
    let input_z = r::Block::Input(
        r::InputBlock::from_frames_compressed(99, &frames, Level::BEST).expect("input"),
    );
    let rzx = |blocks: Vec<r::Block>| {
        r::Rzx {
            major: 0,
            minor: 13,
            flags: 0,
            blocks,
        }
        .encode()
        .expect("rzx")
    };
    let other = r::Block::Other {
        id: 0x70,
        payload: vec![9, 9, 9],
    };
    s.target(
        "sinclair-zx-spectrum-rzx",
        |b| r::Rzx::parse(b).is_ok(),
        vec![
            (
                "creator-snap-input",
                rzx(vec![creator.clone(), snap_raw.clone(), input.clone()]),
            ),
            (
                "compressed-all",
                rzx(vec![creator.clone(), snap_z, input_z]),
            ),
            ("unknown-block", rzx(vec![creator, snap_raw, other, input])),
            ("empty", rzx(vec![])),
        ],
    );

    let z80r = z::Z80Registers {
        af: 1,
        bc: 2,
        de: 3,
        hl: 4,
        af_alt: 5,
        bc_alt: 6,
        de_alt: 7,
        hl_alt: 8,
        ix: 9,
        iy: 10,
        sp: 0xFF00,
        pc: 0x8000,
        i: 0x3F,
        r: 0x55,
        iff1: true,
        iff2: true,
        im: 1,
        timing: z::Z80Timing {
            cycles_start: 1000,
            hold_int_req_cycles: 32,
            flags: 1,
            memptr: 0x1234,
        },
    };
    let spc = z::SpectrumRegisters {
        border: 2,
        port_7ffd: 0x10,
        port_1ffd_or_eff7: 0,
        port_fe: 0xFE,
    };
    let ay = z::AyBlock {
        flags: 0,
        current_register: 7,
        registers: core::array::from_fn(|i| i as u8),
    };
    let make = |machine: u8, pages: &[u8], compressed: bool| {
        let mut szx = z::Szx::new(1, 5, machine, 0);
        szx.chunks.push(z::Chunk::from_z80_registers(&z80r));
        szx.chunks.push(z::Chunk::from_spectrum_registers(&spc));
        szx.chunks.push(z::Chunk::from_ay(&ay));
        for &p in pages {
            let data = runs(16384, u64::from(p));
            szx.chunks.push(if compressed {
                z::Chunk::compressed_ram_page(p, &data, Level::DEFAULT).expect("ramp")
            } else {
                z::Chunk::uncompressed_ram_page(p, &data).expect("ramp")
            });
        }
        szx.chunks.push(z::Chunk {
            id: *b"KEYB",
            data: vec![0; 5],
        });
        szx.chunks.push(z::Chunk {
            id: *b"ZXXX",
            data: vec![1, 2],
        });
        szx.encode().expect("szx")
    };
    s.target(
        "sinclair-zx-spectrum-szx",
        |b| z::Szx::parse(b).is_ok(),
        vec![
            ("48k-raw", make(1, &[5, 2, 0], false)),
            ("48k-compressed", make(1, &[5, 2, 0], true)),
            ("128k-compressed", make(2, &[0, 1, 2, 3, 4, 5, 6, 7], true)),
            ("no-ram", make(0, &[], false)),
        ],
    );
}

fn zx80_zx81_scr(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_scr as scr;
    use format198x_sinclair_zx80_o as o;
    use format198x_sinclair_zx81_p as p;
    let zx80 = |len: usize| {
        let mut v = noise(len, len as u64);
        let end = 0x4000u16 + len as u16;
        v[0x0A..0x0C].copy_from_slice(&end.to_le_bytes());
        v
    };
    s.target(
        "sinclair-zx80-o",
        |b| o::Zx80Image::parse(b).is_ok(),
        vec![
            ("small", zx80(200)),
            ("min", zx80(12)),
            ("full-16k", zx80(16 * 1024)),
            ("1k", zx80(1024)),
        ],
    );
    let zx81 = |len: usize, slack: u16| {
        let mut v = noise(len, len as u64);
        let e = 0x4009u16 + len as u16 - slack;
        v[0x0B..0x0D].copy_from_slice(&e.to_le_bytes());
        v
    };
    s.target(
        "sinclair-zx81-p",
        |b| p::Zx81Image::parse(b).is_ok(),
        vec![
            ("small", zx81(300, 0)),
            ("min", zx81(13, 0)),
            ("with-slack", zx81(500, 50)),
            ("16k", zx81(16 * 1024 - 9, 0)),
            ("32k", zx81(0x8000 - 0x4009, 0)),
        ],
    );
    let mut s1 = scr::Screen::blank();
    s1.bitmap = noise(6144, 1);
    s1.attributes = noise(768, 2);
    s.target(
        "sinclair-zx-spectrum-scr",
        |b| scr::decode(b).is_ok(),
        vec![
            ("noise", scr::encode(&s1).expect("scr")),
            ("blank", scr::encode(&scr::Screen::blank()).expect("scr")),
            ("runs", {
                let mut r = scr::Screen::blank();
                r.bitmap = runs(6144, 3);
                r.attributes = runs(768, 4);
                scr::encode(&r).expect("scr")
            }),
        ],
    );
}

fn other_tapes(s: &mut Seeds) {
    use format198x_spectravideo_svi_cas as svi;
    use format198x_tangerine_oric_tap as oric;
    let block = |len: usize, seed: u64| -> Vec<u8> {
        noise(len, seed)
            .into_iter()
            .map(|b| if b == 0x55 || b == 0x7F { 0x11 } else { b })
            .collect()
    };
    let cas =
        |blocks: Vec<Vec<u8>>| svi::encode(&svi::CasImage::new(blocks).expect("cas")).expect("cas");
    s.target(
        "spectravideo-svi-cas",
        |b| svi::decode(b).is_ok(),
        vec![
            ("one-block", cas(vec![block(20, 1)])),
            (
                "three-blocks",
                cas(vec![block(10, 2), block(300, 3), block(5, 4)]),
            ),
        ],
    );
    let file = |kind: oric::FileKind, autorun: bool, start: u16, name: &str, len: usize| {
        oric::TapFile::new(kind, autorun, start, name, noise(len, u64::from(start))).expect("oric")
    };
    s.target(
        "tangerine-oric-tap",
        |b| oric::decode(b).is_ok(),
        vec![
            (
                "basic-autorun",
                oric::encode(&[file(oric::FileKind::Basic, true, 0x0501, "HELLO", 120)])
                    .expect("oric"),
            ),
            (
                "code-two-files",
                oric::encode(&[
                    file(oric::FileKind::MachineCode, false, 0x9800, "CODE", 2000),
                    file(oric::FileKind::Basic, false, 0x0501, "", 40),
                ])
                .expect("oric"),
            ),
            (
                "long-name",
                oric::encode(&[file(
                    oric::FileKind::MachineCode,
                    true,
                    0x1000,
                    "SEVENTEEN-CHARS-X",
                    10,
                )])
                .expect("oric"),
            ),
        ],
    );
}

fn csw(s: &mut Seeds) {
    use format198x_csw as c;
    use format198x_deflate::{Level, zlib};
    let pulses = |n: usize, seed: u64| -> Vec<u8> {
        noise(n, seed).into_iter().map(|b| b % 250 + 1).collect()
    };
    let v1 = |minor: u8, flags: u8, data: &[u8]| {
        let mut h = vec![0u8; 0x20];
        h[..23].copy_from_slice(c::SIGNATURE);
        h[0x17] = 1;
        h[0x18] = minor;
        h[0x19..0x1B].copy_from_slice(&44100u16.to_le_bytes());
        h[0x1B] = 1;
        h[0x1C] = flags;
        h.extend_from_slice(data);
        h
    };
    let mut long = pulses(50, 1);
    long.extend_from_slice(&[0, 0x00, 0x01, 0, 0]);
    long.extend_from_slice(&[0, 0xFF, 0xFF, 0xFF, 0xFF]);
    long.extend(pulses(5, 2));
    let v2 = |kind: u8, flags: u8, ext: &[u8], count: u32, data: &[u8]| {
        let mut h = vec![0u8; 0x34];
        h[..23].copy_from_slice(c::SIGNATURE);
        h[0x17] = 2;
        h[0x18] = 0;
        h[0x19..0x1D].copy_from_slice(&48000u32.to_le_bytes());
        h[0x1D..0x21].copy_from_slice(&count.to_le_bytes());
        h[0x21] = kind;
        h[0x22] = flags;
        h[0x23] = ext.len() as u8;
        h[0x24..0x2B].copy_from_slice(b"seedgen");
        h.extend_from_slice(ext);
        h.extend_from_slice(data);
        h
    };
    let p = pulses(500, 3);
    let mut p_long = p.clone();
    p_long.extend_from_slice(&[0, 0x10, 0x27, 0, 0]);
    s.target(
        "csw",
        |b| c::decode(b).is_ok(),
        vec![
            ("v1.00", v1(0, 0, &pulses(100, 4))),
            ("v1.01-high", v1(1, 1, &pulses(100, 5))),
            ("v1.01-long-pulses", v1(1, 0, &long)),
            ("v2-rle", v2(1, 0, &[], 500, &p)),
            ("v2-rle-ext-high", v2(1, 1, b"ext header", 501, &p_long)),
            (
                "v2-zrle",
                v2(2, 0, &[], 500, &zlib::encode(&p, Level::DEFAULT)),
            ),
            (
                "v2-zrle-stored",
                v2(2, 1, &[], 501, &zlib::encode(&p_long, Level::NONE)),
            ),
        ],
    );
}

fn deflate(s: &mut Seeds) {
    use format198x_deflate::{self as d, Level, gzip, zlib};
    let text: Vec<u8> = b"the quick brown fox jumps over the lazy dog. "
        .iter()
        .cycle()
        .take(3000)
        .copied()
        .collect();
    let mixed: Vec<u8> = [runs(1500, 1), noise(500, 2), vec![0u8; 800], text.clone()].concat();
    let inputs: Vec<(&str, Vec<u8>)> = vec![
        ("text", text),
        ("mixed", mixed),
        ("noise", noise(1200, 3)),
        ("zeros", vec![0; 5000]),
        ("tiny", b"a".to_vec()),
    ];
    let mut items: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, data) in &inputs {
        for level in [0u8, 1, 4, 6, 9] {
            items.push((
                format!("raw-{name}-l{level}"),
                d::deflate(data, Level::new(level)),
            ));
        }
        items.push((format!("zlib-{name}"), zlib::encode(data, Level::DEFAULT)));
        items.push((
            format!("gzip-{name}"),
            gzip::encode(&gzip::Header::default(), data, Level::DEFAULT).expect("gzip"),
        ));
    }
    let header = gzip::Header {
        text: true,
        mtime: 12345,
        extra_flags: 2,
        os: 3,
        extra: Some(vec![1, 2, 3, 4]),
        name: Some(b"file.txt".to_vec()),
        comment: Some(b"a comment".to_vec()),
        header_crc: true,
    };
    let all_fields = gzip::encode(&header, &inputs[0].1, Level::BEST).expect("gzip");
    items.push(("gzip-all-header-fields".to_owned(), all_fields.clone()));
    let multi = [
        all_fields.clone(),
        gzip::encode(&gzip::Header::default(), b"second member", Level::FASTEST).expect("gzip"),
    ]
    .concat();
    items.push(("gzip-two-members".to_owned(), multi));
    items.push(("zlib-empty".to_owned(), zlib::encode(&[], Level::DEFAULT)));
    items.push(("raw-empty".to_owned(), d::deflate(&[], Level::DEFAULT)));
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target(
        "deflate",
        |b| {
            d::inflate(b).is_ok()
                || zlib::decode(b).is_ok()
                || gzip::decode_members(b, &d::Options::DEFAULT).is_ok()
        },
        items,
    );
    s.target(
        "deflate-roundtrip",
        |_| true,
        vec![
            ("text", inputs[0].1.clone()),
            ("mixed", inputs[1].1.clone()),
            ("noise", inputs[2].1.clone()),
            ("zeros", vec![0; 4000]),
            ("ramp", (0..=255u8).cycle().take(2000).collect()),
            ("empty", vec![]),
            ("one-byte", vec![42]),
        ],
    );
}

fn snk(s: &mut Seeds) {
    use format198x_snk_neo_geo_romset as r;
    const NAMES: [&str; 12] = [
        "202-p1.p1",
        "202-s1.s1",
        "202-m1.m1",
        "202-v1.v1",
        "202-v2.v2",
        "202-c1.c1",
        "202-c2.c2",
        "202-p2.p2",
        "202-c3.c3",
        "202-c4.c4",
        "p1.bin",
        "readme.txt",
    ];
    // Mirrors the fuzz target: one seed byte, then the rest split into four
    // files whose names come from the seed byte and each file's first byte.
    let split = |data: &[u8]| -> Vec<(String, Vec<u8>)> {
        let Some((&seed, rest)) = data.split_first() else {
            return Vec::new();
        };
        let mut files = Vec::new();
        let mut rest = rest;
        for i in 0..4 {
            let cut = if i == 3 {
                rest.len()
            } else {
                rest.len() / (4 - i)
            };
            let (chunk, tail) = rest.split_at(cut);
            rest = tail;
            let name = NAMES[(usize::from(seed >> (i * 2))
                + usize::from(chunk.first().copied().unwrap_or(0)))
                % NAMES.len()];
            files.push((name.to_owned(), chunk.to_vec()));
        }
        files
    };
    let seed = |first: [u8; 4], len: usize| {
        let mut v = vec![0u8];
        for (i, f) in first.iter().enumerate() {
            let mut chunk = noise(len, i as u64 + 1);
            chunk[0] = *f;
            v.extend(chunk);
        }
        v
    };
    s.target(
        "snk-neo-geo-romset",
        |b| r::from_files(split(b)).is_ok(),
        vec![
            ("p-s-m-v", seed([0, 1, 2, 3], 64)),
            ("p-and-c-pair-v2", seed([0, 5, 6, 4], 64)),
            ("p-and-second-c-pair-m", seed([0, 8, 9, 2], 64)),
            ("p1-p2-c-pair", seed([0, 7, 5, 6], 64)),
            ("ignored-extra-file", seed([0, 1, 11, 3], 64)),
        ],
    );
}

fn next(s: &mut Seeds) {
    use format198x_specnext_zx_spectrum_next_nex::{
        BANK_LEN, COPPER_LEN, Checksum, Extended, LAYER2_LEN, LargeScreen, Nex, PALETTE_LEN,
        Screens, ULA_LEN, Version,
    };
    let encode = |nex: Nex| nex.encode().expect("nex");
    let mut banks = Nex {
        pc: 0x8000,
        sp: 0xFFFE,
        core: [2, 0, 28],
        trailing: vec![7; 5],
        ..Nex::default()
    };
    for bank in [0, 2, 5] {
        banks.banks.insert(bank, vec![bank; BANK_LEN]);
    }
    let layer2 = Nex {
        version: Version::V1_1,
        palette: Some(vec![1; PALETTE_LEN]),
        screens: Screens {
            layer2: Some(vec![2; LAYER2_LEN]),
            ..Screens::default()
        },
        ..Nex::default()
    };
    let ula = Nex {
        version: Version::V1_0,
        screens: Screens {
            ula: Some(vec![2; ULA_LEN]),
            ..Screens::default()
        },
        ..Nex::default()
    };
    let extended = Nex {
        version: Version::V1_3,
        no_palette: true,
        extended: Extended {
            checksum: Checksum::Correct,
            screen: Some(LargeScreen::Tilemap),
            copper: Some(vec![3; COPPER_LEN]),
            ..Extended::default()
        },
        ..Nex::default()
    };
    s.target(
        "specnext-zx-spectrum-next-nex",
        |b| Nex::parse(b).is_ok(),
        vec![
            ("v10-ula", encode(ula)),
            ("v11-layer2", encode(layer2)),
            ("v12-banks", encode(banks)),
            ("v13-tilemap-copper", encode(extended)),
        ],
    );
}
