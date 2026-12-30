use crate::{Seeds, noise, runs};

pub fn all(s: &mut Seeds) {
    adfs(s);
    acorn_dfs(s);
    fat12(s);
    atr(s);
    st_and_msa(s);
    cpc(s);
    adf(s);
    cbm(s);
    mdr(s);
    trd(s);
    scl(s);
    dragon_disk(s);
    fds(s);
    woz(s);
}

fn adfs(s: &mut Seeds) {
    use format198x_acorn_adfs as a;
    let mut items = Vec::new();
    for (name, f) in [
        ("s.ssd", a::Format::S),
        ("m.ads", a::Format::M),
        ("l.adl", a::Format::L),
    ] {
        items.push((name, a::blank(f, "SEED")));
    }
    // Short images that `padded` / `detect` accept by length alone.
    items.push((
        "short-s.ssd",
        a::blank(a::Format::S, "SHORT")[..80 * 1024].to_vec(),
    ));
    s.target(
        "acorn-adfs",
        |b| a::detect(b).is_ok() && a::root_directory(b).is_ok(),
        items,
    );
}

fn acorn_dfs(s: &mut Seeds) {
    use format198x_acorn_dfs as d;
    let file = |name: &str, len: usize| d::File {
        directory: b'$',
        name: name.as_bytes().to_vec(),
        load_address: 0xFFFF_1900,
        execution_address: 0xFFFF_1900,
        locked: len == 0,
        data: noise(len, 5),
    };
    let side = d::Side {
        title: b"SEED".to_vec(),
        boot: d::Boot::Run,
        files: vec![file("!BOOT", 300), file("EMPTY", 0), file("GAME", 2000)],
        ..d::Side::new(d::FORTY_TRACKS)
    };
    let image = side.write().expect("dfs");
    // Cut short after the last file, as many images are.
    let short = image[..12 * d::SECTOR_LENGTH].to_vec();
    s.target(
        "acorn-dfs",
        |b| d::Side::read(b).is_ok(),
        vec![
            ("two-sided.dsd", d::join_sides(&short, &short)),
            ("files.ssd", short),
            (
                "blank.ssd",
                d::Side::new(d::EIGHTY_TRACKS).write().expect("dfs")[..512].to_vec(),
            ),
        ],
    );
}

fn fat12(s: &mut Seeds) {
    use format198x_fat12 as f;
    let file = |name: &str, len: usize| f::File::new(name, noise(len, 7)).expect("name");
    let mut disk = f::Disk::new(f::Layout::SINGLE_SIDED_160K);
    disk.label = Some(*b"SEED       ");
    disk.files = vec![
        file("AUTOEXEC.BAS", 60),
        file("EMPTY", 0),
        file("GAME.BIN", 1500),
    ];
    let mut inner = f::Folder::new("INNER").expect("name");
    inner.files.push(file("DEEP.PRG", 40));
    let mut auto = f::Folder::new("AUTO").expect("name");
    auto.files.push(file("GAME.PRG", 600));
    auto.folders.push(inner);
    let mut nested = f::Disk::new(f::Layout::SINGLE_SIDED_160K);
    nested.folders.push(auto);
    let mut nested = nested.write().expect("fat12 folders");
    let mut image = disk.write().expect("fat12");
    // Cut short after the last file, to keep the seeds small.
    nested.truncate(12 * f::SECTOR_LENGTH);
    image.truncate(12 * f::SECTOR_LENGTH);
    let mut early = image.clone();
    early[..f::SECTOR_LENGTH].fill(0);
    s.target(
        "fat12",
        |b| f::Disk::read(b).is_ok(),
        vec![
            ("files.img", image),
            ("early.img", early),
            ("folders.img", nested),
        ],
    );
}

fn atr_file(size: u16, raw: &[u8]) -> Vec<u8> {
    let paragraphs = raw.len() / 16;
    let mut out = vec![0u8; 16];
    out[0] = 0x96;
    out[1] = 0x02;
    out[2..4].copy_from_slice(&(paragraphs as u16).to_le_bytes());
    out[4..6].copy_from_slice(&size.to_le_bytes());
    out[6] = (paragraphs >> 16) as u8;
    out.extend_from_slice(raw);
    out
}

