#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    use format198x_deflate::{self as d, Level, Options, gzip, zlib};
    for level in 0..=9 {
        let level = Level::new(level);
        let packed = d::deflate(data, level);
        assert_eq!(
            d::inflate(&packed).as_deref(),
            Ok(data),
            "raw deflate round trip failed at level {}",
            level.get()
        );
        assert_eq!(
            d::inflate_with(&packed, &Options::DEFAULT.max_output(data.len())).as_deref(),
            Ok(data),
            "raw deflate round trip with exact limit failed at level {}",
            level.get()
        );

        let wrapped = zlib::encode(data, level);
        assert_eq!(
            zlib::decode(&wrapped).as_deref(),
            Ok(data),
            "zlib round trip failed at level {}",
            level.get()
        );

        let header = gzip::Header::default();
        let member = gzip::encode(&header, data, level).expect("default gzip header encodes");
        let decoded = gzip::decode(&member).expect("gzip member we wrote decodes");
        assert_eq!(
            decoded.data,
            data,
            "gzip round trip failed at level {}",
            level.get()
        );
        assert_eq!(
            decoded.header,
            header,
            "gzip header changed at level {}",
            level.get()
        );
    }
});
