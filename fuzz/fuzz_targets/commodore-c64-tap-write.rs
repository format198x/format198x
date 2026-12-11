#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_c64_tap as tap;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(tap::parse_tap(rest)) {
            let bytes =
                tap::encode_tap(&image).expect("a parsed TAP has pulses the writer accepts");
            let again = tap::parse_tap(&bytes).expect("re-encoded TAP parses");
            // Documented (encode_tap: "the inverse of parse_tap for the pulse stream"): every
            // pulse, including an extended one that is not a multiple of eight cycles, is written
            // exactly, in the version the image names.
            assert_eq!(again.pulses, image.pulses);
            assert_eq!((again.system, again.video), (image.system, image.video));
            assert_eq!(again.version, image.version, "the writer keeps the version");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut pulses = Vec::new();
    for _ in 0..args::len(&mut u, 200) {
        pulses.push(match args::len(&mut u, 9) {
            0 => 0,
            1 => args::len(&mut u, 16) as u32,
            2 => 0x00FF_FFFF + args::len(&mut u, 3) as u32,
            3 => args::num(&mut u),
            4 => 2040 + args::len(&mut u, 16) as u32,
            _ => args::len(&mut u, 2100) as u32,
        });
    }
    let image = tap::TapImage {
        // Versions 0 and 1 are the two the reader accepts; 2 and the rest must be refused.
        version: match args::len(&mut u, 5) {
            0 | 1 => 0,
            2 | 3 => 1,
            4 => 2,
            _ => args::num(&mut u),
        },
        system: match args::len(&mut u, 7) {
            0 => tap::TapSystem::C64,
            1 => tap::TapSystem::Vic20,
            2 => tap::TapSystem::C16,
            3 => tap::TapSystem::Pet,
            4 => tap::TapSystem::Cbm500,
            5 => tap::TapSystem::Cbm600,
            // `Unknown(b)` for b in 0..=5 is not canonical: the reader gives the named variant, so
            // only bytes the named variants do not use are generated.
            _ => tap::TapSystem::Unknown(6 + args::len(&mut u, 249) as u8),
        },
        video: match args::len(&mut u, 4) {
            0 => tap::TapVideo::Pal,
            1 => tap::TapVideo::Ntsc,
            2 => tap::TapVideo::NtscOld,
            _ => tap::TapVideo::Unknown(4 + args::len(&mut u, 251) as u8),
        },
        pulses,
    };
    // Version 0 and 1 are the only versions the reader accepts. Both carry a pulse of 1 to
    // 2^24 - 1 cycles, but version 0 holds only a multiple of 8 from 8 to 2040, or 2048 (a zero
    // byte). The writer must refuse anything else, reporting the first pulse it cannot hold.
    let expected = if !matches!(image.version, 0 | 1) {
        Some(tap::TapEncodeError::UnsupportedVersion {
            version: image.version,
        })
    } else {
        image
            .pulses
            .iter()
            .enumerate()
            .find_map(|(index, &cycles)| {
                if cycles == 0 {
                    Some(tap::TapEncodeError::ZeroPulse { index })
                } else if cycles > 0x00FF_FFFF {
                    Some(tap::TapEncodeError::PulseTooLong { index, cycles })
                } else if image.version == 0
                    && cycles != 2048
                    && !(cycles % 8 == 0 && cycles <= 2040)
                {
                    Some(tap::TapEncodeError::PulseNeedsVersion1 { index, cycles })
                } else {
                    None
                }
            })
    };
    let bytes = match (tap::encode_tap(&image), expected) {
        (Ok(bytes), None) => bytes,
        (Err(error), Some(expected)) => {
            assert_eq!(error, expected);
            return;
        }
        (Ok(_), Some(expected)) => panic!("the writer accepted what it must refuse: {expected}"),
        (Err(error), None) => panic!("a writable pulse stream was refused: {error}"),
    };
    let back = tap::parse_tap(&bytes).expect("the crate's own TAP parses");
    assert_eq!(
        back.version, image.version,
        "the version is written as given"
    );
    assert_eq!(back.pulses, image.pulses, "pulses are written exactly");
    // Normalisation of unknown system and video bytes is the identity.
    assert_eq!((back.system, back.video), (image.system, image.video));
});
