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
            let bytes = tap::encode_tap(&image);
            let again = tap::parse_tap(&bytes).expect("re-encoded TAP parses");
            // Documented (encode_tap: "the inverse of parse_tap for the pulse stream"): it stores a pulse of 8 to 2047 cycles in units of eight, so an extended
            // pulse in that range read from the file loses its low three bits. Its doc calls it
            // the inverse of `parse_tap` for the pulse stream, which holds up to that rounding.
            let rounded: Vec<u32> = image
                .pulses
                .iter()
                .map(|&p| if (8..2048).contains(&p) { p / 8 * 8 } else { p })
                .collect();
            assert_eq!(again.pulses, rounded);
            assert_eq!((again.system, again.video), (image.system, image.video));
            assert_eq!(again.version, 1, "the writer emits version 1");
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
        version: args::num(&mut u),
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
    let bytes = tap::encode_tap(&image);
    // Finding (#189): `encode_tap` is documented as the inverse of `parse_tap` for the pulse stream, but
    // it has no error path. A pulse of 0 is written as an extended pulse of zero, which
    // `parse_tap` rejects (ZeroExtendedPulse), and one of 2^24 cycles or more is cut to its low
    // 24 bits. Such streams only get the no-panic check.
    if image.pulses.iter().any(|&p| p == 0 || p > 0x00FF_FFFF) {
        probe!(tap::parse_tap(&bytes));
        return;
    }
    let back = tap::parse_tap(&bytes).expect("the crate's own TAP parses");
    assert_eq!(back.version, 1);
    assert_eq!(back.pulses.len(), image.pulses.len(), "pulse count");
    for (back, &sent) in back.pulses.iter().zip(&image.pulses) {
        // A pulse of 8 to 2047 cycles is stored in units of eight, rounding down; anything
        // else is stored exactly in 24 bits.
        let expected = if (8..2048).contains(&sent) {
            sent / 8 * 8
        } else {
            sent
        };
        assert_eq!(*back, expected, "pulse of {sent} cycles");
    }
    // Normalisation of unknown system and video bytes is the identity.
    assert_eq!((back.system, back.video), (image.system, image.video));
});
