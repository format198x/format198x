#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_mdr as mdr;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(mdr::MdrImage::parse(rest)) {
            let bytes = image.to_bytes();
            assert_eq!(bytes.len(), image.sector_count() * mdr::SECTOR_LEN + 1);
            assert_eq!(mdr::MdrImage::parse(&bytes), Ok(image));
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let sectors = match args::len(&mut u, 4) {
        0 => args::num::<usize>(&mut u),
        1 => args::len(&mut u, 12),
        _ => args::len(&mut u, 300),
    };
    let mut image = mdr::MdrImage::blank(sectors);
    // Documented: a blank cartridge holds 10 to 254 sectors.
    assert_eq!(
        image.sector_count(),
        sectors.clamp(mdr::MIN_SECTORS, mdr::MAX_SECTORS)
    );
    assert!(image.data().iter().all(|&b| b == 0xFF));
    // Format some sector headers, with the checksum the ROM computes.
    let mut named = std::collections::BTreeMap::new();
    for _ in 0..args::len(&mut u, 6) {
        let index = args::len(&mut u, image.sector_count() + 2);
        let flag: u8 = args::num(&mut u);
        let number: u8 = args::num(&mut u);
        let mut name = [0u8; 10];
        let fill = args::payload(&mut u, 10);
        name[..fill.len()].copy_from_slice(&fill);
        if index >= image.sector_count() {
            assert!(image.sector(index).is_none());
            assert!(image.sector_header(index).is_none());
            continue;
        }
        let start = index * mdr::SECTOR_LEN;
        let header = &mut image.data_mut()[start..start + mdr::SECTOR_LEN];
        header[0] = flag;
        header[1] = number;
        header[4..14].copy_from_slice(&name);
        header[14] = mdr::checksum(&header[..14]);
        named.insert(index, (flag, number, name));
    }
    let protect = args::flag(&mut u);
    image.write_protected = protect;
    let bytes = image.to_bytes();
    let again = mdr::MdrImage::parse(&bytes).expect("the crate's own MDR parses");
    assert_eq!(again, image);
    assert_eq!(again.write_protected, protect, "write-protect flag");
    for (index, (flag, number, name)) in named {
        let header = again.sector_header(index).expect("sector exists");
        assert_eq!(
            (header.flag, header.number, header.name),
            (flag, number, name)
        );
        assert!(header.checksum_ok, "header checksum");
    }
    // The checksum function itself must accept any length.
    probe!(mdr::checksum(&args::payload(&mut u, 600)));
});