fn atr(s: &mut Seeds) {
    use format198x_atari_8bit_atr::AtrImage;
    let sd = noise(720 * 128, 1);
    let ed = noise(1040 * 128, 2);
    // 256-byte sectors: logical (short boot sectors), physical, padded.
    let logical = noise(384 + 717 * 256, 3);
    let mut physical = noise(720 * 256, 4);
    physical[384..768].fill(0x5A);
    let mut padded = noise(720 * 256, 5);
    padded[384..768].fill(0);
    let mut trailing = logical.clone();
    trailing.extend_from_slice(&[1, 2, 3, 4, 5]);
    let mut flags = atr_file(128, &sd);
    flags[7] = 0x10;
    flags[8] = 7;
    let blank128 = AtrImage::blank(128, 720).expect("blank").encode();
    let blank256 = AtrImage::blank(256, 720).expect("blank").encode();
    s.target(
        "atari-8bit-atr",
        |b| AtrImage::parse(b).is_ok(),
        vec![
            ("sd-128x720", atr_file(128, &sd)),
            ("ed-128x1040", atr_file(128, &ed)),
            ("dd-256-logical", atr_file(256, &logical)),
            ("dd-256-physical", atr_file(256, &physical)),
            ("dd-256-padded", atr_file(256, &padded)),
            ("dd-256-trailing", atr_file(256, &trailing)),
            ("sd-flags-bad-sector", flags),
            ("blank-128", blank128),
            ("blank-256", blank256),
        ],
    );
}

fn st_boot(data: &mut [u8], total: u16, spt: u16, sides: u16) {
    data[0x0B..0x0D].copy_from_slice(&512u16.to_le_bytes());
    data[0x13..0x15].copy_from_slice(&total.to_le_bytes());
    data[0x18..0x1A].copy_from_slice(&spt.to_le_bytes());
    data[0x1A..0x1C].copy_from_slice(&sides.to_le_bytes());
}

fn st_and_msa(s: &mut Seeds) {
    use format198x_atari_st_msa as msa;
    use format198x_atari_st_st as st;
    // (tracks, sides, sectors per track)
    let geometries = [
        (80, 2, 9),
        (80, 1, 9),
        (80, 2, 10),
        (80, 1, 10),
        (80, 2, 11),
        (80, 2, 12),
        (81, 2, 9),
        (82, 2, 9),
        (84, 2, 9),
    ];
    let mut items = Vec::new();
    for (t, sd, sp) in geometries {
        let n = t * sd * sp * 512;
        items.push((
            format!("size-{t}x{sd}x{sp}.st"),
            runs(n, (t + sd + sp) as u64),
        ));
    }
    // Sizes only the boot-sector parameter block can name.
    for (t, sd, sp) in [
        (40u16, 1u16, 9u16),
        (40, 2, 9),
        (40, 1, 10),
        (86, 2, 12),
        (60, 2, 8),
    ] {
        let n = usize::from(t * sd * sp) * 512;
        let mut d = noise(n, u64::from(t + sd + sp));
        st_boot(&mut d, t * sd * sp, sp, sd);
        items.push((format!("bpb-{t}x{sd}x{sp}.st"), d));
    }
    let mut trailing = runs(80 * 2 * 9 * 512, 99);
    st_boot(&mut trailing, 1440, 9, 2);
    trailing.extend_from_slice(&[0xAA; 100]);
    items.push(("bpb-trailing.st".to_owned(), trailing));
    let blank = st::blank(st::Geometry {
        tracks: 80,
        sides: 2,
        sectors_per_track: 9,
    });
    items.push((
        "blank-80x2x9.st".to_owned(),
        blank.to_bytes().expect("blank st"),
    ));
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target("atari-st-st", |b| st::parse(b).is_ok(), items);

    let mut items = Vec::new();
    for (t, sd, sp) in [
        (80usize, 2usize, 9usize),
        (80, 1, 9),
        (80, 2, 10),
        (80, 2, 11),
        (40, 1, 9),
        (82, 2, 9),
        (80, 2, 18),
        (3, 1, 1),
    ] {
        let data = if (t, sd, sp) == (80, 2, 9) {
            // A mix of compressible and incompressible tracks.
            let mut d = runs(t * sd * sp * 512, 7);
            let tr = sp * 512 * sd;
            d[tr * 5..tr * 6].copy_from_slice(&noise(tr, 8));
            d[tr * 6..tr * 7].fill(0);
            d
        } else {
            runs(t * sd * sp * 512, (t + sp) as u64)
        };
        let bytes = msa::write(sp, sd, &data).expect("msa write");
        items.push((format!("msa-{t}x{sd}x{sp}.msa"), bytes));
    }
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target("atari-st-msa", |b| msa::parse(b).is_ok(), items);
}

