//! What reading a TAP and writing it back preserves, for `docs/preservation.md`.

use format198x_sinclair_zx_spectrum_tap::{
    DecodeError, EncodeError, Header, HeaderKind, TapBlock, decode, encode,
};

fn tape() -> Vec<u8> {
    encode(&[
        Header::new(HeaderKind::Code, "SCREEN", 40, 0x4000, 0x8000).block(),
        TapBlock::data((0..40).collect()),
        TapBlock::new(0xFF, Vec::new()),
    ])
    .expect("fits")
}

/// The file with its zero-length entries taken out, which is all `decode`
/// documents dropping.
fn without_empty_entries(file: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = file;
    while let [lo, hi, tail @ ..] = rest {
        let len = usize::from(u16::from_le_bytes([*lo, *hi]));
        if len > 0 {
            out.extend_from_slice(&rest[..2 + len]);
        }
        rest = &tail[len..];
    }
    out
}

/// Every value of every byte, block lengths included.
#[test]
fn every_byte_survives_or_is_refused() {
    let mut file = tape();
    for at in 0..file.len() {
        let original = file[at];
        for value in 0..=255 {
            file[at] = value;
            match decode(&file) {
                Ok(blocks) => assert_eq!(
                    encode(&blocks).expect("fits"),
                    without_empty_entries(&file),
                    "byte {at} = {value:#04x}"
                ),
                Err(DecodeError::Truncated { .. } | DecodeError::TrailingByte { .. }) => {}
                Err(other) => panic!("byte {at} = {value:#04x}: {other}"),
            }
        }
        file[at] = original;
    }
}

/// Spectrum names may hold any byte: `$F1` is the keyword `LET`, which some
/// real tapes use to spell a name.
#[test]
fn every_name_byte_survives_the_header_reader() {
    for byte in 0..=255 {
        let mut payload = Header::new(HeaderKind::Program, "A NAME", 1, 2, 3)
            .block()
            .data;
        for at in [1, 6, 10] {
            let original = std::mem::replace(&mut payload[at], byte);
            let header = Header::from_payload(&payload).expect("reads");
            assert_eq!(header.block().data, payload, "byte {byte:#04x} at {at}");
            payload[at] = original;
        }
    }
}

#[test]
fn names_keep_their_padding_rules() {
    let name = |name: &str| Header::new(HeaderKind::Code, name, 0, 0, 0).block().data;
    assert_eq!(&name("ab")[1..11], b"ab        ");
    assert_eq!(&name("twelve chars")[1..11], b"twelve cha");
    assert_eq!(&name("\u{f1}IT \u{20ac}")[1..11], b"\xF1IT ?     ");
}

/// The length field counts the flag and parity too, so 65,533 bytes fit.
#[test]
fn a_block_too_long_for_the_format_is_refused() {
    let longest = TapBlock::data(vec![0; 65_533]);
    let bytes = encode(std::slice::from_ref(&longest)).expect("fits");
    assert_eq!(decode(&bytes).expect("reads back")[0].data, longest.data);

    let too_long = TapBlock::data(vec![0; 65_534]);
    assert_eq!(
        encode(&[longest, too_long]),
        Err(EncodeError::BlockTooLong {
            index: 1,
            len: 65_536
        })
    );
}

/// Real tapes: every header must write back exactly through [`Header`], and
/// every file through [`decode`] and [`encode`]. Files that are not Spectrum
/// tapes are counted and listed, not judged.
#[test]
#[ignore = "needs real tapes; set FORMAT198X_SPECTRUM_TAP_CORPUS to a directory of .tap files"]
fn real_tapes_and_their_headers_write_back() {
    let Some(corpus) = std::env::var_os("FORMAT198X_SPECTRUM_TAP_CORPUS") else {
        assert!(
            std::env::var_os("FORMAT198X_REQUIRE_FIXTURES").is_none(),
            "FORMAT198X_SPECTRUM_TAP_CORPUS is not set, but fixtures are required"
        );
        eprintln!("skipping: FORMAT198X_SPECTRUM_TAP_CORPUS not set");
        return;
    };
    let (mut tapes, mut headers, mut not_ascii) = (0, 0, 0);
    for entry in std::fs::read_dir(corpus).expect("corpus directory") {
        let path = entry.expect("directory entry").path();
        if path
            .extension()
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("tap"))
        {
            continue;
        }
        let file = std::fs::read(&path).expect("corpus file");
        let blocks = match decode(&file) {
            Ok(blocks) => blocks,
            Err(error) => {
                eprintln!("refused: {}: {error}", path.display());
                continue;
            }
        };
        tapes += 1;
        assert!(
            encode(&blocks).expect("fits") == without_empty_entries(&file),
            "{} does not write back",
            path.display()
        );
        for block in blocks.iter().filter(|block| block.is_header()) {
            // A type byte above 3 is a header the ROM skips.
            let Ok(header) = Header::from_payload(&block.data) else {
                continue;
            };
            headers += 1;
            not_ascii += usize::from(!header.name.is_ascii());
            assert_eq!(header.block().data, block.data, "{}", path.display());
        }
    }
    assert!(tapes > 0, "no tapes read");
    eprintln!("{tapes} tapes, {headers} headers, {not_ascii} with a name byte above $7F");
}
