#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_amiga_ilbm as ilbm;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(planar) = tap!(ilbm::decode_planar(rest)) {
            probe!((
                planar.row_bytes(),
                planar.plane_len(),
                planar.plane(0).map(<[u8]>::len)
            ));
            let chunky = planar.to_ilbm();
            for mode in [ilbm::Compression::None, ilbm::Compression::ByteRun1] {
                match tap!(ilbm::encode(&chunky, mode)) {
                    Ok(bytes) => {
                        let back = ilbm::decode(&bytes).expect("re-encoded ILBM decodes");
                        assert_eq!(
                            back, chunky,
                            "chunky image did not survive re-encoding ({mode:?})"
                        );
                    }
                    // Decoding accepts a CMAP and pixel values that encode may refuse; nothing to
                    // assert on the Err beyond not panicking.
                    Err(_) => {}
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let width: u16 = if args::len(&mut u, 20) == 0 {
        args::num(&mut u)
    } else {
        1 + args::len(&mut u, 70) as u16
    };
    let height: u16 = if args::len(&mut u, 20) == 0 {
        args::num(&mut u)
    } else {
        1 + args::len(&mut u, 20) as u16
    };
    let n_planes = args::len(&mut u, 10) as u8;
    let count = usize::from(width) * usize::from(height);
    let count = if count > 20_000 { 20_000 } else { count };
    let wrong = args::len(&mut u, 12) == 0;
    let mut pixels = args::payload(&mut u, count);
    pixels.resize(count, 0);
    if args::len(&mut u, 3) != 0 && (1..=8).contains(&n_planes) {
        let mask = (0xFFu16 >> (8 - n_planes)) as u8;
        pixels.iter_mut().for_each(|p| *p &= mask);
    }
    if wrong {
        pixels.pop();
    }
    let palette_len = [0usize, 2, 16, 32, 256, 257][args::len(&mut u, 5)];
    let palette: Vec<[u8; 3]> = (0..palette_len).map(|_| args::array(&mut u)).collect();
    let image = ilbm::Ilbm {
        width,
        height,
        n_planes,
        palette,
        pixels,
        camg: args::num(&mut u),
        x_aspect: args::num(&mut u),
        y_aspect: args::num(&mut u),
    };
    for mode in [ilbm::Compression::None, ilbm::Compression::ByteRun1] {
        let result = tap!(ilbm::encode(&image, mode));
        let Ok(bytes) = result else { continue };
        // Only a whole image of the declared size is accepted.
        if usize::from(width) * usize::from(height) != image.pixels.len() {
            // A large image has been cut to 20,000 pixels above, so this only fires for `wrong`.
            panic!("encode accepted a pixel buffer that is not width x height");
        }
        match ilbm::decode(&bytes) {
            Ok(back) => assert_eq!(back, image, "image reads back ({mode:?})"),
            Err(e) => panic!("the crate wrote an ILBM its own reader rejects: {e}"),
        }
        let planar = ilbm::decode_planar(&bytes).expect("planar decode");
        assert_eq!(planar.to_ilbm(), image);
    }
});