fn cpc(s: &mut Seeds) {
    use c::{DiskImage, DiskSector, DiskTrack};
    use format198x_amstrad_cpc_dsk as c;
    let sector = |cyl: u8, head: u8, id: u8, n: u8, seed: u64| DiskSector {
        c: cyl,
        h: head,
        id,
        n,
        st1: 0,
        st2: 0,
        data: noise(128usize << n, seed),
    };
    let geom = |sides: u8, tracks: u8, ids: &[u8], n: u8| DiskImage {
        sides,
        tracks_per_side: tracks,
        tracks: (0..sides)
            .map(|h| {
                (0..tracks)
                    .map(|t| DiskTrack {
                        sectors: ids
                            .iter()
                            .map(|&id| {
                                sector(
                                    t,
                                    h,
                                    id,
                                    n,
                                    u64::from(t) * 31 + u64::from(id) + u64::from(h) * 977,
                                )
                            })
                            .collect(),
                    })
                    .collect()
            })
            .collect(),
    };
    let data9: Vec<u8> = (0xC1..=0xC9).collect();
    let sys9: Vec<u8> = (1..=9).collect();
    let mut with_error = geom(1, 3, &data9, 2);
    with_error.tracks[0][1].sectors[2].st1 = 0x20;
    with_error.tracks[0][1].sectors[2].st2 = 0x20;
    with_error.tracks[0][2].sectors[0].st2 = c::ST2_CM;
    let mut empty_track = geom(1, 3, &data9, 2);
    empty_track.tracks[0][1] = DiskTrack::default();
    let mut odd_sizes = geom(1, 2, &[1, 2, 3], 1);
    odd_sizes.tracks[0][1] = DiskTrack {
        sectors: vec![sector(1, 0, 1, 3, 5), sector(1, 0, 2, 0, 6)],
    };

    let enc = |i: &DiskImage| c::encode_extended(i).expect("encode edsk");
    let edsk_40 = enc(&geom(1, 40, &data9, 2));
    let edsk_2s = enc(&geom(2, 5, &sys9, 2));
    let edsk_err = enc(&with_error);
    let edsk_empty = enc(&empty_track);
    let edsk_odd = enc(&odd_sizes);

    // The standard (non-extended) container: same track blocks, one length.
    let mut standard = edsk_2s.clone();
    let track_len = usize::from(standard[0x34]) * 256;
    standard[..0x30].fill(0);
    standard[..34].copy_from_slice(b"MV - CPCEMU Disk-File\r\nDisk-Info\r\n");
    standard[0x32..0x34].copy_from_slice(&(track_len as u16).to_le_bytes());
    standard[0x34..0x100].fill(0);

    // A real +3 data disk, from the crate's own mastering.
    let basic = c::plus3::basic(b"\x00\x0a\x04\x00\xf4\x0d", 10).expect("basic");
    let code = c::plus3::code(&noise(700, 3), 0x8000).expect("code");
    let raw = c::plus3::master(&[
        c::plus3::File {
            name: "SEED.BAS",
            bytes: &basic,
        },
        c::plus3::File {
            name: "SEED.BIN",
            bytes: &code,
        },
    ])
    .expect("master");
    let plus3 = DiskImage {
        sides: 1,
        tracks_per_side: 40,
        tracks: vec![
            (0..40)
                .map(|t| DiskTrack {
                    sectors: (0..9u8)
                        .map(|i| DiskSector {
                            c: t,
                            h: 0,
                            id: i + 1,
                            n: 2,
                            st1: 0,
                            st2: 0,
                            data: raw[(usize::from(t) * 9 + usize::from(i)) * 512..][..512]
                                .to_vec(),
                        })
                        .collect(),
                })
                .collect(),
        ],
    };
    let plus3_dsk = enc(&plus3);
    let amsdos_dsk = c::amsdos::master(&[c::amsdos::File {
        name: "SEED.BIN",
        contents: c::amsdos::Contents::Binary {
            data: &noise(700, 4),
            load: 0x4000,
            entry: 0x4000,
        },
    }])
    .expect("master");

    s.target(
        "amstrad-cpc-dsk",
        |b| c::parse(b).is_ok() && c::parse_container(b).is_ok(),
        vec![
            ("edsk-40x1x9", edsk_40),
            ("edsk-5x2x9", edsk_2s),
            ("edsk-errors", edsk_err),
            ("edsk-empty-track", edsk_empty),
            ("edsk-mixed-sizes", edsk_odd),
            ("std-5x2x9", standard),
            ("plus3-data-disk", plus3_dsk),
            ("amsdos-data-disk", amsdos_dsk),
        ],
    );
}

