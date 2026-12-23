#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_amstrad_cpc_dsk as dsk;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn same(a: &dsk::DiskImage, b: &dsk::DiskImage) {
    assert_eq!(a.sides, b.sides, "sides");
    assert_eq!(a.tracks_per_side, b.tracks_per_side, "tracks per side");
    assert_eq!(a.tracks.len(), b.tracks.len());
    for (sa, sb) in a.tracks.iter().zip(&b.tracks) {
        assert_eq!(sa.len(), sb.len());
        for (ta, tb) in sa.iter().zip(sb) {
            assert_eq!(ta.sectors.len(), tb.sectors.len(), "sector count");
            for (x, y) in ta.sectors.iter().zip(&tb.sectors) {
                assert_eq!(
                    (x.c, x.h, x.id, x.n, x.st1, x.st2, &x.data),
                    (y.c, y.h, y.id, y.n, y.st1, y.st2, &y.data),
                    "sector"
                );
            }
        }
    }
}

fn sector(u: &mut Unstructured<'_>) -> dsk::DiskSector {
    let size = if args::len(u, 15) == 0 { 70_000 } else { 600 };
    dsk::DiskSector {
        c: args::num(u),
        h: args::num(u),
        id: args::num(u),
        n: args::num(u),
        st1: args::num(u),
        st2: args::num(u),
        data: args::payload(u, size),
    }
}

fn extended(u: &mut Unstructured<'_>) {
    let sides = args::len(u, 3) as u8;
    let tracks_per_side = if args::len(u, 15) == 0 {
        args::len(u, 110) as u8
    } else {
        args::len(u, 6) as u8
    };
    let mut tracks = Vec::new();
    // Occasionally declare a geometry the model does not match.
    let skew = args::len(u, 31) == 0;
    for _ in 0..sides {
        let mut side = Vec::new();
        for _ in 0..tracks_per_side {
            let count = if args::len(u, 15) == 0 { 31 } else { 10 };
            let mut track = dsk::DiskTrack::default();
            for _ in 0..args::len(u, count) {
                track.sectors.push(sector(u));
            }
            side.push(track);
        }
        if skew {
            side.pop();
        }
        tracks.push(side);
    }
    let image = dsk::DiskImage {
        sides,
        tracks_per_side,
        tracks,
    };
    if let Ok(bytes) = tap!(dsk::encode_extended(&image)) {
        let parsed = dsk::parse(&bytes).expect("the crate's own EDSK parses");
        same(&image, &parsed);
        // The container view must accept it too.
        probe!(dsk::parse_container(&bytes));
    }
}

fn name(u: &mut Unstructured<'_>) -> String {
    const GOOD: &[&str] = &["A", "DISK", "DIAG.BIN", "LONGNAME", "X.Y", "A_1.B_2", "F9"];
    match args::len(u, 9) {
        n @ 0..=6 => GOOD[n].to_owned(),
        7 => format!("F{}", args::len(u, 80)),
        _ => args::name_from(u, 13, b"ABCXYZ019_.abc"),
    }
}

/// Records on a +3 disk are 128 bytes; each directory entry names up to 16 blocks of 1 KiB.
fn plus3(u: &mut Unstructured<'_>) {
    use dsk::plus3;
    let mut names = Vec::new();
    let mut bodies = Vec::new();
    for _ in 0..args::len(u, 12) {
        names.push(name(u));
        let size = if args::flag(u) { 600 } else { 70_000 };
        let raw = args::payload(u, size);
        let body = match args::len(u, 3) {
            0 => {
                let line: u16 = args::num(u);
                tap!(plus3::basic(&raw, line)).unwrap_or(raw)
            }
            1 => {
                let load: u16 = args::num(u);
                tap!(plus3::code(&raw, load)).unwrap_or(raw)
            }
            _ => raw,
        };
        bodies.push(body);
    }
    let files: Vec<_> = names
        .iter()
        .zip(&bodies)
        .map(|(name, bytes)| plus3::File { name, bytes })
        .collect();
    let Ok(image) = tap!(plus3::master(&files)) else {
        return;
    };
    let parsed = dsk::parse(&image).expect("the crate's own +3 disk parses");
    assert_eq!((parsed.sides, parsed.tracks_per_side), (1, 40));
    let raw: Vec<u8> = parsed.tracks[0]
        .iter()
        .flat_map(|t| t.sectors.iter().flat_map(|s| s.data.iter().copied()))
        .collect();
    assert_eq!(raw.len(), 40 * 9 * 512);
    // Directory: 64 entries of 32 bytes at 9 sectors in; blocks are 1 KiB from there.
    let mut found: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in raw[4608..4608 + 2048].chunks(32).filter(|e| e[0] == 0) {
        let stem = String::from_utf8_lossy(&entry[1..9]).trim_end().to_owned();
        let ext = String::from_utf8_lossy(&entry[9..12]).trim_end().to_owned();
        let full = if ext.is_empty() {
            stem
        } else {
            format!("{stem}.{ext}")
        };
        let mut bytes = Vec::new();
        for &block in entry[16..32].iter().filter(|&&b| b != 0) {
            let at = 4608 + usize::from(block) * 1024;
            bytes.extend_from_slice(&raw[at..at + 1024]);
        }
        bytes.truncate(usize::from(entry[15]) * 128);
        if entry[12] == 0 {
            found.push((full, bytes));
        } else {
            let last = found
                .last_mut()
                .expect("continuation extent follows its file");
            assert_eq!(last.0, full, "extents of one file are adjacent");
            last.1.extend(bytes);
        }
    }
    assert_eq!(found.len(), files.len(), "file count");
    for ((name, bytes), file) in found.iter().zip(&files) {
        assert_eq!(name, file.name, "name reads back");
        // Records are 128 bytes: the last one is padded, the rest is the file.
        assert_eq!(
            bytes.len(),
            file.bytes.len().div_ceil(128) * 128,
            "{name} records"
        );
        assert_eq!(&bytes[..file.bytes.len()], file.bytes, "{name} content");
    }
}

