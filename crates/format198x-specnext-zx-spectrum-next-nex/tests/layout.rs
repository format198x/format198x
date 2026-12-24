//! The header's layout, against offsets written out by hand from `.nexload`
//! v18's source and the SpecNext Wiki's two pages on the format.

use format198x_specnext_zx_spectrum_next_nex::{
    BANK_LEN, COPPER_LEN, Checksum, DOUBLE_LEN, Error, Extended, HEADER_LEN, LARGE_LEN, LAYER2_LEN,
    LargeScreen, Nex, PALETTE_LEN, Screens, ULA_LEN, Version, bank_order, checksum,
};

/// A header whose plain fields each hold their own offset.
fn numbered(version: &[u8; 4]) -> Vec<u8> {
    let mut file = vec![0; HEADER_LEN];
    file[..4].copy_from_slice(b"Next");
    file[4..8].copy_from_slice(version);
    for at in [8, 11, 12, 13, 14, 15, 16, 17].into_iter().chain(130..143) {
        file[at] = at as u8;
    }
    if version == b"V1.3" {
        file[144..148].copy_from_slice(&512u32.to_le_bytes());
        for at in (148..152).chain(154..159) {
            file[at] = at as u8;
        }
    }
    file
}

#[test]
fn each_field_is_read_from_its_offset() {
    let nex = Nex::parse(&numbered(b"V1.3")).expect("a header alone");
    assert_eq!(nex.version, Version::V1_3);
    assert_eq!((nex.ram_required, nex.border), (8, 11));
    assert_eq!((nex.sp, nex.pc, nex.extra_files), (0x0D0C, 0x0F0E, 0x1110));
    assert_eq!((nex.loading_bar, nex.loading_bar_colour), (130, 131));
    assert_eq!((nex.bank_delay, nex.start_delay), (132, 133));
    assert_eq!(nex.preserve_next_registers, 134);
    assert_eq!(nex.core, [135, 136, 137]);
    assert_eq!((nex.hires_colour, nex.entry_bank), (138, 139));
    assert_eq!(nex.file_handle, 0x8D8C);
    assert_eq!(nex.preserve_expansion_bus, 142);
    let extended = nex.extended;
    assert_eq!(
        (extended.command_line, extended.command_line_len),
        (0x9594, 0x9796)
    );
    assert_eq!(extended.tilemap, [154, 155, 156, 157]);
    assert_eq!(extended.loading_bar_y, 158);
}

#[test]
fn a_header_writes_back_unchanged() {
    for version in [b"V1.0", b"V1.1", b"V1.2", b"V1.3"] {
        let file = numbered(version);
        let nex = Nex::parse(&file).expect("a header alone");
        assert_eq!(nex.encode().as_deref(), Ok(&file[..]));
    }
}

#[test]
fn banks_are_stored_from_5() {
    let order: Vec<u8> = bank_order().collect();
    assert_eq!(order[..8], [5, 2, 0, 1, 3, 4, 6, 7]);
    assert_eq!((order.len(), order[111]), (112, 111));

    let mut nex = Nex::default();
    for bank in [0, 2, 5, 111] {
        nex.banks.insert(bank, vec![bank; BANK_LEN]);
    }
    nex.trailing = vec![0xEE; 3];
    let file = nex.encode().expect("four banks");
    assert_eq!(file[9], 4);
    let listed: Vec<usize> = (18..130).filter(|&at| file[at] != 0).collect();
    assert_eq!(listed, [18, 20, 23, 129]);
    let firsts = [0, 1, 2, 3, 4].map(|at| file[HEADER_LEN + at * BANK_LEN]);
    assert_eq!(firsts, [5, 2, 0, 111, 0xEE]);
    assert_eq!(Nex::parse(&file), Ok(nex));
}

#[test]
fn each_screen_has_its_flag_and_length() {
    let some = |len| Some(vec![0x5A; len]);
    let none = Screens::default;
    for (flags, len, screens) in [
        (
            1,
            LAYER2_LEN,
            Screens {
                layer2: some(LAYER2_LEN),
                ..none()
            },
        ),
        (
            2,
            ULA_LEN,
            Screens {
                ula: some(ULA_LEN),
                ..none()
            },
        ),
        (
            4,
            DOUBLE_LEN,
            Screens {
                lores: some(DOUBLE_LEN),
                ..none()
            },
        ),
        (
            8,
            DOUBLE_LEN,
            Screens {
                hires: some(DOUBLE_LEN),
                ..none()
            },
        ),
        (
            16,
            DOUBLE_LEN,
            Screens {
                hicolour: some(DOUBLE_LEN),
                ..none()
            },
        ),
    ] {
        let mut nex = Nex {
            screens,
            ..Nex::default()
        };
        let with_palette = matches!(flags, 1 | 4);
        if with_palette {
            assert_eq!(nex.encode(), Err(Error::Palette));
            nex.palette = some(PALETTE_LEN);
        }
        let file = nex.encode().expect("a screen");
        assert_eq!(file[10], flags);
        let palette = if with_palette { PALETTE_LEN } else { 0 };
        assert_eq!(file.len(), HEADER_LEN + palette + len);
        assert_eq!(Nex::parse(&file).as_ref(), Ok(&nex));

        nex.palette = None;
        nex.no_palette = true;
        let file = nex.encode().expect("a screen without a palette");
        assert_eq!((file[10], file.len()), (flags | 128, HEADER_LEN + len));
        assert_eq!(Nex::parse(&file), Ok(nex));
    }
}

