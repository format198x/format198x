//! The header's layout, against offsets written out by hand from the CPCemu
//! documentation, section 7.7.2.

use format198x_amstrad_cpc_sna::{BANK_LEN, Error, HEADER_LEN, Snapshot, Version};

/// A 64K file whose header bytes each hold their own offset, but for the
/// fields that decide how it is read.
fn numbered() -> Vec<u8> {
    let mut file: Vec<u8> = (0..=0xFF).collect();
    file[..8].copy_from_slice(b"MV - SNA");
    file[0x10] = 2;
    file[0x6B..0x6D].copy_from_slice(&[64, 0]);
    file.extend((0..BANK_LEN).map(|at| (at % 251) as u8));
    file
}

#[test]
fn each_field_is_read_from_its_offset() {
    let snapshot = Snapshot::parse(&numbered()).expect("a snapshot");
    assert_eq!(snapshot.version, Version::V2);
    let z80 = snapshot.registers;
    assert_eq!(
        [z80.af, z80.bc, z80.de, z80.hl],
        [0x1211, 0x1413, 0x1615, 0x1817]
    );
    assert_eq!((z80.r, z80.i, z80.iff), (0x19, 0x1A, [0x1B, 0x1C]));
    assert_eq!(
        [z80.ix, z80.iy, z80.sp, z80.pc],
        [0x1E1D, 0x201F, 0x2221, 0x2423]
    );
    assert_eq!(z80.im, 0x25);
    assert_eq!(
        [z80.af_alt, z80.bc_alt, z80.de_alt, z80.hl_alt],
        [0x2726, 0x2928, 0x2B2A, 0x2D2C]
    );
    let gate = snapshot.gate_array;
    assert_eq!(gate.selected_ink, 0x2E);
    assert_eq!((gate.inks[0], gate.inks[16]), (0x2F, 0x3F));
    assert_eq!((gate.configuration, gate.ram_configuration), (0x40, 0x41));
    let crtc = snapshot.crtc;
    assert_eq!(crtc.selected, 0x42);
    assert_eq!((crtc.registers[0], crtc.registers[17]), (0x43, 0x54));
    assert_eq!(snapshot.upper_rom, 0x55);
    let pio = snapshot.pio;
    assert_eq!([pio.a, pio.b, pio.c, pio.control], [0x56, 0x57, 0x58, 0x59]);
    let psg = snapshot.psg;
    assert_eq!(psg.selected, 0x5A);
    assert_eq!((psg.registers[0], psg.registers[15]), (0x5B, 0x6A));
    assert_eq!((snapshot.model, snapshot.interrupt), (0x6D, 0x6E));
    assert_eq!(snapshot.modes, [0x6F, 0x70, 0x71, 0x72, 0x73, 0x74]);
    assert_eq!(
        (snapshot.unused_start[0], snapshot.unused_end[0]),
        (8, 0x75)
    );
    assert_eq!(snapshot.ram[1], 1);
}

#[test]
fn a_file_writes_back_unchanged() {
    let mut file = numbered();
    for version in [1, 2] {
        file[0x10] = version;
        let snapshot = Snapshot::parse(&file).expect("64K");
        assert_eq!(snapshot.encode().as_deref(), Ok(&file[..]));
    }
    file[0x6B] = 128;
    file.extend(vec![0xA5; BANK_LEN]);
    let snapshot = Snapshot::parse(&file).expect("128K");
    assert_eq!(snapshot.ram.len(), 2 * BANK_LEN);
    assert_eq!(snapshot.encode().as_deref(), Ok(&file[..]));
}

#[test]
fn a_damaged_file_is_refused() {
    let good = numbered();
    let with = |at: usize, value: u8| {
        let mut file = good.clone();
        file[at] = value;
        Snapshot::parse(&file).err()
    };
    assert_eq!(with(0, b'm'), Some(Error::NotASnapshot));
    assert_eq!(with(0x10, 0), Some(Error::UnsupportedVersion(0)));
    assert_eq!(with(0x10, 3), Some(Error::UnsupportedVersion(3)));
    assert_eq!(with(0x6B, 0), Some(Error::UnsupportedSize(0)));
    assert_eq!(with(0x6C, 1), Some(Error::UnsupportedSize(320)));
    let expected = HEADER_LEN + BANK_LEN;
    assert_eq!(
        with(0x6B, 128),
        Some(Error::TooShort {
            len: expected,
            expected: expected + BANK_LEN
        })
    );
    assert_eq!(Snapshot::parse(b""), Err(Error::NotASnapshot));
    assert_eq!(
        Snapshot::parse(&good[..HEADER_LEN - 1]),
        Err(Error::TooShort {
            len: HEADER_LEN - 1,
            expected: HEADER_LEN
        })
    );
    assert_eq!(
        Snapshot::parse(&[&good[..], &[0]].concat()),
        Err(Error::TrailingData { len: 1 })
    );
}

#[test]
fn memory_of_another_size_is_not_written() {
    for len in [0, 1, BANK_LEN - 1, BANK_LEN + 1, 3 * BANK_LEN] {
        assert_eq!(
            Snapshot::new(vec![0; len]).encode(),
            Err(Error::BadRamLength { len })
        );
    }
}
