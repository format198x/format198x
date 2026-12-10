#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx80_o as zx;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if let Ok(image) = tap!(zx::Zx80Image::parse(rest)) {
        probe!(image.end_address());
        assert_eq!(image.encode(), rest, "parse then encode changed the file");
        assert_eq!(zx::Zx80Image::parse(&image.encode()).as_ref(), Ok(&image));
    }
    // from_ram takes a RAM dump with trailing slack; whatever it accepts must be a valid image.
    if let Ok(image) = tap!(zx::Zx80Image::from_ram(rest)) {
        let again = zx::Zx80Image::parse(&image.encode()).expect("from_ram output parses");
        assert_eq!(again, image);
        assert!(image.bytes().len() <= rest.len());
    }
    let _ = reparse;
});
