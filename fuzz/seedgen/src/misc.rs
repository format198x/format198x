use crate::{Seeds, noise, runs};

pub fn all(s: &mut Seeds) {
    acorn_atari(s);
    amstrad(s);
    msx(s);
    commodore(s);
    amiga(s);
    dragon(s);
    jupiter_memotech(s);
    aquarius(s);
    nintendo(s);
    archives(s);
    atari_st_pictures(s);
    atari_st_music(s);
}

fn atari_st_music(s: &mut Seeds) {
    let tune = |name: &[u8; 4], attributes: u8, drums: &[&[u8]], stored: usize| {
        let mut file = [&name[..], b"LeOnArD!", &[0, 0, 0, 4, 0, 0, 0, attributes]].concat();
        file.extend([0, drums.len() as u8]);
        file.extend(2_000_000_u32.to_be_bytes());
        file.extend([0, 50, 0, 0, 0, 1, 0, 0]);
        for drum in drums {
            file.extend((drum.len() as u32).to_be_bytes());
            file.extend(*drum);
        }
        file.extend(b"Title\0Author\0Comment\0");
        // Interleaved, so four frames of each register. The codes
        // give every kind of YM6 effect.
        for register in 0..stored {
            file.extend(match register {
                1 => [0x10, 0x50, 0x90, 0xD0],
                3 => [0x20, 0x60, 0xA0, 0xE0],
                6 | 8 => [0x20, 0x40, 0x80, 0xE0],
                13 => [0xFF, 10, 0xFF, 14],
                14 | 15 => [1, 28, 77, 255],
                _ => [register as u8; 4],
            });
        }
        file
    };
    let dump = |name: &[u8; 4], end: &[u8]| [&name[..], &noise(56, 24), end].concat();
    let drums: [&[u8]; 2] = [&[0, 128, 255, 128], &[]];
    s.target(
        "atari-st-ym",
        |b| format198x_atari_st_ym::parse(b).is_ok(),
        vec![
            ("ym2", dump(b"YM2!", &[])),
            ("ym3", dump(b"YM3!", &[])),
            ("ym3b", dump(b"YM3b", &[1, 0, 0, 0])),
            ("ym5", tune(b"YM5!", 1, &drums, 16)),
            ("ym5-in-order", tune(b"YM5!", 0, &[], 16)),
            ("ym5-short", tune(b"YM5!", 1, &[], 14)),
            ("ym6-signed-drums", tune(b"YM6!", 3, &drums, 16)),
            ("ym6-level-drums", tune(b"YM6!", 5, &drums, 16)),
        ],
    );
}

fn atari_st_pictures(s: &mut Seeds) {
    let screen = noise(32_000, 21);
    let head = |mode: u16| [&mode.to_be_bytes()[..], &noise(32, 22)[..]].concat();
    let cycles: Vec<u8> = [1_u16, 0, 0, 0, 14, 1, 1, 1, 2, 1, 1, 0, 120, 0, 0, 98]
        .iter()
        .flat_map(|word| word.to_be_bytes())
        .collect();
    // Two bytes unpack to a 40-byte row, and four to an 80-byte one.
    let packed = |mode, row: &[u8], rows| [head(mode), row.repeat(rows), cycles.clone()].concat();
    s.target(
        "atari-st-degas",
        |b| format198x_atari_st_degas::decode(b).is_ok(),
        vec![
            ("low", [head(0), screen.clone()].concat()),
            (
                "medium-elite",
                [head(1), screen.clone(), cycles.clone()].concat(),
            ),
            ("high", [head(2), screen.clone()].concat()),
            ("packed-low", packed(0x8000, &[217, 0x5A], 800)),
            ("packed-medium", packed(0x8001, &[217, 0x5A, 217, 3], 400)),
            ("packed-high", packed(0x8002, &[217, 0x5A, 217, 3], 400)),
        ],
    );
    let neo = |mode: u8, cycle: [u8; 4]| {
        let mut file = vec![0; 128];
        file[3] = mode;
        file[4..36].copy_from_slice(&noise(32, 23));
        file[48..52].copy_from_slice(&cycle);
        [file, screen.clone()].concat()
    };
    s.target(
        "atari-st-neochrome",
        |b| format198x_atari_st_neochrome::decode(b).is_ok(),
        vec![
            ("low", neo(0, [0; 4])),
            ("low-cycle", neo(0, [0x80, 0x1E, 0x80, 0xFB])),
            ("medium", neo(1, [0; 4])),
            ("high", neo(2, [0; 4])),
        ],
    );
}

fn archives(s: &mut Seeds) {
    let text = runs(3000, 1);
    let one = |level, id| crate::lha::member(level, id, "folder/name", &text);
    let folder = crate::lha::member(1, "-lhd-", "folder/", b"");
    s.target(
        "lha",
        |b| {
            format198x_lha::Archive::parse(b)
                .is_ok_and(|a| a.members.iter().all(|m| m.unpack(1 << 20).is_ok()))
        },
        vec![
            ("level-0-lh0", one(0, "-lh0-")),
            ("level-0-lh1", one(0, "-lh1-")),
            ("level-1-lh4", one(1, "-lh4-")),
            ("level-1-lh5", one(1, "-lh5-")),
            ("level-2-lh6", one(2, "-lh6-")),
            ("level-2-lh7", one(2, "-lh7-")),
            ("folder-and-file", [folder, one(1, "-lh5-")].concat()),
        ],
    );
}