/// An AMSDOS disk: a program's header says how long it is, and text ends at `&1A`.
fn amsdos(u: &mut Unstructured<'_>) {
    use dsk::amsdos::{Contents, File, HEADER_LENGTH, master};
    let mut parts = Vec::new();
    for _ in 0..args::len(u, 12) {
        let size = if args::flag(u) { 600 } else { 70_000 };
        let (load, entry): (u16, u16) = (args::num(u), args::num(u));
        parts.push((
            name(u),
            args::len(u, 2),
            load,
            entry,
            args::payload(u, size),
        ));
    }
    let files: Vec<File<'_>> = parts
        .iter()
        .map(|(name, kind, load, entry, data)| File {
            name,
            contents: match kind {
                0 => Contents::Basic(data),
                1 => Contents::Binary {
                    data,
                    load: *load,
                    entry: *entry,
                },
                _ => Contents::Text(data),
            },
        })
        .collect();
    let Ok(image) = tap!(master(&files)) else {
        return;
    };
    let parsed = dsk::parse(&image).expect("the crate's own AMSDOS disk parses");
    let volume: Vec<u8> = (0..40)
        .flat_map(|t| (0xc1..=0xc9).map(move |id| (t, id)))
        .flat_map(|(t, id)| parsed.sector(t, 0, id).expect("a sector").data.clone())
        .collect();
    let mut entries = volume[..2048].chunks(32).filter(|e| e[0] == 0);
    for (name, kind, load, entry, data) in &parts {
        let mut bytes = Vec::new();
        loop {
            let e = entries.next().expect("an entry for each extent");
            let (stem, ext) = name.split_once('.').unwrap_or((name, ""));
            assert_eq!(e[1..12], *format!("{stem:8}{ext:3}").as_bytes());
            for &block in e[16..].iter().filter(|b| **b != 0) {
                bytes.extend_from_slice(&volume[usize::from(block) * 1024..][..1024]);
            }
            // A full extent goes on in the next entry, unless the file ends there.
            let wanted = data.len() + 1 + if *kind == 2 { 0 } else { HEADER_LENGTH };
            if bytes.len() >= wanted {
                break;
            }
            assert_eq!(e[15], 128, "only the last extent is short");
        }
        let body = if *kind == 2 {
            &bytes[..]
        } else {
            let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
            assert_eq!(usize::from(word(24)), data.len());
            assert_eq!(word(64), word(24));
            assert_eq!(
                word(67),
                bytes[..67].iter().map(|b| u16::from(*b)).sum::<u16>()
            );
            if *kind == 1 {
                assert_eq!((bytes[18], word(21), word(26)), (2, *load, *entry));
            }
            &bytes[HEADER_LENGTH..]
        };
        assert_eq!(body[..data.len()], data[..], "{name} content");
        assert_eq!(body[data.len()], 0x1a, "{name} ends");
    }
    assert!(entries.next().is_none(), "no other files");
}

fn header(u: &mut Unstructured<'_>) {
    use dsk::plus3;
    let raw = args::payload(u, 3000);
    let sum = |h: &[u8]| h[..127].iter().fold(0u8, |a, b| a.wrapping_add(*b));
    let check = |framed: &[u8], kind: u8, p1: u16, p2: u16| {
        assert_eq!(&framed[..9], b"PLUS3DOS\x1a");
        assert_eq!(
            u32::from_le_bytes(framed[11..15].try_into().unwrap()) as usize,
            framed.len(),
            "header total length"
        );
        assert_eq!(framed[15], kind);
        assert_eq!(
            usize::from(u16::from_le_bytes([framed[16], framed[17]])),
            framed.len() - 128
        );
        assert_eq!(u16::from_le_bytes([framed[18], framed[19]]), p1);
        assert_eq!(u16::from_le_bytes([framed[20], framed[21]]), p2);
        assert_eq!(framed[127], sum(framed), "header checksum");
    };
    let line: u16 = args::num(u);
    if let Ok(framed) = tap!(plus3::basic(&raw, line)) {
        check(&framed, 0, line, raw.len() as u16);
        assert_eq!(&framed[128..], &raw[..]);
    }
    let load: u16 = args::num(u);
    if let Ok(framed) = tap!(plus3::code(&raw, load)) {
        check(&framed, 3, load, 0);
        assert_eq!(&framed[128..], &raw[..]);
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        // Parse, re-encode as Extended DSK, parse again: the model must survive.
        if let Ok(image) = tap!(dsk::parse(rest)) {
            if let Ok(bytes) = tap!(dsk::encode_extended(&image)) {
                let again = dsk::parse(&bytes).expect("re-encoded image parses");
                same(&image, &again);
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    match args::len(&mut u, 3) {
        0 => extended(&mut u),
        1 => plus3(&mut u),
        2 => amsdos(&mut u),
        _ => header(&mut u),
    }
});
