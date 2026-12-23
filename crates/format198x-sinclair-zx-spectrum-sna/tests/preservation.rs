//! What reading an SNA and writing it back preserves, for `docs/preservation.md`.

use format198x_sinclair_zx_spectrum_sna::{BANK_LEN, SNA_48K_LEN, Sna, SnaError};

const HEADER_LEN: usize = 27;
const FLAGS: usize = 19;
const PORT_7FFD: usize = SNA_48K_LEN + 2;

/// A snapshot with different bytes throughout. `paged` is the 128K bank at
/// `$C000`, or `None` for a 48K snapshot.
fn file(paged: Option<u8>) -> Vec<u8> {
    let len = match paged {
        None => SNA_48K_LEN,
        Some(2 | 5) => SNA_48K_LEN + 4 + 6 * BANK_LEN,
        Some(_) => SNA_48K_LEN + 4 + 5 * BANK_LEN,
    };
    let mut file: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    file[FLAGS] = 0x04;
    if let Some(paged) = paged {
        file[PORT_7FFD] = paged;
        // Bank 5 or 2 is stored a second time as the paged bank.
        let first = match paged {
            5 => HEADER_LEN,
            2 => HEADER_LEN + BANK_LEN,
            _ => return file,
        };
        file.copy_within(first..first + BANK_LEN, HEADER_LEN + 2 * BANK_LEN);
    }
    file
}

fn write_back(file: &[u8]) -> Result<Vec<u8>, SnaError> {
    Sna::parse(file)?.encode()
}

/// Every value of every header byte. Only the interrupt byte loses anything:
/// `encode` documents that it writes bit 2 (IFF2) and clears the rest.
#[test]
fn every_header_byte_survives_but_the_unused_interrupt_bits() {
    let mut file = file(None);
    for at in 0..HEADER_LEN {
        let original = file[at];
        for value in 0..=255 {
            file[at] = value;
            let mut expected = file.clone();
            if at == FLAGS {
                expected[at] &= 0x04;
            }
            assert!(
                write_back(&file).expect("parses") == expected,
                "byte {at} = {value:#04x}"
            );
        }
        file[at] = original;
    }
}

#[test]
fn memory_and_the_128k_fields_survive() {
    for paged in [None, Some(0), Some(2), Some(5), Some(7)] {
        let mut file = file(paged);
        assert!(write_back(&file).expect("parses") == file, "{paged:?}");
        for byte in &mut file[HEADER_LEN..SNA_48K_LEN] {
            *byte ^= 0xFF;
        }
        if paged.is_some() {
            for at in [0, 1, 3] {
                file[SNA_48K_LEN + at] ^= 0xFF; // PC and the TR-DOS byte
            }
            file[PORT_7FFD] |= 0xF8; // the paging bits that do not name a bank
            for byte in &mut file[SNA_48K_LEN + 4..] {
                *byte ^= 0xFF;
            }
        }
        assert!(
            write_back(&file).expect("parses") == file,
            "{paged:?} changed"
        );
    }
}

#[test]
fn damaged_files_are_refused() {
    let long = |paged| {
        let mut bytes = file(paged);
        bytes.push(0);
        bytes
    };
    let short = |paged| {
        let mut bytes = file(paged);
        bytes.pop();
        bytes
    };
    assert!(matches!(
        Sna::parse(&short(None)),
        Err(SnaError::TooShort { .. })
    ));
    assert!(matches!(
        Sna::parse(&long(None)),
        Err(SnaError::TruncatedExtension { .. })
    ));
    assert!(matches!(
        Sna::parse(&short(Some(0))),
        Err(SnaError::TruncatedExtension { .. })
    ));
    assert_eq!(
        Sna::parse(&long(Some(0))),
        Err(SnaError::TrailingData { len: 1 })
    );
    for paged in [2, 5] {
        let mut bytes = file(Some(paged));
        bytes[HEADER_LEN + 2 * BANK_LEN] ^= 0xFF;
        assert_eq!(
            Sna::parse(&bytes),
            Err(SnaError::DuplicateBankDiffers(paged))
        );
    }
}