fn msx(s: &mut Seeds) {
    use format198x_microsoft_msx_cassette::{CassetteFile, Contents, read_cas, write_cas};
    let program = b"\x0f\x80\x0a\0\x91 \"HELLO\"\0\x19\x80\x14\0\x89 \x0e\x0a\0\0\0\0";
    let image = |contents| {
        let file = CassetteFile {
            name: b"SEED".to_vec(),
            contents,
        };
        write_cas(&file.to_records().expect("cassette")).expect("image")
    };
    let binary = Contents::Binary {
        load_address: 0x9000,
        entry_address: 0x9000,
        data: noise(300, 6),
    };
    s.target(
        "microsoft-msx-cassette",
        |b| read_cas(b).is_ok(),
        vec![
            ("program", image(Contents::Program(program.to_vec()))),
            ("text", image(Contents::Text(vec![b'x'; 300]))),
            ("binary", image(binary)),
        ],
    );
    s.target(
        "microsoft-msx-bas",
        |b| format198x_microsoft_msx_bas::list(b).is_ok(),
        vec![
            ("program", program.to_vec()),
            (
                "numbers",
                format198x_microsoft_msx_bas::tokenise(
                    "10 A=1.5:B#=1D-5:C=&HFF:D=&O17:E=300:F=5\n\
                     20 IF A THEN 10 ELSE GOTO 20'end\n30 DATA a:REM £\n",
                )
                .expect("tokenises")
                .bytes,
            ),
        ],
    );
}

fn amstrad(s: &mut Seeds) {
    use format198x_amstrad_cpc_cassette::{CassetteFile, FileType, Record};
    let file = CassetteFile {
        name: b"SEED".to_vec(),
        file_type: FileType::BINARY,
        load_address: 0x4000,
        entry_address: 0x4000,
        data: noise(2300, 6),
    };
    let records = file.to_records().expect("cassette");
    let seeds = ["header", "full-data", "last-header", "short-data"];
    s.target(
        "amstrad-cpc-cassette",
        |b| Record::decode(b).is_ok(),
        seeds
            .into_iter()
            .zip(records.iter().map(Record::encode))
            .collect(),
    );

    use format198x_amstrad_cpc_sna::{BANK_LEN, Snapshot, Version};
    let snapshot = |version, banks: usize| {
        let snapshot = Snapshot {
            version,
            ..Snapshot::new(vec![0; banks * BANK_LEN])
        };
        snapshot.encode().expect("snapshot")
    };
    s.target(
        "amstrad-cpc-sna",
        |b| Snapshot::parse(b).is_ok(),
        vec![
            ("v1-64k", snapshot(Version::V1, 1)),
            ("v2-64k", snapshot(Version::V2, 1)),
            ("v2-128k", snapshot(Version::V2, 2)),
        ],
    );
}

fn commodore(s: &mut Seeds) {
    use format198x_commodore_cassette::{Program, ProgramKind, Timing};
    let tape = |kind, name: &[u8], length| {
        let program = Program {
            kind,
            name: name.to_vec(),
            load_address: 0x0801,
            data: noise(length, 6),
        };
        let pulses = program.to_pulses(&Timing::C64_PAL).expect("cassette");
        // The target reads a zero as a leader, so the long ones need only one.
        let mut bytes = Vec::new();
        for run in pulses.chunk_by(|a, b| a == b) {
            let byte = u8::try_from(run[0] / 8).unwrap_or(255);
            if run.len() > 40 {
                bytes.push(0);
            } else {
                bytes.extend(core::iter::repeat_n(byte, run.len()));
            }
        }
        bytes
    };
    s.target(
        "commodore-cassette",
        |b| b.contains(&0),
        vec![
            ("relocatable", tape(ProgramKind::Relocatable, b"SEED", 30)),
            ("fixed", tape(ProgramKind::Fixed, b"", 1)),
        ],
    );
}

