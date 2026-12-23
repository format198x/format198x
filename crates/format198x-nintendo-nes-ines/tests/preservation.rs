//! What reading an iNES or NES 2.0 file and writing it back preserves, for
//! `docs/preservation.md`.

use format198x_nintendo_nes_ines::{
    HEADER_LEN, HeaderMirroring, InesError, NewImage, TRAINER_LEN, encode, parse,
};

/// A mapper 0 file with a trainer, one bank of each ROM and trailing data.
fn file(nes_2_0: bool) -> Vec<u8> {
    let bytes = |len: usize| (0..len).map(|i| (i % 251) as u8).collect::<Vec<u8>>();
    let mut file = encode(&NewImage {
        mapper_number: 0,
        mirroring: HeaderMirroring::Horizontal,
        has_battery: false,
        nes_2_0,
        trainer: Some(&bytes(TRAINER_LEN)),
        prg_rom: &bytes(16 * 1024),
        chr_rom: &bytes(8 * 1024),
    })
    .expect("fits");
    file.extend_from_slice(b"appended title");
    file
}

/// Every value of every header byte, and one change to every byte after it.
#[test]
fn every_byte_survives_or_is_refused() {
    for nes_2_0 in [false, true] {
        let mut file = file(nes_2_0);
        for at in 0..file.len() {
            let original = file[at];
            let values = if at < HEADER_LEN {
                0..=255
            } else {
                !original..=!original
            };
            for value in values {
                file[at] = value;
                match parse(&file) {
                    Ok(image) => {
                        assert!(
                            image.to_bytes().expect("writes") == file,
                            "byte {at} = {value:#04x}"
                        );
                    }
                    Err(InesError::BadMagic) => assert!(at < 4 && value != original),
                    // A size byte can ask for more ROM than the file holds. So
                    // can byte 7, by turning iNES into NES 2.0 or back.
                    Err(
                        InesError::Truncated { .. }
                        | InesError::PrgSizeOverflow
                        | InesError::ChrSizeOverflow
                        | InesError::PrgExtentOverflow
                        | InesError::ChrExtentOverflow,
                    ) => assert!(matches!(at, 4 | 5 | 7 | 9), "byte {at} = {value:#04x}"),
                    Err(other) => panic!("byte {at} = {value:#04x}: {other}"),
                }
            }
            file[at] = original;
        }
    }
}

/// `encode` takes parts, so rebuilding a file with it drops what `NewImage`
/// has no field for. `to_bytes` is the lossless route.
#[test]
fn rebuilding_with_encode_drops_what_it_has_no_field_for() {
    let mut original = file(false);
    original[7] |= 0x01; // VS System
    original[8] = 2; // PRG RAM banks
    original[9] = 1; // PAL
    let image = parse(&original).expect("parses");
    let rebuilt = encode(&NewImage {
        mapper_number: image.header.mapper_number,
        mirroring: image.header.mirroring,
        has_battery: image.header.has_battery,
        nes_2_0: image.header.is_nes_2_0,
        trainer: image.trainer,
        prg_rom: image.prg_rom,
        chr_rom: image.chr_rom,
    })
    .expect("fits");

    let kept = original.len() - image.trailing.len();
    assert_eq!(rebuilt.len(), kept, "the appended title is gone");
    let changed: Vec<usize> = (0..kept).filter(|&i| rebuilt[i] != original[i]).collect();
    assert_eq!(changed, [7, 8, 9]);
}

#[test]
#[ignore = "DEFECT #241: the text adds 64 to the mapper number"]
fn text_in_an_old_header_is_not_read_as_a_mapper_number() {
    let mut file = file(false);
    file[7..16].copy_from_slice(b"DiskDude!");
    assert_eq!(parse(&file).expect("parses").header.mapper_number, 0);
}
