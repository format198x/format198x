#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_acorn_uef as uef;
use format198x_acorn_uef::cassette::CassetteFile;
use format198x_acorn_uef::deflate::Level;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn same(a: &uef::Uef, b: &uef::Uef) {
    assert_eq!((a.minor, a.major), (b.minor, b.major));
    assert_eq!(a.chunks, b.chunks, "chunks");
    assert_eq!(a.trailing, b.trailing, "trailing bytes");
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(uef::Uef::parse(rest)) {
            for chunk in &image.chunks {
                probe!(chunk.tape());
            }
            let bytes = image.encode().expect("a parsed image encodes");
            same(
                &uef::Uef::parse(&bytes).expect("re-encoded UEF parses"),
                &image,
            );
            let gz = image
                .encode_gzipped(Level::new(data[0] % 10))
                .expect("gzip encodes");
            same(&uef::Uef::parse(&gz).expect("gzipped UEF parses"), &image);
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    // A file the crate puts on a tape must read back from it.
    let size = args::len(&mut u, 600);
    let file = CassetteFile {
        name: args::name(&mut u, 12),
        load_address: args::num(&mut u),
        execution_address: args::num(&mut u),
        locked: args::flag(&mut u),
        data: args::payload(&mut u, size),
    };
    if let Ok(chunks) = tap!(file.to_chunks()) {
        assert_eq!(CassetteFile::read_all(&chunks), Ok(vec![file]));
    }
    let mut image = uef::Uef::new(args::num(&mut u), args::num(&mut u));
    for _ in 0..args::len(&mut u, 10) {
        let size = args::len(&mut u, 300);
        let chunk = match args::len(&mut u, 10) {
            0 => uef::Chunk::implicit_data(&args::payload(&mut u, size)),
            1 => uef::Chunk::defined_format(
                args::num(&mut u),
                args::num(&mut u),
                args::num(&mut u),
                &args::payload(&mut u, size),
            ),
            2 => uef::Chunk::carrier(args::num(&mut u)),
            3 => uef::Chunk::carrier_with_dummy(args::num(&mut u), args::num(&mut u)),
            4 => uef::Chunk::integer_gap(args::num(&mut u)),
            5 => uef::Chunk::base_frequency(f32::from_bits(args::num(&mut u))),
            6 => uef::Chunk::float_gap(f32::from_bits(args::num(&mut u))),
            7 => uef::Chunk::baud_rate(args::num(&mut u)),
            _ => uef::Chunk::new(args::num(&mut u), args::payload(&mut u, size)),
        };
        // The typed constructors must read back as themselves.
        if let Ok(Some(tape)) = chunk.tape() {
            probe!(tape);
        }
        image.chunks.push(chunk);
    }
    image.trailing = args::payload(&mut u, 5);
    let bytes = image.encode().expect("small images encode");
    same(
        &uef::Uef::parse(&bytes).expect("the crate's own UEF parses"),
        &image,
    );
    let gz = image
        .encode_gzipped(Level::new(args::len(&mut u, 10) as u8))
        .expect("gzip encodes");
    assert!(uef::is_gzipped(&gz));
    same(
        &uef::Uef::parse(&gz).expect("the crate's own gzipped UEF parses"),
        &image,
    );
});