fn acorn_atari(s: &mut Seeds) {
    use format198x_acorn_atom_atm as atm;
    use format198x_acorn_uef as uef;
    use format198x_atari_8bit_xex as xex;
    let img = |name: &str, len: usize| atm::AtmImage {
        filename: name.to_owned(),
        load_address: 0x2900,
        exec_address: 0x2900,
        payload: noise(len, 4),
    };
    s.target(
        "acorn-atom-atm",
        |b| atm::parse(b).is_ok(),
        vec![
            ("small", atm::encode(&img("HELLO", 100)).expect("atm")),
            ("empty-body", atm::encode(&img("", 0)).expect("atm")),
            (
                "long-name",
                atm::encode(&img("SIXTEENCHARSNAME", 3000)).expect("atm"),
            ),
        ],
    );

    let mut tape = uef::Uef::new(10, 0);
    tape.chunks.push(uef::Chunk::carrier(1000));
    tape.chunks
        .push(uef::Chunk::implicit_data(b"\x2a$.HELLO\0\x00\x19\x00\x00"));
    tape.chunks.push(uef::Chunk::carrier_with_dummy(100, 200));
    tape.chunks
        .push(uef::Chunk::defined_format(7, b'E', 2, b"seven bit data"));
    tape.chunks
        .push(uef::Chunk::defined_format(8, b'O', -1, b"odd"));
    tape.chunks
        .push(uef::Chunk::defined_format(8, b'N', 1, b"none"));
    tape.chunks.push(uef::Chunk::integer_gap(1200));
    tape.chunks.push(uef::Chunk::base_frequency(1_200.0));
    tape.chunks.push(uef::Chunk::float_gap(0.5));
    tape.chunks.push(uef::Chunk::baud_rate(300));
    tape.chunks
        .push(uef::Chunk::new(0x0000, b"origin: seedgen".to_vec()));
    tape.chunks.push(uef::Chunk::new(0x0120, b"Title".to_vec()));
    tape.chunks.push(uef::Chunk::new(0x7777, vec![1, 2, 3]));
    tape.trailing = vec![0xAA, 0xBB];
    let mut plain = uef::Uef::new(10, 0);
    plain.chunks.push(uef::Chunk::implicit_data(&noise(500, 2)));
    let mut big = uef::Uef::new(10, 0);
    for i in 0..20 {
        big.chunks.push(uef::Chunk::carrier(400));
        big.chunks.push(uef::Chunk::implicit_data(&runs(300, i)));
    }
    s.target(
        "acorn-uef",
        |b| uef::Uef::parse(b).is_ok(),
        vec![
            ("all-chunks", tape.encode().expect("uef")),
            (
                "all-chunks-gz",
                tape.encode_gzipped(uef::deflate::Level::DEFAULT)
                    .expect("uef"),
            ),
            ("plain", plain.encode().expect("uef")),
            ("bbc-file", {
                let file = uef::cassette::CassetteFile {
                    name: "SEED".to_owned(),
                    load_address: 0xFFFF_0E00,
                    execution_address: 0xFFFF_8023,
                    locked: false,
                    data: noise(600, 3),
                };
                let mut tape = uef::Uef::new(10, 0);
                tape.chunks = file.to_chunks().expect("cassette file");
                tape.encode().expect("uef")
            }),
            (
                "big-gz-level9",
                big.encode_gzipped(uef::deflate::Level::BEST).expect("uef"),
            ),
            (
                "big-gz-stored",
                big.encode_gzipped(uef::deflate::Level::NONE).expect("uef"),
            ),
        ],
    );

    let program = |text: &str| {
        format198x_acorn_bbc_micro_bas::tokenise(text)
            .expect("tokenise")
            .bytes
    };
    s.target(
        "acorn-bbc-micro-bas",
        |b| format198x_acorn_bbc_micro_bas::list(b).is_ok(),
        vec![
            (
                "program.bbc",
                program(
                    "10 MODE 1:*FX 19\n20 PROCshot(45)\n30 IF A%>5 THEN 10 ELSE GOTO 20\n\
                     40 DEF PROCshot(a)\n50 TIME=0:REPEAT UNTIL TIME>&FF\n60 ENDPROC\n",
                ),
            ),
            ("tiny.bbc", program("10 END\n")),
        ],
    );

    let program = |text: &str| {
        format198x_amstrad_cpc_bas::tokenise(format198x_amstrad_cpc_bas::Basic::V1_1, text)
            .expect("tokenise")
            .bytes
    };
    s.target(
        "amstrad-cpc-bas",
        |b| format198x_amstrad_cpc_bas::list(format198x_amstrad_cpc_bas::Basic::V1_1, b).is_ok(),
        vec![
            (
                "program",
                program(
                    "10 MODE 1:INK 1,&1A:|DIR\n20 IF a%>5 THEN 10 ELSE GOTO 20\n\
                     30 x=1.5E-3:PRINT x,\"hi\":DATA 1,2:REM end\n40 FRAME:b$=CHR$(65)\n",
                ),
            ),
            ("tiny", program("10 END\n")),
        ],
    );

    let d1 = noise(0x100, 1);
    let d2 = noise(10, 2);
    let d3 = noise(1, 3);
    let seg = |start: u16, d: &'static [u8]| (start, d);
    let _ = seg;
    s.target(
        "atari-8bit-xex",
        |b| xex::parse(b).is_ok(),
        vec![
            (
                "one",
                xex::encode(&[xex::Segment {
                    start: 0x2000,
                    end: 0x20FF,
                    data: &d1,
                }])
                .expect("xex"),
            ),
            (
                "run-and-init",
                xex::encode(&[
                    xex::Segment {
                        start: 0x2000,
                        end: 0x20FF,
                        data: &d1,
                    },
                    xex::Segment {
                        start: 0x02E0,
                        end: 0x02E1,
                        data: &[0x00, 0x20],
                    },
                    xex::Segment {
                        start: 0x3000,
                        end: 0x3009,
                        data: &d2,
                    },
                    xex::Segment {
                        start: 0x02E2,
                        end: 0x02E3,
                        data: &[0x00, 0x30],
                    },
                    xex::Segment {
                        start: 0xBFFF,
                        end: 0xBFFF,
                        data: &d3,
                    },
                ])
                .expect("xex"),
            ),
        ],
    );
}

fn w(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_be_bytes());
}

fn hunk_file(
    parts: &[(&str, u32, Vec<u32>, Vec<(u32, Vec<u32>)>, Vec<(&str, u32)>)],
    resident: &[&str],
    sizes_flags: &[u32],
) -> Vec<u8> {
    // Each part is (kind, size in words, content words, relocation groups, symbols).
    let mut v = Vec::new();
    w(&mut v, 1011);
    for name in resident {
        let words = name.len().div_ceil(4) as u32;
        w(&mut v, words);
        let mut b = name.as_bytes().to_vec();
        b.resize(words as usize * 4, 0);
        v.extend(b);
    }
    w(&mut v, 0);
    w(&mut v, parts.len() as u32);
    w(&mut v, 0);
    w(&mut v, parts.len() as u32 - 1);
    for (i, (_, size, ..)) in parts.iter().enumerate() {
        let flag = sizes_flags[i];
        w(&mut v, size | (flag << 30));
        if flag == 3 {
            w(&mut v, 0x4000_0000);
        }
    }
    for (kind, size, content, relocs, syms) in parts {
        let tag = match *kind {
            "code" => 1001,
            "data" => 1002,
            _ => 1003,
        };
        w(&mut v, tag);
        w(
            &mut v,
            if *kind == "bss" {
                *size
            } else {
                content.len() as u32
            },
        );
        for c in content {
            w(&mut v, *c);
        }
        if !relocs.is_empty() {
            w(&mut v, 1004);
            for (target, offsets) in relocs {
                w(&mut v, offsets.len() as u32);
                w(&mut v, *target);
                for o in offsets {
                    w(&mut v, *o);
                }
            }
            w(&mut v, 0);
        }
        if !syms.is_empty() {
            w(&mut v, 1008);
            for (name, value) in syms {
                let words = name.len().div_ceil(4) as u32;
                w(&mut v, words);
                let mut b = name.as_bytes().to_vec();
                b.resize(words as usize * 4, 0);
                v.extend(b);
                w(&mut v, *value);
            }
            w(&mut v, 0);
        }
        w(&mut v, 1010);
    }
    v
}

