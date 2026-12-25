#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_commodore_amiga_amos::{AmosFile, BODY_START, Lister, Record, TokenKind};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(file) = tap!(AmosFile::parse(data)) else {
        return;
    };
    let length = u32::try_from(file.body().len()).expect("the length is 32 bits");
    let parts = [
        file.header().as_slice(),
        &length.to_be_bytes(),
        file.body(),
        file.banks(),
    ];
    assert_eq!(parts.concat(), data, "the parts are not the file");

    let mut at = BODY_START;
    let mut records = file.records();
    while let Some(record) = records.next() {
        let Ok(record) = tap!(record) else { break };
        assert_eq!(record.offset(), at, "a record is out of place");
        at += record.bytes().len();
        assert_eq!(record.bytes(), &data[record.offset()..at]);
        let Record::Line(line) = record else { continue };
        let mut token_at = line.offset() + 2;
        let mut last = None;
        let mut listed = Vec::new();
        for token in line.tokens() {
            assert_eq!(token.offset(), token_at, "a token is out of place");
            token_at += token.bytes().len();
            assert_eq!(token.bytes(), &data[token.offset()..token_at]);
            last = Some(token.kind());
            if token.kind() != TokenKind::End {
                listed.push(token.offset()..token_at);
            }
        }
        assert_eq!(token_at, at, "the tokens are not the line");
        assert_eq!(last, Some(TokenKind::End));

        let listing = Lister::default().list(&line);
        let sources = listing.pieces().iter().filter_map(|piece| piece.source());
        assert!(sources.eq(listed), "the listing lost a token");
        tap!(listing.is_complete());
        tap!(listing.to_bytes());
    }
    let end = BODY_START + file.body().len();
    assert_eq!(at + records.unread().len(), end, "bytes were lost");
});
