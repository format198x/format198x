#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_atari_8bit_atr::AtrImage;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// Two images agree on everything the reader exposes.
fn same(a: &AtrImage, b: &AtrImage) {
    assert_eq!(a.sector_size(), b.sector_size());
    assert_eq!(a.sector_count(), b.sector_count());
    assert_eq!(a.write_protected(), b.write_protected());
    assert_eq!(a.bad_sector(), b.bad_sector());
    assert_eq!(a.declared_paragraphs(), b.declared_paragraphs());
    // The first sectors, the last, and the two just past the end.
    let count = u32::from(a.sector_count());
    for n in (0..=count.min(300)).chain(count.saturating_sub(3)..=count + 1) {
        let n = u16::try_from(n).unwrap_or(u16::MAX);
        assert_eq!(a.sector_as_read(n), b.sector_as_read(n), "sector {n}");
    }
    assert_eq!(a.encode(), b.encode(), "encoding");
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(AtrImage::parse(rest)) {
            let bytes = image.encode();
            let again = AtrImage::parse(&bytes).expect("re-encoded ATR parses");
            same(&image, &again);
            assert_eq!(again.encode(), bytes, "encoding is stable");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let size = match args::len(&mut u, 3) {
        0 => 128,
        1 | 2 => 256,
        _ => args::num(&mut u),
    };
    let count = match args::len(&mut u, 4) {
        0 => args::num(&mut u),
        1 => args::len(&mut u, 4) as u16,
        _ => args::len(&mut u, 1500) as u16,
    };
    let Ok(mut image) = tap!(AtrImage::blank(size, count)) else {
        return;
    };
    assert_eq!((image.sector_size(), image.sector_count()), (size, count));
    let protect = args::flag(&mut u);
    image.set_write_protected(protect);
    let mut model: Vec<Option<Vec<u8>>> = (0..=count).map(|_| None).collect();
    for _ in 0..args::len(&mut u, 24) {
        let sector = match args::len(&mut u, 5) {
            0 => 0,
            1 => count.wrapping_add(1),
            2 => args::num(&mut u),
            _ => 1 + args::len(&mut u, usize::from(count).saturating_sub(1)) as u16,
        };
        let natural = image.sector_as_read(sector).map(<[u8]>::len);
        // Mostly the length the sector expects, sometimes one off.
        let want = natural.unwrap_or(128);
        let len = match args::len(&mut u, 5) {
            0 => want + 1,
            1 => want.saturating_sub(1),
            _ => want,
        };
        let bytes = args::payload(&mut u, len);
        let mut bytes = bytes;
        bytes.resize(len, 0x5A);
        let before = image.clone();
        let result = tap!(image.write_sector(sector, &bytes));
        if result.is_ok() {
            assert_eq!(
                image.sector_as_read(sector),
                Some(&bytes[..]),
                "sector {sector}"
            );
            model[usize::from(sector)] = Some(bytes);
        } else {
            assert_eq!(image, before, "a failed write changed the image");
        }
    }
    let encoded = image.encode();
    let again = AtrImage::parse(&encoded).expect("the crate's own ATR parses");
    same(&image, &again);
    assert_eq!(again.write_protected(), protect, "write-protect flag");
    assert!(again.declared_size_agrees() || image.declared_paragraphs() == u32::MAX);
    for (n, bytes) in model.iter().enumerate() {
        if let Some(bytes) = bytes {
            assert_eq!(
                again.sector_as_read(n as u16),
                Some(&bytes[..]),
                "sector {n}"
            );
        }
    }
});