fn amiga(s: &mut Seeds) {
    use format198x_commodore_amiga_hunk as h;
    use format198x_commodore_amiga_ilbm as il;
    use format198x_commodore_amiga_mod as m;

    let amos = |header: &[u8; 16], body: &[u8], banks: &[u8]| {
        let length = u32::try_from(body.len()).expect("AMOS body");
        [&header[..], &length.to_be_bytes(), body, banks].concat()
    };
    s.target(
        "commodore-amiga-amos",
        |b| format198x_commodore_amiga_amos::AmosFile::parse(b).is_ok(),
        vec![
            (
                "basic",
                amos(b"AMOS Basic V1.3 ", &[1, 1, 1, 1], b"AmBs\0\0"),
            ),
            ("pro", amos(b"AMOS Pro101V\0\0\0\0", &noise(300, 9), b"")),
            ("empty", amos(b"AMOS Basic v134 ", b"", b"AmBs\0\0")),
            // `Procedure A`, four bytes of machine code, `End Proc`, a line of
            // each kind of data, then padding.
            (
                "lines",
                amos(
                    b"AMOS Pro101V\0\0\0\0",
                    b"\x0B\x01\x03\x76\0\0\0\x12\0\0\xD0\0\0\x06\0\0\x02\x80a\0\0\0\
                      \x4E\x75\0\0\x03\x01\x03\x90\0\0\
                      \x0C\x01\x04\x76\0\x26\0\x01h\0\0\x3E\0\0\0\x01\0\x4E\x01\0\0\x06\0\0\
                      \x06\x01\x06\x4A\0\x04 rem\0\0\0\0\0\0",
                    b"AmBs\0\0",
                ),
            ),
        ],
    );
    s.target(
        "commodore-amiga-blitz",
        |b| {
            use format198x_commodore_amiga_blitz::{Program, Version};
            let mut lines = Program::new(b).lines();
            lines.all(|line| line.list(Version::BlitzBasic2_10).is_complete())
        },
        vec![
            // `For i=1 To 10`, `NPrint "i"` and `Next`.
            (
                "saved",
                b"\x80\x16 i=1 \x80\x18 10\0  \xDD\x82 \"i\"\0\x80\x17\0".to_vec(),
            ),
            // `MouseWait`, whose second byte is also a newline.
            ("newline", b"\x80\x0A\0; done\0".to_vec()),
            ("text", b"NPrint 1\nEnd\n".to_vec()),
        ],
    );
    let code = vec![0x70004E75, 0x4EB90000, 0x00000000, 0x4E75_4E75];
    let one = hunk_file(&[("code", 4, code.clone(), vec![], vec![])], &[], &[0]);
    let three = hunk_file(
        &[
            (
                "code",
                8,
                code.clone(),
                vec![(1, vec![6, 10]), (0, vec![0])],
                vec![("start", 0), ("loop", 8)],
            ),
            ("data", 6, vec![1, 2, 3], vec![(0, vec![0, 4])], vec![]),
            ("bss", 100, vec![], vec![], vec![("buffer", 0)]),
        ],
        &["resident"],
        &[1, 2, 3],
    );
    s.target(
        "commodore-amiga-hunk",
        |b| h::Executable::parse(b).is_ok(),
        vec![
            ("one-code", one),
            ("code-data-bss", three),
            (
                "any-memory",
                hunk_file(
                    &[
                        ("code", 4, code.clone(), vec![], vec![]),
                        ("data", 2, vec![9], vec![], vec![]),
                    ],
                    &[],
                    &[0, 0],
                ),
            ),
        ],
    );

    let ilbm = |w: u16, h: u16, planes: u8, camg: u32, seed: u64| {
        let n = 1usize << planes;
        il::Ilbm {
            width: w,
            height: h,
            n_planes: planes,
            palette: (0..n)
                .map(|i| {
                    [
                        (i as u8).wrapping_mul(16),
                        255u8.wrapping_sub((i as u8).wrapping_mul(16)),
                        (i as u8).wrapping_mul(7),
                    ]
                })
                .collect(),
            pixels: noise(usize::from(w) * usize::from(h), seed)
                .iter()
                .map(|b| (usize::from(*b) % n) as u8)
                .collect(),
            camg,
            x_aspect: 10,
            y_aspect: 11,
        }
    };
    let flat = |w: u16, h: u16, planes: u8| il::Ilbm {
        pixels: (0..usize::from(w) * usize::from(h))
            .map(|i| ((i / 13) % (1 << planes)) as u8)
            .collect(),
        ..ilbm(w, h, planes, 0, 1)
    };
    s.target(
        "commodore-amiga-ilbm",
        |b| il::decode(b).is_ok() && il::decode_planar(b).is_ok(),
        vec![
            (
                "32x32x5-raw",
                il::encode(&ilbm(32, 32, 5, 0, 1), il::Compression::None).expect("ilbm"),
            ),
            (
                "32x32x5-rle",
                il::encode(&ilbm(32, 32, 5, 0, 2), il::Compression::ByteRun1).expect("ilbm"),
            ),
            (
                "320x200x4-flat-rle",
                il::encode(&flat(320, 200, 4), il::Compression::ByteRun1).expect("ilbm"),
            ),
            (
                "17x3x1",
                il::encode(&ilbm(17, 3, 1, 0, 3), il::Compression::None).expect("ilbm"),
            ),
            (
                "64x40x8-hires-lace",
                il::encode(
                    &ilbm(64, 40, 8, il::CAMG_HIRES | il::CAMG_LACE, 4),
                    il::Compression::ByteRun1,
                )
                .expect("ilbm"),
            ),
            (
                "40x20x6",
                il::encode(&ilbm(40, 20, 6, 0x800, 5), il::Compression::None).expect("ilbm"),
            ),
        ],
    );

    let note = |sample: u8, period: u16, effect: u8, param: u8| m::Note {
        sample,
        period,
        effect,
        param,
    };
    let make = |magic: &[u8; 4], patterns: usize, seed: u64| {
        let samples: [m::Sample; m::NUM_SAMPLES] = core::array::from_fn(|i| {
            let len = if i < 6 { (i + 1) * 100 } else { 0 };
            m::Sample {
                name_bytes: *b"sample                ",
                data: noise(len, seed + i as u64),
                volume: 64,
                finetune_byte: (i % 16) as u8,
                repeat_start_words: 0,
                repeat_length_words: if i == 2 { (len / 2) as u16 } else { 1 },
            }
        });
        let mut order = [0u8; m::ORDER_TABLE_LEN];
        for (i, o) in order.iter_mut().enumerate().take(patterns * 2) {
            *o = (i % patterns) as u8;
        }
        m::Module {
            title_bytes: *b"seed module         ",
            samples,
            song_length: (patterns * 2) as u8,
            order_table: order,
            restart: 127,
            magic: *magic,
            patterns: (0..patterns)
                .map(|p| {
                    core::array::from_fn(|r| {
                        core::array::from_fn(|c| {
                            if r % 4 == 0 {
                                note(
                                    (c + 1) as u8,
                                    200 + (p * 20 + r + c) as u16,
                                    [0, 0xC, 0xF, 0xA][(r / 4) % 4],
                                    0x10,
                                )
                            } else {
                                note(0, 0, 0, 0)
                            }
                        })
                    })
                })
                .collect(),
            trailing: Vec::new(),
        }
    };
    let mk = |magic: &[u8; 4], patterns: usize, seed: u64| {
        m::encode(&make(magic, patterns, seed)).expect("mod")
    };
    let mkk = mk(b"M.K.", 2, 1);
    let mut cut = mkk.clone();
    cut.truncate(cut.len() - 150);
    let mut with_trailing = make(b"M.K.", 1, 5);
    with_trailing.trailing = b"TRAILING JUNK / NOT PATTERNS. "
        .iter()
        .cycle()
        .take(1024)
        .copied()
        .collect();
    s.target(
        "commodore-amiga-mod",
        |b| m::decode(b).is_ok() || m::decode_truncated(b).is_ok(),
        vec![
            ("mk-2-patterns", mkk),
            ("mk-1-pattern", mk(b"M.K.", 1, 2)),
            ("mk-bang", mk(b"M!K!", 3, 3)),
            ("flt4", mk(b"FLT4", 1, 4)),
            ("4chn", mk(b"4CHN", 2, 5)),
            ("trailing-bytes", m::encode(&with_trailing).expect("mod")),
            ("truncated-sample", cut),
        ],
    );

    // Disk Masher made these from a disk of our own.
    let dms = [
        "no-compression",
        "simple",
        "quick",
        "medium",
        "deep",
        "heavy-1",
        "heavy-2",
        "banner",
        "added",
        "encrypted",
    ]
    .map(|name| {
        let folder = "../../crates/format198x-commodore-amiga-dms/tests/fixtures";
        let path = format!("{}/{folder}/{name}.dms", env!("CARGO_MANIFEST_DIR"));
        (name, std::fs::read(path).expect("a DMS fixture"))
    });
    s.target(
        "commodore-amiga-dms",
        |b| format198x_commodore_amiga_dms::Archive::read_with_password(b, b"Amiga500").is_ok(),
        dms.to_vec(),
    );

    s.target(
        "commodore-amiga-powerpacker",
        |b| format198x_commodore_amiga_powerpacker::decrunch(b).is_ok(),
        vec![
            ("mixed", pp20(&[0, 5, 0, 0, 0], [3, 5, 7, 9], 0, 1)),
            ("skip-bits", pp20(&[0], [4, 6, 8, 10], 5, 2)),
            ("literals-only", pp20(&[1], [3, 5, 7, 9], 0, 3)),
            ("long-matches", pp20(&[2], [2, 4, 6, 12], 3, 4)),
        ],
    );
}