fn adf(s: &mut Seeds) {
    use format198x_commodore_amiga_adf as a;
    let exe = {
        let mut hunk = Vec::new();
        for w in [0x3F3u32, 0, 1, 0, 0, 2, 0x3E9, 2] {
            hunk.extend_from_slice(&w.to_be_bytes());
        }
        hunk.extend_from_slice(&[0x70, 0x00, 0x4E, 0x75]);
        hunk.extend_from_slice(&0x3F2u32.to_be_bytes());
        hunk.extend_from_slice(&[0; 4]);
        hunk
    };
    let big = noise(20_000, 11);
    let mut items: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, geom) in [("dd", a::DD), ("hd", a::HD), ("dd-82", a::DD_82)] {
        for (fsn, fs) in [("ofs", a::FileSystem::Ofs), ("ffs", a::FileSystem::Ffs)] {
            let mut v = a::Volume::new("SEED", fs);
            v.set_geometry(geom).set_bootable(fsn == "ffs");
            v.add_file("c/small", b"hi\n").expect("add");
            v.add_file("s/startup-sequence", b"echo seed\n")
                .expect("add");
            v.add_file("big", &big).expect("add");
            v.add_dir("empty/inner").expect("dir");
            v.add_file("deep/er/file", &noise(2000, 3)).expect("add");
            let img = v.build().expect("build");
            if name == "dd" {
                // The international flag is the fourth byte of the boot block.
                let mut intl = img.clone();
                intl[3] |= 2;
                items.push((format!("{name}-{fsn}-intl.adf"), intl));
            }
            items.push((format!("{name}-{fsn}.adf"), img));
        }
    }
    items.push((
        "master.adf".to_owned(),
        a::master(&exe, "prog", "MASTER").expect("master"),
    ));
    items.push((
        "master-ffs.adf".to_owned(),
        a::master_fs(&exe, "prog", "MASTER", a::FileSystem::Ffs).expect("master"),
    ));
    items.push(("blank-dd.adf".to_owned(), a::ImageMut::blank(a::DD)));
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target(
        "commodore-amiga-adf",
        |b| a::Disk::open(b).is_ok() || a::Image::open(b).is_ok(),
        items,
    );
}

fn cbm(s: &mut Seeds) {
    use format198x_commodore_c64_d64 as d64;
    use format198x_commodore_c64_d81 as d81;
    use format198x_commodore_c128_d71 as d71;
    let prg = |len: usize, seed: u64| {
        let mut d = vec![0x01, 0x08];
        d.extend(noise(len, seed));
        d
    };
    macro_rules! disks {
        ($m:ident, $prog:ident, $err:expr, $target:literal, $ext:literal) => {{
            let p = |name: &str, len: usize, seed: u64| $m::$prog {
                name: name.to_owned(),
                data: prg(len, seed),
                blocks: 0,
            };
            let one = $m::master("SEED", "01", &[p("HELLO", 40, 1)]).expect("master");
            let few = $m::master(
                "SEED DISK",
                "AB",
                &[
                    p("SMALL", 10, 2),
                    p("MEDIUM", 1000, 3),
                    p("LARGE", 12_000, 4),
                ],
            )
            .expect("master");
            let many: Vec<_> = (0..20)
                .map(|i| p(&format!("FILE{i}"), 30 + i * 7, i as u64 + 9))
                .collect();
            let many = $m::master("MANY", "ZZ", &many).expect("master");
            let mut with_err = one.clone();
            with_err.extend(vec![1u8; $err]);
            let mut few_err = few.clone();
            few_err.extend((0..$err).map(|i| if i % 97 == 0 { 5 } else { 1 }));
            s.target(
                $target,
                |b| $m::parse_directory(b).is_ok() && $m::extract_first_prg(b).is_ok(),
                vec![
                    (concat!("one", $ext), one),
                    (concat!("few", $ext), few),
                    (concat!("many", $ext), many),
                    (concat!("one-errinfo", $ext), with_err),
                    (concat!("few-errinfo", $ext), few_err),
                ],
            );
        }};
    }
    disks!(d64, D64Program, 683, "commodore-c64-d64", ".d64");
    disks!(d71, D71Program, 1366, "commodore-c128-d71", ".d71");
    disks!(d81, D81Program, 3200, "commodore-c64-d81", ".d81");
}

