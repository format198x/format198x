#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_acorn_adfs as adfs;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        // `padded` on arbitrary bytes, then the reader on the padded image.
        if let Ok(format) = tap!(adfs::detect(rest)) {
            let padded = adfs::padded(rest, format);
            assert_eq!(padded.len(), format.image_len().max(rest.len()));
            assert_eq!(&padded[..rest.len()], rest);
            if let Ok(dir) = tap!(adfs::root_directory(rest)) {
                assert_eq!(adfs::root_directory(&padded), Ok(dir));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let format = adfs::Format::ALL[args::len(&mut u, 2)];
    let title = args::name_from(&mut u, 30, args::PRINTABLE);
    let image = adfs::blank(format, &title);
    assert_eq!(image.len(), format.image_len());
    assert_eq!(adfs::detect(&image), Ok(format), "format of a blank disc");
    let dir = adfs::root_directory(&image).expect("the crate's own blank disc reads");
    assert_eq!(dir.name, "$");
    assert!(dir.entries.is_empty());
    // Documented (`text` in lib.rs: "up to the first control character or space"): the reader stops a title at the first control character or space, and a character outside
    // 7-bit ASCII is cut or masked, so only the plain-ASCII prefix up to a space comes back.
    let stored: Vec<u8> = title.bytes().take(19).collect();
    let expected: String = stored
        .iter()
        .map(|b| b & 0x7F)
        .take_while(|&b| b > b' ')
        .map(char::from)
        .collect();
    assert_eq!(dir.title, expected, "title of a blank disc");
    assert_eq!(adfs::padded(&image, format), image);
    let trimmed = &image[..image.len().min(5 * 256 + 1280)];
    assert_eq!(
        adfs::root_directory(&adfs::padded(trimmed, format)),
        Ok(dir)
    );
});
