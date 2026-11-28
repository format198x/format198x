use format198x_commodore_amiga_hunk::{
    AppliedRelocation, Content, Executable, LoadError, MemoryPreference, ParseErrorKind, Symbol,
};

fn wire(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_be_bytes()).collect()
}

// Three local hunks numbered 1–3. The code has a longword at byte offset 2;
// the linker declared a larger allocation than the initialized image.
fn fixture() -> Vec<u8> {
    wire(&[
        1011,
        1,
        0x6c69_6200,
        0,
        4,
        1,
        3,
        3,
        0x4000_0002,
        0x8000_0003,
        1001,
        2,
        0xaabb_ffff,
        0xfffe_1234,
        1004,
        1,
        2,
        2,
        1,
        3,
        4,
        0,
        1008,
        1,
        0x676f_0000,
        0,
        0,
        1010,
        1002,
        1,
        0x1234_5678,
        1010,
        1003,
        2,
        1010,
    ])
}

#[test]
fn parses_loads_and_records_wrapping_word_aligned_relocations() {
    let exe = Executable::parse(&fixture()).expect("parse fixture");
    assert_eq!(exe.header().resident_names, [b"lib".to_vec()]);
    assert_eq!(exe.header().table_size, 4);
    assert_eq!(exe.header().first_hunk, 1);
    assert_eq!(exe.header().last_hunk, 3);
    assert_eq!(
        exe.hunks().iter().map(|h| h.memory).collect::<Vec<_>>(),
        [
            MemoryPreference::Any,
            MemoryPreference::Chip,
            MemoryPreference::Fast,
        ]
    );
    assert_eq!(exe.hunks()[0].allocation_words, 3);
    assert_eq!(
        exe.hunks()[0].symbols,
        [Symbol {
            name: b"go".to_vec(),
            value: 0
        }]
    );
    assert!(matches!(exe.hunks()[2].content, Content::Bss { words: 2 }));

    let loaded = exe
        .materialize(&[0x1000, 0x2000, 0x3000], 32)
        .expect("materialize");
    assert_eq!(
        loaded.hunks[0].bytes,
        [0xaa, 0xbb, 0, 0, 0x1f, 0xfe, 0x42, 0x34, 0, 0, 0, 0]
    );
    assert_eq!(loaded.hunks[1].bytes, [0x12, 0x34, 0x56, 0x78, 0, 0, 0, 0]);
    assert_eq!(loaded.hunks[2].bytes, [0; 12]);
    assert_eq!(
        loaded.relocations,
        [
            AppliedRelocation {
                source: 1,
                offset: 2,
                target: 2,
                target_base: 0x2000,
                original: 0xffff_fffe,
                relocated: 0x1ffe
            },
            AppliedRelocation {
                source: 1,
                offset: 4,
                target: 3,
                target_base: 0x3000,
                original: 0x1ffe_1234,
                relocated: 0x1ffe_4234
            },
        ]
    );
}

#[test]
fn reads_explicit_memory_flags_and_zeroes_a_bss_allocation() {
    let wire = wire(&[1011, 0, 1, 0, 0, 0xc000_0002, 0x0001_0400, 1003, 1, 1010]);
    let exe = Executable::parse(&wire).expect("extended memory flags");
    assert_eq!(
        exe.hunks()[0].memory,
        MemoryPreference::Explicit(0x0001_0400)
    );
    let loaded = exe.materialize(&[0x1000], 8).expect("load");
    assert_eq!(loaded.hunks[0].bytes, [0; 8]);
}