fn mdr(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_mdr::MdrImage;
    const SECTOR: usize = 543;
    let blank10 = MdrImage::blank(10).to_bytes();
    let blank254 = MdrImage::blank(254).to_bytes();
    let mut data137 = noise(137 * SECTOR, 4);
    for (i, sector) in data137.chunks_mut(SECTOR).enumerate() {
        sector[0] = 0x01; // header block flag
        sector[1] = (i % 254) as u8;
    }
    let mut protected = data137.clone();
    protected.push(1);
    let mut unprotected = data137.clone();
    unprotected.push(0);
    s.target(
        "sinclair-zx-spectrum-mdr",
        |b| MdrImage::parse(b).is_ok(),
        vec![
            ("blank-10", blank10),
            ("blank-254", blank254),
            ("data-137", data137),
            ("data-137-wp", protected),
            ("data-137-nowp", unprotected),
        ],
    );
}

fn trd(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_trd as t;
    let header = |name: &[u8; 8], ext: u8, start: u16, len: u16, sectors: u8| {
        let mut h = [0u8; 14];
        h[..8].copy_from_slice(name);
        h[8] = ext;
        h[9..11].copy_from_slice(&start.to_le_bytes());
        h[11..13].copy_from_slice(&len.to_le_bytes());
        h[13] = sectors;
        h
    };
    let h1 = header(b"BOOT    ", b'B', 10, 200, 1);
    let h2 = header(b"CODE    ", b'C', 0x8000, 3000, 12);
    let body1 = noise(256, 1);
    let body2 = noise(12 * 256, 2);
    let files = [
        t::File {
            header: &h1,
            sectors: &body1,
        },
        t::File {
            header: &h2,
            sectors: &body2,
        },
    ];
    let label = *b"SEED    ";
    let mut items = Vec::new();
    for (name, g) in [
        ("80x2", t::Geometry::Tracks80DoubleSided),
        ("40x2", t::Geometry::Tracks40DoubleSided),
        ("80x1", t::Geometry::Tracks80SingleSided),
        ("40x1", t::Geometry::Tracks40SingleSided),
    ] {
        items.push((
            format!("{name}-files.trd"),
            t::pack_files(g, label, &files).expect("pack"),
        ));
        items.push((
            format!("{name}-empty.trd"),
            t::pack_files(g, label, &[]).expect("pack"),
        ));
    }
    // The first track and the 13 sectors the files take.
    let mut short = items[0].1.clone();
    short.truncate((16 + 13) * 256);
    items.push(("80x2-short.trd".to_owned(), short));
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target(
        "sinclair-zx-spectrum-trd",
        |b| t::Disk::from_bytes(b).is_ok(),
        items,
    );
}

fn scl(s: &mut Seeds) {
    use format198x_sinclair_zx_spectrum_scl as c;
    let mk = |sectors: u8| {
        let mut h = [0u8; 14];
        h[..8].copy_from_slice(b"FILE    ");
        h[8] = b'C';
        h[9..11].copy_from_slice(&0x8000u16.to_le_bytes());
        h[11..13].copy_from_slice(&(u16::from(sectors) * 256).to_le_bytes());
        h[13] = sectors;
        h
    };
    let (h1, h2, h3) = (mk(1), mk(7), mk(0));
    let (b1, b2) = (noise(256, 1), noise(7 * 256, 2));
    let files = [
        c::File {
            header: &h1,
            sectors: &b1,
        },
        c::File {
            header: &h2,
            sectors: &b2,
        },
        c::File {
            header: &h3,
            sectors: &[],
        },
    ];
    let with = c::encode(&files, c::Integrity::Checksum).expect("scl");
    let mut without = with.clone();
    without.truncate(without.len() - 4);
    let none = c::encode(&[], c::Integrity::Checksum).expect("scl");
    let mut one_file = c::encode(&files[..1], c::Integrity::Checksum).expect("scl");
    one_file.shrink_to_fit();
    s.target(
        "sinclair-zx-spectrum-scl",
        |b| c::decode(b).is_ok(),
        vec![
            ("three-files", with),
            ("three-files-no-trailer", without),
            ("empty", none),
            ("one-file", one_file),
        ],
    );
}