/// A tiny PowerPacker 2.0 encoder: enough to build valid streams that use
/// every code path of the decoder (literal runs, all four match selectors,
/// continuation chunks). The stream is built from an explicit token plan.
fn pp20(plan: &[u8], lens: [u8; 4], skip: u8, seed: u64) -> Vec<u8> {
    enum T {
        Lit(usize),
        Match { off: usize, len: usize, bare: bool },
    }
    let tokens: Vec<T> = match plan[0] {
        0 => vec![
            T::Lit(10),
            T::Match {
                off: 0,
                len: 2,
                bare: false,
            },
            T::Lit(4),
            T::Match {
                off: 3,
                len: 3,
                bare: false,
            },
            T::Match {
                off: 5,
                len: 4,
                bare: true,
            },
            T::Lit(200),
            T::Match {
                off: 100,
                len: 9,
                bare: false,
            },
            T::Match {
                off: 150,
                len: 40,
                bare: true,
            },
            T::Lit(1),
        ],
        1 => vec![T::Lit(1)],
        _ => vec![
            T::Lit(30),
            T::Match {
                off: 20,
                len: 300,
                bare: false,
            },
            T::Match {
                off: 0,
                len: 5,
                bare: true,
            },
            T::Lit(2),
        ],
    };
    let mut bits: Vec<bool> = vec![false; usize::from(skip)];
    let mut put = |value: u32, n: u32, bits: &mut Vec<bool>| {
        for i in (0..n).rev() {
            bits.push((value >> i) & 1 == 1);
        }
    };
    let mut emitted: Vec<u8> = Vec::new();
    let lit_bytes = noise(4000, seed);
    let mut lit_at = 0;
    let mut i = 0;
    while i < tokens.len() {
        // A literal run may precede a match; a bare match sets the flag bit.
        let mut had_lit = false;
        if let T::Lit(n) = tokens[i] {
            put(0, 1, &mut bits);
            let mut rem = n - 1;
            while rem >= 3 {
                put(3, 2, &mut bits);
                rem -= 3;
            }
            put(rem as u32, 2, &mut bits);
            for _ in 0..n {
                let b = lit_bytes[lit_at];
                lit_at += 1;
                put(u32::from(b), 8, &mut bits);
                emitted.push(b);
            }
            had_lit = true;
            i += 1;
        }
        if i < tokens.len() {
            if let T::Match { off, len, bare } = tokens[i] {
                if !had_lit {
                    assert!(bare, "plan needs a bare flag here");
                    put(1, 1, &mut bits);
                }
                let sel = if len <= 4 { len - 2 } else { 3 };
                put(sel as u32, 2, &mut bits);
                let mut width = u32::from(lens[sel]);
                if sel == 3 {
                    if off < 128 {
                        put(0, 1, &mut bits);
                        width = 7;
                    } else {
                        put(1, 1, &mut bits);
                    }
                }
                assert!(
                    off < (1usize << width),
                    "offset {off} does not fit {width} bits"
                );
                assert!(off < emitted.len(), "offset reaches before the start");
                put(off as u32, width, &mut bits);
                if sel == 3 {
                    let mut extra = len - 5;
                    while extra >= 7 {
                        put(7, 3, &mut bits);
                        extra -= 7;
                    }
                    put(extra as u32, 3, &mut bits);
                }
                for _ in 0..len {
                    let b = emitted[emitted.len() - 1 - off];
                    emitted.push(b);
                }
                i += 1;
            }
        }
    }
    // Pack: first-read bit is the least significant bit of the last body byte.
    let mut body: Vec<u8> = bits
        .chunks(8)
        .map(|c| {
            c.iter()
                .enumerate()
                .fold(0u8, |a, (k, &b)| a | (u8::from(b) << k))
        })
        .collect();
    body.reverse();
    let mut out = b"PP20".to_vec();
    out.extend_from_slice(&lens);
    out.extend(body);
    let n = emitted.len();
    out.extend_from_slice(&[(n >> 16) as u8, (n >> 8) as u8, n as u8, skip]);
    out
}