#[test]
fn v1_3_has_larger_screens_and_copper_code() {
    for (number, len, screen) in [
        (1, LARGE_LEN, LargeScreen::Layer2x320(vec![1; LARGE_LEN])),
        (2, LARGE_LEN, LargeScreen::Layer2x640(vec![2; LARGE_LEN])),
        (3, 0, LargeScreen::Tilemap),
    ] {
        let mut nex = Nex {
            version: Version::V1_3,
            palette: Some(vec![3; PALETTE_LEN]),
            extended: Extended {
                screen: Some(screen),
                copper: Some(vec![4; COPPER_LEN]),
                ..Extended::default()
            },
            ..Nex::default()
        };
        nex.banks.insert(5, vec![5; BANK_LEN]);
        let file = nex.encode().expect("a V1.3 screen");
        assert_eq!((file[10], file[152], file[153]), (64, number, 1));
        let start = HEADER_LEN + PALETTE_LEN + len + COPPER_LEN;
        assert_eq!(file[144..148], (start as u32).to_le_bytes());
        assert_eq!((file[start - 1], file[start]), (4, 5));
        assert_eq!(Nex::parse(&file).as_ref(), Ok(&nex));

        nex.version = Version::V1_2;
        assert_eq!(nex.encode(), Err(Error::NeedsV1_3));
    }
}

#[test]
fn a_checksum_covers_the_whole_file() {
    let mut nex = Nex {
        version: Version::V1_3,
        trailing: b"more".to_vec(),
        ..Nex::default()
    };
    nex.extended.checksum = Checksum::Correct;
    let file = nex.encode().expect("a checksum");
    assert_eq!(file[143], 1);
    assert_eq!(Nex::parse(&file), Ok(nex));
    for at in [11, 508, HEADER_LEN + 3] {
        let mut changed = file.clone();
        changed[at] ^= 1;
        let nex = Nex::parse(&changed).expect("a wrong checksum is kept");
        let stored = u32::from_le_bytes([changed[508], changed[509], changed[510], changed[511]]);
        assert_eq!(nex.extended.checksum, Checksum::Other(stored));
        assert_ne!(checksum(&changed), Some(stored));
        assert_eq!(nex.encode(), Ok(changed));
    }
}

/// Programs in the Next's own distribution and with the CSpect emulator have
/// these, and the loader runs them.
#[test]
fn a_wrong_count_and_other_flags_are_kept() {
    let mut nex = Nex {
        version: Version::V1_0,
        bank_count: Some(5),
        bank_flag: 255,
        ..Nex::default()
    };
    nex.banks.insert(3, vec![3; BANK_LEN]);
    let file = nex.encode().expect("one bank");
    assert_eq!((file[9], file[21]), (5, 255));
    assert_eq!(Nex::parse(&file).as_ref(), Ok(&nex));
    let mut mixed = file;
    mixed[22] = 1;
    let flag = Error::BadFlag {
        offset: 22,
        value: 1,
    };
    assert_eq!(Nex::parse(&mixed), Err(flag));
    nex.bank_flag = 0;
    assert_eq!(nex.encode(), Err(Error::BankFlag));
}

#[test]
fn a_header_that_disagrees_is_refused() {
    let with = |version, at: usize, value| {
        let mut file = numbered(version);
        file[at] = value;
        Nex::parse(&file)
    };
    assert_eq!(Nex::parse(b"Nex"), Err(Error::NotNex));
    let short = Error::TooShort {
        len: 8,
        expected: HEADER_LEN,
    };
    assert_eq!(Nex::parse(b"NextV1.2"), Err(short));
    let version = Error::UnsupportedVersion(*b"V1.4");
    assert_eq!(with(b"V1.2", 7, b'4'), Err(version));
    let bank = Error::TooShort {
        len: HEADER_LEN,
        expected: HEADER_LEN + BANK_LEN,
    };
    assert_eq!(with(b"V1.2", 18, 1), Err(bank));
    let flag = Error::BadFlag {
        offset: 143,
        value: 2,
    };
    assert_eq!(with(b"V1.3", 143, 2), Err(flag));
    let screen = |flags, large| Err(Error::UnsupportedScreen { flags, large });
    assert_eq!(with(b"V1.2", 10, 32), screen(32, 0));
    assert_eq!(with(b"V1.3", 10, 64), screen(64, 0));
    assert_eq!(with(b"V1.3", 152, 1), screen(0, 1));
    let unused = |offset| Err(Error::Unused { offset });
    assert_eq!(with(b"V1.2", 143, 1), unused(143));
    assert_eq!(with(b"V1.3", 159, 1), unused(159));
    assert_eq!(with(b"V1.3", 508, 1), unused(508));
    let offset = Error::BanksOffset {
        offset: 513,
        expected: 512,
    };
    assert_eq!(with(b"V1.3", 144, 1), Err(offset));
}

#[test]
fn blocks_of_the_wrong_size_are_refused() {
    let mut nex = Nex::default();
    nex.banks.insert(112, vec![0; BANK_LEN]);
    assert_eq!(nex.encode(), Err(Error::BankNumber(112)));
    nex.banks.clear();
    nex.banks.insert(1, vec![0; 3]);
    let bank = Error::BadLength {
        block: "bank",
        len: 3,
        expected: BANK_LEN,
    };
    assert_eq!(nex.encode(), Err(bank));
}
