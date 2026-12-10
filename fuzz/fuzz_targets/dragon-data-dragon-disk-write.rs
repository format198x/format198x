#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_dragon_data_dragon_disk as disk;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(disk::parse_vdk(rest)) {
            probe!(image.contains_directory_entry(b"A", b"B"));
            let bytes = image
                .to_vdk_bytes()
                .expect("a parsed VDK has the geometry VDK carries");
            assert_eq!(
                disk::parse_vdk(&bytes).as_ref(),
                Ok(&image),
                "VDK did not survive re-serialising"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // Geometry that the VDK header can hold (40x1x18x256 and its relatives), and some it cannot.
    let standard = args::len(&mut u, 3) != 0;
    let (tracks, sides, spt, size): (u8, u8, u8, u16) = if standard {
        (
            args::len(&mut u, 82) as u8,
            1 + args::len(&mut u, 1) as u8,
            18,
            256,
        )
    } else {
        (
            args::len(&mut u, 6) as u8,
            args::len(&mut u, 2) as u8,
            args::len(&mut u, 20) as u8,
            [0u16, 1, 100, 128, 236, 237, 256, 512][args::len(&mut u, 7)],
        )
    };
    let expected = usize::from(tracks) * usize::from(sides) * usize::from(spt) * usize::from(size);
    let len = match args::len(&mut u, 9) {
        0 => expected + 1,
        _ => expected,
    };
    if len > 400_000 {
        return;
    }
    let bytes = args::exact(&mut u, len);
    let Ok(mut image) = tap!(disk::DragonDiskImage::from_parts(
        tracks,
        sides,
        spt,
        size,
        bytes.clone()
    )) else {
        assert_ne!(len, expected);
        return;
    };
    assert_eq!(image.data(), &bytes[..]);
    // Sector access, in and out of range.
    for _ in 0..4 {
        let (t, s, n) = (
            args::num::<u8>(&mut u),
            args::num::<u8>(&mut u),
            args::num::<u8>(&mut u),
        );
        let (t, s, n) = (
            t % tracks.max(1).saturating_add(1),
            s % 3,
            n % spt.saturating_add(2).max(1),
        );
        let found = image.sector(t, s, n).map(<[u8]>::to_vec);
        assert_eq!(
            found.is_some(),
            t < tracks && s < sides && n >= 1 && n <= spt
        );
        if let (Some(found), Some(slot)) = (found, image.sector_mut(t, s, n)) {
            assert_eq!(&found[..], &slot[..]);
            slot.fill(0xE5);
        }
    }
    probe!(image.contains_directory_entry(b"GAME", b"BIN"));
    probe!(image.contains_directory_entry(b"TOOLONGNAME", b"BIN"));
    let vdk = image.to_vdk_bytes();
    if (spt, size) == (18, 256) {
        let vdk = vdk.expect("18 sectors of 256 bytes is writable");
        let back = disk::parse_vdk(&vdk).expect("the crate's own VDK parses");
        assert_eq!(back, image);
    } else {
        // VDK carries only 18 sectors of 256 bytes, so any other geometry must be refused.
        assert!(
            matches!(
                vdk,
                Err(disk::DragonDiskWriteError::UnsupportedGeometry { .. })
            ),
            "a geometry VDK cannot carry was written"
        );
    }
});
