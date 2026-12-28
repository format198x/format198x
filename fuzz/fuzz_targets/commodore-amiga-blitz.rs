#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;

use format198x_commodore_amiga_blitz::{LineEnd, Program, Version};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut at = 0;
    for line in Program::new(data).lines() {
        assert_eq!(line.offset(), at, "a line is out of place");
        let mut token_at = at;
        for token in line.tokens() {
            assert_eq!(token.offset(), token_at, "a token is out of place");
            assert!(!token.bytes().is_empty(), "a token is empty");
            token_at += token.bytes().len();
            assert_eq!(token.range(), token.offset()..token_at);
            assert_eq!(token.bytes(), &data[token.range()]);
        }
        at += line.bytes().len();
        assert_eq!(token_at, at, "the tokens are not the line");
        let end: &[u8] = match line.end() {
            LineEnd::Zero => b"\0",
            LineEnd::Newline => b"\n",
            LineEnd::EndOfFile => b"",
        };
        assert!(data[at..].starts_with(end), "the line ends elsewhere");
        at += end.len();

        let listing = line.list(Version::BlitzBasic2_10);
        let sources = listing.pieces().iter().map(|piece| piece.source().clone());
        assert!(sources.eq(line.tokens().map(|token| token.range())));
        tap!(listing.is_complete());
        tap!(listing.to_bytes());
    }
    assert_eq!(at, data.len(), "bytes were lost");
});
