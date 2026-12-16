//! Compares the cassette file writer and reader with a tape the BBC Micro's
//! own MOS 1.20 recorded (tests/fixtures/mos-save).

use format198x_acorn_uef::cassette::CassetteFile;
use format198x_acorn_uef::{Chunk, TapeChunk, Uef};

const SAVED: &[u8] = include_bytes!("fixtures/mos-save/fairway.uef");

/// The data chunks that hold blocks. MOS also records a lone `&AA` byte in
/// its leader tone, which is not part of any block.
fn blocks(chunks: &[Chunk]) -> Vec<&[u8]> {
    chunks
        .iter()
        .filter_map(|chunk| match chunk.tape() {
            Ok(Some(TapeChunk::ImplicitData(data))) if data.len() > 1 => Some(data),
            _ => None,
        })
        .collect()
}

#[test]
fn a_tape_mos_saved_reads_and_writes_back_the_same_blocks() {
    let tape = Uef::parse(SAVED).expect("parses");
    let files = CassetteFile::read_all(&tape.chunks).expect("reads");
    let [file] = files.as_slice() else {
        panic!("one file, not {files:?}");
    };
    assert_eq!(file.name, "FAIRWAY");
    assert_eq!(file.load_address, 0xFFFF_0E00);
    assert_eq!(file.execution_address, 0xFFFF_8023);
    assert!(!file.locked);
    assert!(file.data.starts_with(b"\r\x00\x0A") && file.data.ends_with(b"\r\xFF"));

    let written = file.to_chunks().expect("writes");
    assert_eq!(blocks(&written), blocks(&tape.chunks));
    assert_eq!(blocks(&written).len(), 2);
}