fn dragon(s: &mut Seeds) {
    use format198x_dragon_data_dragon_bin as b;
    use format198x_dragon_data_dragon_cas as c;
    use format198x_dragon_data_dragon_pak as p;
    let bin = |payload: Vec<u8>, load: u16, exec: u16| {
        b::encode_dragon_bin(&b::DragonBinImage {
            file_type: 2,
            load_address: load,
            exec_address: exec,
            payload,
        })
        .expect("bin")
    };
    s.target(
        "dragon-data-dragon-bin",
        |x| b::parse_dragon_bin(x).is_ok(),
        vec![
            ("code", bin(noise(500, 1), 0x4000, 0x4000)),
            ("empty", bin(vec![], 0x3000, 0x3000)),
            ("page", bin(noise(256, 2), 0x0600, 0x0612)),
        ],
    );

    let header = |name: &[u8; 8], ty: u8, a: u16, e: u16| {
        let mut d = name.to_vec();
        d.extend_from_slice(&[ty, 0, 0]);
        d.extend_from_slice(&a.to_be_bytes());
        d.extend_from_slice(&e.to_be_bytes());
        d
    };
    let cas = |blocks: Vec<c::CasBlock>| c::encode_cas(&blocks).expect("cas");
    let basic = cas(vec![
        c::CasBlock::new(0x00, header(b"PROGRAM ", 0, 0, 0), 128),
        c::CasBlock::new(0x01, noise(255, 1), 0),
        c::CasBlock::new(0x01, noise(100, 2), 0),
        c::CasBlock::new(0xFF, vec![], 0),
    ]);
    let code = cas(vec![
        c::CasBlock::new(0x00, header(b"MACHINE ", 2, 0x4000, 0x4000), 256),
        c::CasBlock::new(0x01, noise(64, 3), 10),
        c::CasBlock::new(0xFF, vec![], 5),
    ]);
    let mut junk = basic.clone();
    let mut with_gap = vec![0x55; 40];
    with_gap.extend_from_slice(&junk);
    with_gap.extend_from_slice(&[0, 0, 0, 0]);
    junk.truncate(junk.len());
    let unknown = cas(vec![
        c::CasBlock::new(0x00, header(b"DATA    ", 1, 0, 0), 20),
        c::CasBlock::new(0x07, noise(20, 4), 20),
        c::CasBlock::new(0xFF, vec![], 0),
    ]);
    s.target(
        "dragon-data-dragon-cas",
        |x| c::parse_cas(x).is_ok() || c::parse_cas_tolerant(x).is_ok(),
        vec![
            ("basic", basic),
            ("code", code),
            ("unknown-block", unknown),
            ("tolerant-gaps", with_gap),
        ],
    );

    let rom = |len: usize| {
        p::encode_dragon_pak(&p::DragonPakImage {
            kind: p::DragonCartridgeKind::Rom,
            header_offset: 0,
            rom: noise(len, 9).into(),
        })
        .expect("pak")
    };
    let mut with_header = vec![0xAB; 5];
    with_header.extend(noise(0x2000, 10));
    s.target(
        "dragon-data-dragon-pak",
        |x| p::parse_dragon_pak(x).is_ok(),
        vec![
            ("rom-8k", rom(0x2000)),
            ("rom-16k", rom(0x4000)),
            ("gamesmaster-32k", rom(0x8000)),
            ("xroar-header", with_header),
            ("tiny", rom(100)),
        ],
    );
    let regs = p::PcDragonRegisters {
        pc: 0x8000,
        x: 1,
        y: 2,
        u: 3,
        s: 0x7F00,
        dp: 0,
        b: 5,
        a: 6,
        cc: 0x50,
    };
    let snap = |ram: usize, periph: bool, disp: Option<u16>| {
        p::encode_pcdragon_snapshot(&p::PcDragonSnapshot {
            ram: noise(ram, 3).into(),
            load_address: 0,
            registers: regs,
            peripherals: periph.then_some(p::PcDragonPeripherals {
                ff02: 1,
                ff03: 2,
                ff22: 3,
            }),
            display_base: disp,
        })
        .expect("snapshot")
    };
    // The same snapshot in the crate's compressed form (zero/FF/other run codes).
    let compressed = {
        let plain = snap(200, true, Some(0x0400));
        let info = plain[4 + 200..].to_vec();
        let mut v = Vec::new();
        v.extend_from_slice(&200u16.to_le_bytes());
        v.extend_from_slice(&0xFFF5u16.to_le_bytes());
        v.extend_from_slice(&0x1000u16.to_le_bytes());
        v.extend_from_slice(&[0, 0, 0xF0, 0xF1, 0xF2]);
        v.extend_from_slice(&[0xF0, 99, 0xF1, 49, 0xF2, 9, 0x41]);
        v.extend((0..40).map(|i| i as u8));
        v.extend(info);
        v
    };
    s.target(
        "dragon-data-dragon-pak",
        |x| p::parse_pcdragon_snapshot(x).is_ok(),
        vec![
            ("plain", snap(300, true, Some(0x0400))),
            ("no-peripherals", snap(100, false, None)),
            ("full-64k", snap(0x10000, true, Some(0x0600))),
            ("compressed", compressed),
        ],
    );
}

