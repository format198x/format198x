use crate::{Seeds, noise, runs};

pub fn all(s: &mut Seeds) {
    pictures(s);
    basic(s);
    crt(s);
    g64(s);
    files(s);
    tapes(s);
}

fn pictures(s: &mut Seeds) {
    use format198x_commodore_c64_art_studio as a;
    use format198x_commodore_c64_koala as k;
    let art = |seed: u64| a::ArtStudio {
        bitmap: noise(8000, seed),
        screen_ram: noise(1000, seed + 1),
    };
    let mut blank = a::ArtStudio::blank();
    blank.bitmap[0] = 0xFF;
    s.target(
        "commodore-c64-art-studio",
        |b| a::decode(b).is_ok(),
        vec![
            ("noise", a::encode(&art(1)).expect("art")),
            ("blank", a::encode(&blank).expect("art")),
            (
                "runs",
                a::encode(&a::ArtStudio {
                    bitmap: runs(8000, 3),
                    screen_ram: runs(1000, 4),
                })
                .expect("art"),
            ),
        ],
    );
    let koala = |seed: u64, bg: u8| k::Koala {
        bitmap: noise(8000, seed),
        screen_ram: noise(1000, seed + 1),
        color_ram: noise(1000, seed + 2),
        background: bg,
    };
    s.target(
        "commodore-c64-koala",
        |b| k::decode(b).is_ok(),
        vec![
            ("noise", k::encode(&koala(1, 6)).expect("koala")),
            ("blank", k::encode(&k::Koala::blank()).expect("koala")),
            (
                "other-background",
                k::encode(&koala(9, 0x0F)).expect("koala"),
            ),
        ],
    );
}

const C64_TEXT: &str = "10 PRINT \"HELLO\"\n20 FOR I=1 TO 10:PRINT I;:NEXT I\n30 IF A>5 THEN GOTO 10\n40 REM COMMENT\n50 DATA 1,2,3\n60 POKE 53280,0:END\n";

fn basic(s: &mut Seeds) {
    use format198x_commodore_c64_bas as b;
    let prog = b::tokenise(C64_TEXT).expect("tokenise").bytes;
    let tiny = b::tokenise("10 END\n").expect("tokenise").bytes;
    let ok = |x: &[u8]| b::list(x).is_ok();
    s.target(
        "commodore-c64-bas",
        ok,
        vec![
            ("program.prg", prog.clone()),
            ("tiny.prg", tiny),
            ("long.prg", {
                let text: String = (1..=200)
                    .map(|i| format!("{} PRINT {i}:GOTO {}\n", i * 10, i * 10 + 10))
                    .collect();
                b::tokenise(&text).expect("tokenise").bytes
            }),
        ],
    );
}

fn crt(s: &mut Seeds) {
    use format198x_commodore_c64_crt as c;
    use format198x_commodore_vic_20_crt as v;
    let chip = |ty: u16, bank: u16, addr: u16, len: usize, seed: u64| c::CrtChip {
        chip_type: ty,
        bank,
        load_address: addr,
        data: noise(len, seed),
    };
    let cart = |hw: u16, exrom: bool, game: bool, chips: Vec<c::CrtChip>| c::CrtCartridge {
        hardware_type: hw,
        exrom,
        game,
        name: "SEED CART".to_owned(),
        chips,
    };
    s.target(
        "commodore-c64-crt",
        |b| c::parse(b).is_ok(),
        vec![
            (
                "rom8k",
                c::encode(&cart(0, false, true, vec![chip(0, 0, 0x8000, 8192, 1)])).expect("crt"),
            ),
            (
                "rom16k-two-chips",
                c::encode(&cart(
                    0,
                    false,
                    false,
                    vec![chip(0, 0, 0x8000, 8192, 2), chip(0, 0, 0xA000, 8192, 3)],
                ))
                .expect("crt"),
            ),
            (
                "rom16k-one-chip",
                c::encode(&cart(0, false, false, vec![chip(0, 0, 0x8000, 16384, 4)])).expect("crt"),
            ),
            (
                "ultimax",
                c::encode(&cart(0, true, false, vec![chip(0, 0, 0xE000, 8192, 5)])).expect("crt"),
            ),
            (
                "banked",
                c::encode(&cart(
                    19,
                    false,
                    true,
                    (0..8)
                        .map(|i| chip(0, i, 0x8000, 8192, u64::from(i) + 7))
                        .collect(),
                ))
                .expect("crt"),
            ),
            (
                "none-mode",
                c::encode(&cart(0, true, true, vec![chip(2, 0, 0x8000, 4096, 6)])).expect("crt"),
            ),
        ],
    );

    let block = |addr: u16, len: usize, seed: u64| v::CartridgeBlock {
        load_address: addr,
        data: noise(len, seed),
    };
    let vc = |blocks: Vec<v::CartridgeBlock>| {
        v::encode(&v::Cartridge {
            hardware_type: 0,
            name: "VIC SEED".to_owned(),
            blocks,
        })
        .expect("vic crt")
    };
    s.target(
        "commodore-vic-20-crt",
        |b| v::parse(b).is_ok(),
        vec![
            ("blk5-8k", vc(vec![block(0xA000, 0x2000, 1)])),
            ("blk5-4k", vc(vec![block(0xA000, 0x1000, 2)])),
            (
                "blk1-2-3",
                vc(vec![
                    block(0x2000, 0x2000, 3),
                    block(0x4000, 0x2000, 4),
                    block(0x6000, 0x2000, 5),
                ]),
            ),
            (
                "blk2-and-5",
                vc(vec![block(0x4000, 0x2000, 6), block(0xA000, 0x2000, 7)]),
            ),
            ("raw-2k", noise(0x800, 8)),
            ("raw-4k", noise(0x1000, 9)),
            ("raw-8k", noise(0x2000, 10)),
        ],
    );
}