fn dragon_disk(s: &mut Seeds) {
    use format198x_dragon_data_dragon_disk as d;
    let mut items = Vec::new();
    for (t, sides) in [(40u8, 1u8), (40, 2), (80, 1), (80, 2), (35, 1)] {
        let n = usize::from(t) * usize::from(sides) * 18 * 256;
        let mut data = noise(n, u64::from(t) + u64::from(sides));
        // A directory entry the accessor can find: "SEED    BIN" on track 20.
        let off = d::DragonDiskImage::from_parts(t, sides, 18, 256, vec![0u8; n]).expect("parts");
        let _ = off;
        data[..4].copy_from_slice(b"DOS ");
        items.push((
            format!("{t}x{sides}.vdk"),
            d::DragonDiskImage::from_parts(t, sides, 18, 256, data)
                .expect("parts")
                .to_vdk_bytes()
                .expect("18x256 is writable"),
        ));
    }
    let items: Vec<(&str, Vec<u8>)> = items.iter().map(|(n, b)| (n.as_str(), b.clone())).collect();
    s.target(
        "dragon-data-dragon-disk",
        |b| d::parse_vdk(b).is_ok(),
        items,
    );
}

fn fds(s: &mut Seeds) {
    use format198x_nintendo_famicom_fds as f;
    let side = |files: &[(&[u8; 8], u16)]| {
        let mut out = vec![0u8; 56];
        out[0] = 1;
        out[1..15].copy_from_slice(&f::DISK_SIGNATURE);
        out[15] = 0x01;
        out[16..19].copy_from_slice(b"SED");
        out.extend_from_slice(&[2, files.len() as u8]);
        for (i, (name, size)) in files.iter().enumerate() {
            let mut h = vec![3u8, i as u8, i as u8 + 1];
            h.extend_from_slice(*name);
            h.extend_from_slice(&0x6000u16.to_le_bytes());
            h.extend_from_slice(&size.to_le_bytes());
            h.push(0);
            out.extend(h);
            out.push(4);
            out.extend(noise(usize::from(*size), i as u64 + 1));
        }
        out
    };
    let a = side(&[(b"KYODAKU-", 224), (b"PROGRAM1", 4000)]);
    let b = side(&[(b"SIDEB   ", 300)]);
    let items = vec![
        (
            "one-side-header",
            f::write(&[a.clone()], true).expect("fds"),
        ),
        (
            "two-sides-header",
            f::write(&[a.clone(), b.clone()], true).expect("fds"),
        ),
        ("one-side-raw", f::write(&[a.clone()], false).expect("fds")),
        ("two-sides-raw", f::write(&[a, b], false).expect("fds")),
    ];
    s.target("nintendo-famicom-fds", |b| f::parse(b).is_ok(), items);
}

fn woz(s: &mut Seeds) {
    use format198x_apple_ii_woz as w;
    let track = |bits: u32, seed: u64| w::Track {
        bits: noise(bits.div_ceil(8) as usize, seed),
        bit_count: bits,
    };
    let info = |wp: bool, boot: u8, timing: u8| w::Info {
        write_protected: wp,
        synchronized: true,
        cleaned: false,
        optimal_bit_timing: timing,
        boot_sector_format: boot,
    };
    let mut items = Vec::new();
    // 35 full tracks on quarter-track map positions 0, 4, 8, ...
    let tracks35: Vec<_> = (0..35)
        .map(|i| track(51_200 + i * 8, u64::from(i)))
        .collect();
    let mut map35 = [0xFFu8; 160];
    for i in 0..35usize {
        map35[i * 4] = i as u8;
        if i * 4 > 0 {
            map35[i * 4 - 1] = i as u8;
        }
    }
    let one = [track(1000, 1)];
    let mut map1 = [0xFFu8; 160];
    map1[0] = 0;
    let mut mapq = [0xFFu8; 160];
    mapq[..4].fill(0);
    mapq[4..8].fill(1);
    let two = [track(51_000, 2), track(50_017, 3)];
    for (name, i, map, tracks) in [
        ("35-tracks", info(false, 1, 32), map35, &tracks35[..]),
        (
            "35-tracks-wp-13sector",
            info(true, 2, 32),
            map35,
            &tracks35[..],
        ),
        ("one-track", info(false, 0, 40), map1, &one[..]),
        ("two-tracks-quarter-map", info(false, 3, 24), mapq, &two[..]),
    ] {
        items.push((
            name,
            w::Woz::from_tracks(i, map, tracks).expect("woz").to_bytes(),
        ));
    }
    s.target("apple-ii-woz", |b| w::Woz::parse(b).is_ok(), items);
}
