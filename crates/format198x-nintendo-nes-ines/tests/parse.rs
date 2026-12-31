//! The layout as the header describes it.

use format198x_nintendo_nes_ines::{
    ConsoleType, HEADER_LEN, HeaderMirroring, InesError, Nes2Header, Timing, parse,
};

fn header(prg: u8, chr: u8, flags6: u8, flags7: u8) -> Vec<u8> {
    let mut data = vec![0u8; 16];
    data[0..4].copy_from_slice(b"NES\x1a");
    data[4] = prg;
    data[5] = chr;
    data[6] = flags6;
    data[7] = flags7;
    data
}

#[test]
fn an_ines_file_locates_its_roms() {
    let mut data = header(1, 1, 0x13, 0x40);
    data.extend(std::iter::repeat_n(0xAA, 16 * 1024));
    data.extend(std::iter::repeat_n(0xBB, 8 * 1024));
    let image = parse(&data).expect("valid file");
    assert_eq!(image.header.mapper_number, 0x41);
    assert_eq!(image.header.mirroring, HeaderMirroring::Vertical);
    assert!(image.header.has_battery);
    assert!(!image.header.is_nes_2_0);
    assert_eq!(image.trainer, None);
    assert!(image.prg_rom.len() == 16 * 1024 && image.prg_rom.iter().all(|&b| b == 0xAA));
    assert!(image.chr_rom.len() == 8 * 1024 && image.chr_rom.iter().all(|&b| b == 0xBB));
}

#[test]
fn a_trainer_sits_between_header_and_prg() {
    let mut data = header(1, 0, 0x04, 0);
    data.extend(std::iter::repeat_n(0x11, 512));
    data.extend(std::iter::repeat_n(0x22, 16 * 1024));
    let image = parse(&data).expect("valid file");
    assert_eq!(image.trainer, Some(&[0x11; 512][..]));
    assert_eq!(image.prg_rom[0], 0x22);
    assert!(image.chr_rom.is_empty());
    assert_eq!(image.header.mirroring, HeaderMirroring::Horizontal);
}

#[test]
fn four_screen_overrides_the_mirroring_bit() {
    let mut data = header(1, 0, 0x09, 0);
    data.extend(vec![0; 16 * 1024]);
    let image = parse(&data).expect("valid file");
    assert_eq!(image.header.mirroring, HeaderMirroring::FourScreen);
}

#[test]
fn nes2_widens_the_mapper_and_sizes() {
    // Mapper $123, PRG 0x101 banks would be huge, so use the exponent form
    // instead: E = 2, M = 1 is 2^2 * 3 = 12 bytes.
    let mut data = header(0b0000_1001, 0, 0x30, 0x28);
    data[8] = 0x01;
    data[9] = 0x0F;
    data.extend(vec![0x5A; 12]);
    let image = parse(&data).expect("valid file");
    assert!(image.header.is_nes_2_0);
    assert_eq!(image.header.mapper_number, 0x123);
    assert_eq!(image.prg_rom.len(), 12);
}

#[test]
fn malformed_files_are_rejected() {
    assert_eq!(parse(&[0; 15]), Err(InesError::TooShort));
    assert_eq!(parse(&[0; 16]), Err(InesError::BadMagic));
    assert_eq!(
        parse(&header(1, 0, 0, 0)),
        Err(InesError::Truncated {
            expected: 16 + 16 * 1024,
            actual: 16
        })
    );
    let mut huge = header(0xFC, 0, 0, 0x08);
    huge[9] = 0x0F; // 2^63 * 1
    let error = parse(&huge).expect_err("too large");
    assert!(matches!(
        error,
        InesError::PrgSizeOverflow | InesError::ChrExtentOverflow | InesError::Truncated { .. }
    ));
    let mut huge_chr = header(0, 0xFC, 0, 0x08);
    huge_chr[9] = 0xF0;
    assert!(parse(&huge_chr).is_err());
    let mut overflow = header(0, 0x00, 0, 0x08);
    overflow[4] = 0xFF;
    overflow[9] = 0x0F; // 2^63 * 7 overflows
    assert_eq!(parse(&overflow), Err(InesError::PrgSizeOverflow));
    for error in [
        InesError::TooShort,
        InesError::BadMagic,
        InesError::PrgSizeOverflow,
        InesError::ChrSizeOverflow,
        InesError::PrgExtentOverflow,
        InesError::ChrExtentOverflow,
    ] {
        assert!(!error.to_string().is_empty());
    }
}