fn g64(s: &mut Seeds) {
    use format198x_commodore_c64_g64 as g;
    let track = |slot: usize, len: usize| g::G64Track {
        gcr: noise(len, slot as u64),
        speed_zone: g::standard_speed_zone(slot),
    };
    let full = g::G64Image {
        version: 0,
        max_track_length: 7928,
        half_tracks: (0..84)
            .map(|i| {
                if i % 2 == 0 {
                    Some(track(i, 7692 - (i / 2) * 20))
                } else {
                    None
                }
            })
            .collect(),
    };
    let sparse = g::G64Image {
        version: 0,
        max_track_length: 7928,
        half_tracks: vec![
            Some(track(0, 7000)),
            Some(track(1, 600)),
            None,
            Some(track(3, 7692)),
        ],
    };
    let single = g::G64Image {
        version: 0,
        max_track_length: 100,
        half_tracks: vec![Some(track(0, 100))],
    };
    s.target(
        "commodore-c64-g64",
        |b| g::parse(b).is_ok(),
        vec![
            ("full-35-tracks", g::write(&full).expect("g64")),
            ("sparse", g::write(&sparse).expect("g64")),
            ("single", g::write(&single).expect("g64")),
        ],
    );
}

fn files(s: &mut Seeds) {
    use format198x_commodore_c64_p00 as p;
    use format198x_commodore_c64_prg as prg;
    use format198x_commodore_c64_t64 as t;
    let body = |len: usize, seed: u64| {
        let mut d = vec![0x01, 0x08];
        d.extend(noise(len, seed));
        d
    };
    s.target(
        "commodore-c64-prg",
        |b| prg::PrgFile::parse(b).is_ok(),
        vec![
            ("basic-load", body(300, 1)),
            ("load-only", vec![0x00, 0xC0]),
            ("code-c000", {
                let mut d = vec![0x00, 0xC0];
                d.extend(noise(4000, 2));
                d
            }),
        ],
    );
    let p00 = |name: &str, kind: &str, len: usize| {
        let mut f = p::P00File {
            name: name.to_owned(),
            record_size: 0,
            data: body(len, 5),
        };
        f.record_size = 0;
        let _ = kind;
        p::encode(&f).expect("p00")
    };
    let mut rel = p::P00File {
        name: "RELFILE".to_owned(),
        record_size: 40,
        data: noise(400, 6),
    };
    rel.record_size = 40;
    s.target(
        "commodore-c64-p00",
        |b| p::parse(b).is_ok(),
        vec![
            ("prg", p00("HELLO", "P00", 100)),
            ("long-name", p00("SIXTEEN CHARS NM", "P00", 10)),
            ("rel", p::encode(&rel).expect("p00")),
        ],
    );
    let prog = |name: &str, addr: u16, len: usize, seed: u64| t::T64Program {
        name: name.to_owned(),
        start_address: addr,
        end_address: addr.wrapping_add(len as u16),
        data: noise(len, seed),
    };
    s.target(
        "commodore-c64-t64",
        |b| t::extract_first_program(b).is_ok() && t::extract_programs(b).is_ok(),
        vec![
            (
                "one",
                t::encode("TAPE ONE", &[prog("GAME", 0x0801, 500, 1)]).expect("t64"),
            ),
            (
                "three",
                t::encode(
                    "TAPE THREE",
                    &[
                        prog("A", 0x0801, 100, 2),
                        prog("B", 0xC000, 2000, 3),
                        prog("C", 0x0801, 7, 4),
                    ],
                )
                .expect("t64"),
            ),
            (
                "many",
                t::encode(
                    "MANY",
                    &(0..30)
                        .map(|i| prog(&format!("P{i}"), 0x0801, 20 + i as usize, i))
                        .collect::<Vec<_>>(),
                )
                .expect("t64"),
            ),
        ],
    );
}

fn tapes(s: &mut Seeds) {
    use format198x_commodore_c64_tap as t;
    let pulses = |n: usize, long: bool| -> Vec<u32> {
        noise(n, 3)
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                if long && i % 50 == 0 {
                    3000 + u32::from(b) * 40
                } else {
                    8 * (u32::from(b) % 100 + 20)
                }
            })
            .collect()
    };
    let mk = |version: u8, system: t::TapSystem, video: t::TapVideo, p: Vec<u32>| {
        let mut out = t::encode_tap(&t::TapImage {
            version,
            system,
            video,
            pulses: p,
        })
        .expect("seed pulses are writable");
        out[12] = version;
        out
    };
    let mut c16 = mk(1, t::TapSystem::C16, t::TapVideo::Pal, pulses(200, false));
    c16[..12].copy_from_slice(b"C16-TAPE-RAW");
    s.target(
        "commodore-c64-tap",
        |b| t::parse_tap(b).is_ok(),
        vec![
            (
                "v1-c64-pal-extended",
                mk(1, t::TapSystem::C64, t::TapVideo::Pal, pulses(2000, true)),
            ),
            (
                "v1-vic20-ntsc",
                mk(
                    1,
                    t::TapSystem::Vic20,
                    t::TapVideo::Ntsc,
                    pulses(300, false),
                ),
            ),
            (
                "v0-c64",
                mk(0, t::TapSystem::C64, t::TapVideo::PalN, pulses(300, false)),
            ),
            ("v1-c16-magic", c16),
            (
                "v1-empty",
                mk(1, t::TapSystem::Pet, t::TapVideo::NtscOld, vec![]),
            ),
        ],
    );
}