fn aquarius(s: &mut Seeds) {
    use format198x_mattel_aquarius_caq::{Recording, read_caq, write_caq};
    let program = |name: &[u8]| Recording::Program {
        name: name.to_vec(),
        data: b"\x07\x39\x0a\0\x8c\0\0\0".to_vec(),
    };
    let tape = |recordings: &[Recording]| write_caq(recordings).expect("aquarius tape");
    s.target(
        "mattel-aquarius-caq",
        |b| read_caq(b).is_ok(),
        vec![
            ("program", tape(&[program(b"HELLO")])),
            ("array", tape(&[Recording::Array(noise(400, 1))])),
            (
                "both",
                tape(&[program(b"LOADR"), Recording::Array(noise(4000, 2))]),
            ),
        ],
    );
}

fn jupiter_memotech(s: &mut Seeds) {
    use format198x_jupiter_ace_ace as ace;
    use format198x_jupiter_ace_tap as ace_tap;
    use format198x_memotech_mtx_mtx as mtx;
    let regs = ace::Registers {
        af: 1,
        bc: 2,
        de: 3,
        hl: 4,
        ix: 5,
        iy: 6,
        sp: 0x3C00,
        pc: 0x0000,
        af_alt: 7,
        bc_alt: 8,
        de_alt: 9,
        hl_alt: 10,
    };
    let snap = |len: usize, seed: u64| {
        ace::Snapshot {
            memory: runs(len, seed),
            registers: regs,
        }
        .encode()
        .expect("ace")
    };
    let raw = ace::encode(&runs(0x6000, 3));
    s.target(
        "jupiter-ace-ace",
        |b| ace::Snapshot::parse(b).is_ok() && ace::decode(b).is_ok(),
        vec![
            ("3k", snap(0x2000, 1)),
            ("19k", snap(0x6000, 2)),
            ("35k", snap(0xA000, 3)),
            ("raw-runs", raw),
        ],
    );

    let file = |name: &[u8; 10], address: u16, len: u16| {
        [
            ace_tap::Header::bytes(*name, address, len).to_block(),
            ace_tap::Block::with_parity(&noise(usize::from(len), u64::from(address))),
        ]
    };
    s.target(
        "jupiter-ace-tap",
        |b| ace_tap::decode(b).is_ok(),
        vec![
            (
                "bytes",
                ace_tap::encode(&file(b"sprites   ", 0x2C00, 300)).expect("ace tap"),
            ),
            (
                "two-files",
                ace_tap::encode(
                    &[
                        file(b"one       ", 0x3C51, 40),
                        file(b"two       ", 0x4000, 2000),
                    ]
                    .concat(),
                )
                .expect("ace tap"),
            ),
        ],
    );

    let tape = |name: Option<&str>, base: u16, _sv: usize, basic: usize| mtx::TapeImage {
        name: name.map(str::to_owned),
        system_variables_base: base,
        system_variables: noise(usize::from(0xFB4Au16 - base) + 1, 1),
        basic: noise(basic, 2),
    };
    let run = mtx::RunProgram {
        code_base: 0x4000,
        code: noise(300, 3),
    };
    s.target(
        "memotech-mtx-mtx",
        |b| mtx::TapeImage::parse(b).is_ok() || mtx::RunProgram::parse(b).is_ok(),
        vec![
            (
                "basic-named",
                tape(Some("PROG"), 0xFA00, 40, 200).encode().expect("mtx"),
            ),
            (
                "basic-unnamed",
                tape(None, 0xFB00, 10, 30).encode().expect("mtx"),
            ),
            ("run", run.encode().expect("mtx")),
        ],
    );
}