/// Bytes 7 to 15 of a header whose low mapper bits are 1, and the mapper number
/// it should give.
#[test]
fn text_in_an_old_header_is_not_read_as_a_mapper_number() {
    for (tail, mapper, why) in [
        (*b"DiskDude!", 0x01, "the usual text"),
        ([0x40, 0, 0, 0, 0, 0, 0, 0, 0], 0x41, "a clean iNES header"),
        (
            [0x40, 1, 1, 0, 0, 0, 0, 0, 0],
            0x41,
            "iNES RAM and PAL bytes",
        ),
        ([0x44, 0, 0, 0, 0, 0, 0, 0, 0], 0x01, "byte 7 marks it old"),
        ([0x40, 0, 0, 0, 0, 1, 0, 0, 0], 0x01, "byte 12 set"),
        ([0x40, 0, 0, 0, 0, 0, 0, 0, 1], 0x01, "byte 15 set"),
        (
            [0x48, 0, 0, 0, 0, 1, 0, 0, 1],
            0x41,
            "NES 2.0 uses 12 to 15",
        ),
    ] {
        let mut file = header(1, 0, 0x10, 0);
        file[7..16].copy_from_slice(&tail);
        file.resize(HEADER_LEN + 16 * 1024, 0);
        let image = parse(&file).expect("parses");
        assert_eq!(image.header.mapper_number, mapper, "{why}");
        assert!(image.to_bytes().expect("writes") == file, "{why}");
    }
}

/// The NES 2.0 fields of a file with these bytes 7 to 15 and no ROM.
fn nes2(tail: [u8; 9]) -> Option<Nes2Header> {
    let mut data = header(0, 0, 0, 0);
    data[7..].copy_from_slice(&tail);
    parse(&data).expect("valid file").nes2()
}

#[test]
fn nes2_fields_come_from_their_own_bits() {
    // Every nibble differs from its neighbour, so a swap shows.
    let fields = nes2([0x08, 0x5A, 0x00, 0x97, 0x31, 0x01, 0x00, 0x02, 0x2A]).expect("NES 2.0");
    assert_eq!(fields.submapper, 5);
    assert_eq!(fields.prg_ram, 8 * 1024);
    assert_eq!(fields.prg_nvram, 32 * 1024);
    assert_eq!(fields.chr_ram, 128);
    assert_eq!(fields.chr_nvram, 512);
    assert_eq!(fields.timing, Timing::Pal);
    assert_eq!(fields.console, ConsoleType::Nes);
    assert_eq!(fields.misc_roms, 2);
    assert_eq!(fields.expansion_device, 0x2A);
}

#[test]
fn a_zero_ram_size_means_none_and_fifteen_is_two_megabytes() {
    let fields = nes2([0x08, 0, 0, 0xF0, 0x0F, 0, 0, 0, 0]).expect("NES 2.0");
    assert_eq!((fields.prg_ram, fields.prg_nvram), (0, 2 << 20));
    assert_eq!((fields.chr_ram, fields.chr_nvram), (2 << 20, 0));
}

#[test]
fn unused_bits_do_not_change_the_nes2_fields() {
    let plain = nes2([0x08, 0, 0, 0, 0, 0x03, 0, 0x01, 0x05]);
    let noisy = nes2([0x08, 0, 0, 0, 0, 0xFF, 0, 0xFD, 0xC5]);
    assert_eq!(plain.expect("NES 2.0").timing, Timing::Dendy);
    assert_eq!(plain, noisy);
}

#[test]
fn every_timing_and_console_is_told_apart() {
    for (byte, timing) in [
        (0, Timing::Ntsc),
        (1, Timing::Pal),
        (2, Timing::MultiRegion),
        (3, Timing::Dendy),
    ] {
        let fields = nes2([0x08, 0, 0, 0, 0, byte, 0, 0, 0]).expect("NES 2.0");
        assert_eq!(fields.timing, timing);
    }
    for (flags7, console) in [
        (0x08, ConsoleType::Nes),
        (
            0x09,
            ConsoleType::VsSystem {
                ppu: 0x4,
                hardware: 0x2,
            },
        ),
        (0x0A, ConsoleType::PlayChoice10),
        (0x0B, ConsoleType::Extended(0x4)),
    ] {
        let fields = nes2([flags7, 0, 0, 0, 0, 0, 0x24, 0, 0]).expect("NES 2.0");
        assert_eq!(fields.console, console);
    }
}

#[test]
fn an_ines_file_has_no_nes2_fields() {
    // iNES, and an old header with text over it.
    assert_eq!(nes2([0x00, 0x11, 0x01, 0, 0, 0, 0, 0, 0]), None);
    assert_eq!(nes2(*b"DiskDude!"), None);
}