#[test]
fn reports_bad_structure_at_the_offending_word() {
    let original = fixture();
    for (word, replacement, kind) in [
        (0, 999, ParseErrorKind::UnsupportedTag { tag: 999 }),
        (
            6,
            4,
            ParseErrorKind::InvalidRange {
                table_size: 4,
                first: 1,
                last: 4,
            },
        ),
        (
            11,
            4,
            ParseErrorKind::ContentExceedsAllocation {
                words: 4,
                allocation_words: 3,
            },
        ),
        (14, 1009, ParseErrorKind::UnsupportedTag { tag: 1009 }),
        (16, 0, ParseErrorKind::RelocationTarget { target: 0 }),
        (17, 10, ParseErrorKind::RelocationOffset { offset: 10 }),
        (17, 1, ParseErrorKind::RelocationOffset { offset: 1 }),
        (27, 1002, ParseErrorKind::MissingEnd),
    ] {
        let mut changed = original.clone();
        changed[word * 4..word * 4 + 4].copy_from_slice(&u32::to_be_bytes(replacement));
        let error = Executable::parse(&changed).expect_err("invalid fixture");
        let expected_word = if word == 6 { 4 } else { word };
        assert_eq!((error.offset, error.kind), (expected_word * 4, kind));
    }
    let mut longer = original.clone();
    longer.push(0);
    let error = Executable::parse(&longer).expect_err("trailing bytes");
    assert_eq!(
        (error.offset, error.kind),
        (original.len(), ParseErrorKind::TrailingData { bytes: 1 })
    );
    for len in 0..original.len() {
        assert!(
            Executable::parse(&original[..len]).is_err(),
            "accepted truncated length {len}"
        );
    }
}

#[test]
fn rejects_oversized_declarations_before_materializing() {
    let short = wire(&[1011, 0, 1, 0, 0, 0x3fff_ffff, 1002, 0x3fff_ffff]);
    assert_eq!(
        Executable::parse(&short).expect_err("truncated data").kind,
        ParseErrorKind::Truncated
    );
    let big = wire(&[1011, 0, 1, 0, 0, 0x3fff_ffff, 1003, 1, 1010]);
    let exe = Executable::parse(&big).expect("BSS declaration has no payload");
    assert_eq!(
        exe.materialize(&[], 1024),
        Err(LoadError::BaseCount {
            expected: 1,
            actual: 0
        })
    );
    assert_eq!(
        exe.materialize(&[0], 1024),
        Err(LoadError::LoadLimit {
            required: 0xffff_fffc,
            limit: 1024
        })
    );
    assert_eq!(
        exe.materialize(&[0x1000], usize::MAX),
        Err(LoadError::AddressRange {
            hunk: 0,
            base: 0x1000
        })
    );
}

#[test]
#[ignore = "requires asm198x and vasmm68k_mot paths supplied by the caller"]
fn asm198x_and_vasm_produce_the_same_loadable_image() {
    use std::{env, fs, process::Command};
    let work = env::temp_dir().join(format!("format198x-hunk-reference-{}", std::process::id()));
    fs::create_dir_all(&work).expect("reference work directory");
    let source = work.join("three-hunks.asm");
    let asm = work.join("asm.hunk");
    let native = work.join("native.hunk");
    fs::write(&source, include_bytes!("three-hunks.asm")).expect("write fixture source");
    let a = Command::new(env::var_os("ASM198X_HUNK_REF").expect("ASM198X_HUNK_REF"))
        .args(["--dialect", "vasm", "--exe", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .expect("run asm198x");
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    let v = Command::new(env::var_os("VASM_HUNK_REF").expect("VASM_HUNK_REF"))
        .args(["-Fhunkexe", "-kick1hunks", "-nosym", "-o"])
        .arg(&native)
        .arg(&source)
        .output()
        .expect("run vasm");
    assert!(v.status.success(), "{}", String::from_utf8_lossy(&v.stderr));
    let first = Executable::parse(&fs::read(&asm).expect("Asm198x image")).expect("parsed Asm198x");
    let second = Executable::parse(&fs::read(&native).expect("vasm image")).expect("parsed vasm");
    assert_eq!(first, second);
    let image = first
        .materialize(&[0x1000, 0x2000, 0x3000], 256)
        .expect("loaded image");
    assert_eq!(
        image.hunks[1].bytes,
        [
            0xaa, 0xbb, 0xcc, 0xdd, 0x11, 0x22, 0x33, 0x44, 0, 0, 0x30, 0
        ]
    );
    assert_eq!(image.hunks[2].bytes, [0; 12]);
    assert_eq!(
        image
            .relocations
            .iter()
            .map(|r| r.relocated)
            .collect::<Vec<_>>(),
        [0x2004, 0x3000, 0x3000]
    );
    fs::remove_dir_all(work).expect("remove outputs");
}