fn nintendo(s: &mut Seeds) {
    use format198x_nintendo_game_boy_cartridge as gb;
    use format198x_nintendo_nes_ines as nes;
    use format198x_nintendo_snes_sfc as sfc;
    let rom = |size_byte: u8, cart: u8, ram: u8, cgb: u8, seed: u64| {
        let len = 0x8000usize << size_byte;
        let mut r = runs(len, seed);
        r[0x134..0x144].copy_from_slice(b"SEEDGEN\0\0\0\0\0\0\0\0\0");
        r[0x143] = cgb;
        r[0x147] = cart;
        r[0x148] = size_byte;
        r[0x149] = ram;
        gb::set_checksums(&mut r).expect("gb");
        r
    };
    let mut gb_seeds: Vec<(&str, Vec<u8>)> = vec![
        ("rom-only-32k", rom(0, 0x00, 0, 0, 1)),
        ("mbc1-64k", rom(1, 0x01, 0, 0, 2)),
        ("mbc1-ram-battery-128k", rom(2, 0x03, 2, 0, 3)),
        ("mbc2-64k", rom(1, 0x06, 0, 0, 4)),
        ("mbc3-timer-256k", rom(3, 0x10, 3, 0x80, 5)),
        ("mbc5-rumble-512k", rom(4, 0x1E, 4, 0xC0, 6)),
        ("mbc5-1m-ram128k", rom(5, 0x1B, 5, 0, 7)),
    ];
    // One minimum-size image for every cartridge-type byte the crate decodes.
    let mut decoded_types = 0;
    for byte in 0..=255u8 {
        let image = rom(0, byte, 0, 0, 100 + u64::from(byte));
        if gb::CartridgeHeader::parse(&image).is_ok() {
            let name: &'static str = Box::leak(format!("cart-type-{byte:02x}").into_boxed_str());
            gb_seeds.push((name, image));
            decoded_types += 1;
        }
    }
    assert!(
        decoded_types >= 28,
        "only {decoded_types} cartridge types decode"
    );
    // Every RAM-size code, and the CGB flag values, at minimum size.
    for code in 0..=5u8 {
        let image = rom(0, 0x03, code, 0, 200 + u64::from(code));
        if gb::CartridgeHeader::parse(&image).is_ok() {
            let name: &'static str = Box::leak(format!("ram-code-{code}").into_boxed_str());
            gb_seeds.push((name, image));
        }
    }
    for flag in [0x80u8, 0xC0, 0x01] {
        let image = rom(0, 0x00, 0, flag, 300 + u64::from(flag));
        if gb::CartridgeHeader::parse(&image).is_ok() {
            let name: &'static str = Box::leak(format!("cgb-flag-{flag:02x}").into_boxed_str());
            gb_seeds.push((name, image));
        }
    }
    s.target(
        "nintendo-game-boy-cartridge",
        |b| gb::CartridgeHeader::parse(b).is_ok(),
        gb_seeds,
    );

    let prg = |banks: usize, seed: u64| noise(banks * 16384, seed);
    let chr = |banks: usize, seed: u64| noise(banks * 8192, seed);
    let trainer = noise(512, 9);
    let img = |mapper: u16,
               mir: nes::HeaderMirroring,
               bat: bool,
               v2: bool,
               tr: Option<&[u8]>,
               p: &[u8],
               c: &[u8]| {
        nes::encode(&nes::NewImage {
            mapper_number: mapper,
            mirroring: mir,
            has_battery: bat,
            nes_2_0: v2,
            trainer: tr,
            prg_rom: p,
            chr_rom: c,
        })
        .expect("nes")
    };
    let mut trailing = img(
        0,
        nes::HeaderMirroring::Horizontal,
        false,
        false,
        None,
        &prg(1, 1),
        &chr(1, 2),
    );
    trailing.extend_from_slice(b"title text");
    s.target(
        "nintendo-nes-ines",
        |b| nes::parse(b).is_ok(),
        vec![
            (
                "nrom",
                img(
                    0,
                    nes::HeaderMirroring::Horizontal,
                    false,
                    false,
                    None,
                    &prg(1, 1),
                    &chr(1, 2),
                ),
            ),
            (
                "mmc3-battery-trainer",
                img(
                    4,
                    nes::HeaderMirroring::Vertical,
                    true,
                    false,
                    Some(&trainer),
                    &prg(4, 3),
                    &chr(4, 4),
                ),
            ),
            (
                "chr-ram",
                img(
                    1,
                    nes::HeaderMirroring::FourScreen,
                    false,
                    false,
                    None,
                    &prg(2, 5),
                    &[],
                ),
            ),
            (
                "nes2-mapper-300",
                img(
                    300,
                    nes::HeaderMirroring::Vertical,
                    false,
                    true,
                    None,
                    &prg(2, 6),
                    &chr(2, 7),
                ),
            ),
            (
                "nes2-trainer",
                img(
                    2,
                    nes::HeaderMirroring::Horizontal,
                    true,
                    true,
                    Some(&trainer),
                    &prg(1, 8),
                    &[],
                ),
            ),
            ("trailing-bytes", trailing),
        ],
    );

    let sfc_rom = |map: sfc::MapMode, len: usize, chipset: u8, ram: u8, dest: u8, copier: bool| {
        let mut r = runs(len, u64::from(chipset) + len as u64);
        let base = map.header_offset();
        r[base..base + 21].copy_from_slice(b"SEEDGEN SNES TEST ROM");
        r[base + 0x15] = if map == sfc::MapMode::LoRom {
            0x20
        } else {
            0x21
        };
        r[base + 0x16] = chipset;
        r[base + 0x17] = (len.trailing_zeros() - 10) as u8;
        r[base + 0x18] = ram;
        r[base + 0x19] = dest;
        r[base + 0x3C..base + 0x3E].copy_from_slice(&0x8000u16.to_le_bytes());
        sfc::set_checksum(&mut r, map).expect("sfc");
        if copier {
            let mut f = vec![0u8; 512];
            f.extend(r);
            f
        } else {
            r
        }
    };
    use sfc::MapMode::{HiRom, LoRom};
    let mut items = vec![
        ("lorom-128k", sfc_rom(LoRom, 0x20000, 0, 0, 0, false)),
        ("lorom-32k", sfc_rom(LoRom, 0x8000, 0, 0, 0, false)),
        ("lorom-pal", sfc_rom(LoRom, 0x10000, 0, 0, 2, false)),
        (
            "lorom-copier-header",
            sfc_rom(LoRom, 0x20000, 0, 0, 1, true),
        ),
        ("hirom-128k", sfc_rom(HiRom, 0x20000, 0x02, 3, 0, false)),
        ("hirom-64k", sfc_rom(HiRom, 0x10000, 0x01, 1, 0, false)),
    ];
    for (name, chipset) in [
        ("ram", 1u8),
        ("sa1", 0x35),
        ("dsp", 0x03),
        ("superfx", 0x13),
        ("cx4", 0xF3),
    ] {
        items.push((
            Box::leak(format!("lorom-chipset-{name}").into_boxed_str()) as &str,
            sfc_rom(LoRom, 0x20000, chipset, 3, 0, false),
        ));
    }
    s.target("nintendo-snes-sfc", |b| sfc::parse(b).is_ok(), items);
}
