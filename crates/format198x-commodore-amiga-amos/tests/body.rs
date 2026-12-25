//! Bodies written out by hand from the layouts in AMOS Professional's
//! `+Verif.s` and `+Token.s`.

use format198x_commodore_amiga_amos::{
    AmosFile, BODY_START, Base, BodyError, HiddenKind, NameKind, Record, TokenKind,
};

/// A file holding `body`.
fn file(body: &[u8]) -> Vec<u8> {
    let length = u32::try_from(body.len()).expect("a short body");
    [
        b"AMOS Basic V1.3 ",
        &length.to_be_bytes()[..],
        body,
        b"AmBs\0\0",
    ]
    .concat()
}

/// A line with an indentation of 1 holding `tokens`, ended by `end`.
fn line_ending(tokens: &[u8], end: [u8; 2]) -> Vec<u8> {
    let words = u8::try_from(tokens.len() / 2 + 2).expect("a short line");
    [&[words, 1], tokens, &end].concat()
}

fn line(tokens: &[u8]) -> Vec<u8> {
    line_ending(tokens, [0, 0])
}

/// The records of `body`, which must read to its end and hold all of it.
fn records(bytes: &[u8]) -> Vec<Record<'_>> {
    let file = AmosFile::parse(bytes).expect("a program");
    let records: Vec<_> = file
        .records()
        .collect::<Result<_, _>>()
        .expect("a sound body");
    let mut at = BODY_START;
    for record in &records {
        assert_eq!(record.offset(), at);
        at += record.bytes().len();
    }
    assert_eq!(at, BODY_START + file.body().len());
    records
}

/// What the tokens on a line are. Together they must hold all of it.
fn kinds(tokens: &[u8]) -> Vec<TokenKind<'_>> {
    let bytes = file(&line(tokens)).leak();
    let [Record::Line(line)] = records(bytes)[..] else {
        panic!("not one line");
    };
    let mut at = line.offset() + 2;
    let mut kinds = Vec::new();
    for token in line.tokens() {
        assert_eq!(token.offset(), at);
        at += token.bytes().len();
        kinds.push(token.kind());
    }
    assert_eq!(at, line.offset() + line.bytes().len());
    assert_eq!(kinds.pop(), Some(TokenKind::End));
    kinds
}

fn command(code: u16, data: &[u8]) -> TokenKind<'_> {
    TokenKind::Command { code, data }
}

#[test]
fn lines_are_read_in_order() {
    let mut second = line(&[0x03, 0x90]);
    second[1] = 4;
    let bytes = file(&[line(&[0x04, 0x76]), second].concat());
    let records = records(&bytes);
    let indents: Vec<_> = records
        .iter()
        .map(|record| match record {
            Record::Line(line) => line.indent(),
            other => panic!("not a line: {other:?}"),
        })
        .collect();
    assert_eq!(indents, [1, 4]);
}

#[test]
fn every_kind_of_token_is_read() {
    let name = |kind| TokenKind::Name {
        kind,
        name: b"abc",
        flags: 2,
    };
    for (code, kind) in [
        (0x06, NameKind::Variable),
        (0x0C, NameKind::Label),
        (0x12, NameKind::ProcedureCall),
        (0x18, NameKind::LabelReference),
    ] {
        assert_eq!(
            kinds(&[0, code, 9, 9, 4, 2, b'a', b'b', b'c', 0]),
            [name(kind)]
        );
    }
    for (code, base) in [
        (0x1E, Base::Binary),
        (0x36, Base::Hexadecimal),
        (0x3E, Base::Decimal),
    ] {
        let value = -2;
        let integer = TokenKind::Integer { base, value };
        assert_eq!(kinds(&[0, code, 0xFF, 0xFF, 0xFF, 0xFE]), [integer]);
    }
    assert_eq!(
        kinds(&[0, 0x46, 1, 2, 3, 4]),
        [TokenKind::Float([1, 2, 3, 4])]
    );
    assert_eq!(
        kinds(&[0x2B, 0x6A, 1, 2, 3, 4, 5, 6, 7, 8]),
        [TokenKind::Double([1, 2, 3, 4, 5, 6, 7, 8])]
    );
    assert_eq!(
        kinds(&[0, 0x4E, 4, 0xFF, 0x01, 0x18]),
        [TokenKind::Extension {
            slot: 4,
            code: 0x0118
        }]
    );
}

#[test]
fn text_is_filled_to_an_even_length() {
    for (code, quote) in [(0x26, b'"'), (0x2E, b'\'')] {
        let text = |text| TokenKind::Text { quote, text };
        assert_eq!(kinds(&[0, code, 0, 0]), [text(b"")]);
        assert_eq!(kinds(&[0, code, 0, 2, b'h', 0xE9]), [text(b"h\xE9")]);
        assert_eq!(
            kinds(&[0, code, 0, 1, b'h', 0, 0, 0x5C]),
            [text(b"h"), command(0x5C, b"")]
        );
    }
    for (code, apostrophe) in [(0x4A, false), (0x52, true)] {
        let text = b" x";
        assert_eq!(
            kinds(&[6, code, 0, 4, b' ', b'x', 0, 0]),
            [TokenKind::Remark { apostrophe, text }]
        );
    }
}

#[test]
fn commands_carry_the_data_amos_gives_them() {
    let sizes: [(usize, &[u16]); 5] = [
        (0, &[0x0054, 0x0476, 0x2A3E, 0x2A66, 0xFFA2]),
        (
            2,
            &[
                0x023C, 0x0250, 0x0268, 0x027E, 0x02BE, 0x02D0, 0x0404, 0x25A4,
            ],
        ),
        (4, &[0x0290, 0x029E, 0x0316]),
        (6, &[0x2A40, 0x2A64]),
        (8, &[0x0376]),
    ];
    for (size, codes) in sizes {
        for &code in codes {
            let data = vec![0; size];
            let tokens = [&code.to_be_bytes()[..], &data, &[0x04, 0x76]].concat();
            assert_eq!(
                kinds(&tokens),
                [command(code, &data), command(0x0476, b"")],
                "{code:#06X}"
            );
        }
    }
}

#[test]
fn part_of_a_token_is_kept_unread() {
    for tokens in [
        &[0, 0x3E, 0, 1][..],
        &[0, 0x06, 0, 0, 4, 0],
        &[0, 0x26, 0, 9, b'h', b'i'],
        &[0, 0x46],
        &[0, 0x4E, 1, 0],
        &[0x03, 0x76, 0, 0],
        &[0, 0, 0x04, 0x76],
    ] {
        assert_eq!(kinds(tokens), [TokenKind::Unread], "{tokens:02X?}");
    }
}

#[test]
fn a_line_ends_where_its_length_says() {
    // A few real programs have another value than 0 after `End Proc`.
    let bytes = file(&[line_ending(&[0x03, 0x90], [0x04, 0]), line(&[0x04, 0x76])].concat());
    let records = records(&bytes);
    let [Record::Line(first), Record::Line(_)] = records[..] else {
        panic!("not two lines");
    };
    let kinds: Vec<_> = first.tokens().map(|token| token.kind()).collect();
    assert_eq!(kinds, [command(0x0390, b""), TokenKind::End]);
    assert_eq!(
        first.tokens().last().map(|end| end.bytes()),
        Some(&[4, 0][..])
    );
}

/// A procedure called `a` with `flags`, `inside` it, and its `End Proc`. Its
/// length is `extra` bytes too long.
fn procedure(flags: u8, inside: &[u8], extra: u32) -> Vec<u8> {
    let mut start = line(&[
        3, 0x76, 0, 0, 0, 0, 0, 0, flags, 0, 0, 6, 0, 0, 2, 0x80, b'a', 0,
    ]);
    let length = u32::try_from(start.len() + inside.len() - 8).expect("short") + extra;
    start[4..8].copy_from_slice(&length.to_be_bytes());
    [&start, inside, &line(&[0x03, 0x90])].concat()
}

#[test]
fn a_hidden_inside_is_stepped_over() {
    let inside = [0, 0, 0xD2, 0x40, 0xFF, 1];
    for (flags, expected) in [
        (0x10, HiddenKind::MachineCode),
        (0xD0, HiddenKind::MachineCode),
        (0x70, HiddenKind::MachineCode),
        (0x60, HiddenKind::Locked),
        (0xE0, HiddenKind::Locked),
    ] {
        let bytes = file(&[procedure(flags, &inside, 0), line(&[0x04, 0x76])].concat());
        let records = records(&bytes);
        let [
            Record::Line(_),
            Record::Hidden(hidden),
            Record::Line(_),
            Record::Line(_),
        ] = records[..]
        else {
            panic!("{flags:#04X}: {records:?}");
        };
        assert_eq!(hidden.kind(), expected);
        assert_eq!(hidden.bytes(), inside);
    }
    let bytes = file(&procedure(0xD0, &[], 0));
    assert_eq!(records(&bytes).len(), 2);
}

#[test]
fn other_procedures_are_read_as_lines() {
    // Folded, locked but not scrambled, and scrambled but not locked. Their
    // lengths are not needed, so a wrong one does no harm.
    for flags in [0, 0x80, 0x40, 0xC0, 0x20] {
        let bytes = file(&procedure(flags, &line(&[0x04, 0x76]), 99));
        let records = records(&bytes);
        assert_eq!(records.len(), 3, "{flags:#04X}");
        assert!(records.iter().all(|r| matches!(r, Record::Line(_))));
    }
}

#[test]
fn zeros_may_follow_the_last_line() {
    let bytes = file(&[&line(&[0x04, 0x76])[..], &[0; 16]].concat());
    let records = records(&bytes);
    assert!(matches!(records[..], [Record::Line(_), Record::Padding(_)]));
    assert_eq!(records[1].bytes(), [0; 16]);
    let empty = file(b"");
    assert!(
        AmosFile::parse(&empty)
            .expect("a program")
            .records()
            .next()
            .is_none()
    );
}

/// Checks that reading `body` gives a line, then `error`, then nothing, and
/// that the rest of the body is still there.
fn stops_with(damage: &[u8], error: BodyError) {
    let good = line(&[0x04, 0x76]);
    let bytes = file(&[&good, damage].concat());
    let mut records = AmosFile::parse(&bytes).expect("a program").records();
    assert!(matches!(records.next(), Some(Ok(Record::Line(_)))));
    assert_eq!(records.next(), Some(Err(error)));
    assert_eq!(records.unread(), damage);
    assert_eq!(records.next(), None);
    assert!(error.to_string().contains("byte 26"), "{error}");
}

#[test]
fn damage_stops_the_reading_where_it_is() {
    let offset = 26;
    stops_with(&[1, 1, 0, 0], BodyError::LineTooShort { offset });
    stops_with(&[0, 0, 0, 1], BodyError::BytesAfterEnd { offset });
    stops_with(
        &[9, 1, 0, 0],
        BodyError::LinePastEnd {
            offset,
            len: 18,
            available: 4,
        },
    );
    for (flags, extra) in [
        (0xD0, 2),
        (0xE0, 2),
        (0xD0, 99),
        (0xD0, 0u32.wrapping_sub(30)),
    ] {
        let mut body = procedure(flags, &[0; 4], 0);
        let length = u32::from_be_bytes([body[4], body[5], body[6], body[7]]).wrapping_add(extra);
        body[4..8].copy_from_slice(&length.to_be_bytes());
        stops_with(&body, BodyError::ProcedureLength { offset, length });
    }
}

#[test]
fn a_body_cut_anywhere_never_reads_past_its_end() {
    let body = [
        procedure(0xE0, &[1, 2, 3, 4], 0),
        line(&[0, 0x26, 0, 2, b'h', b'i']),
        line(&[0, 0x3E, 0, 0, 0, 1]),
    ]
    .concat();
    for len in 0..=body.len() {
        let bytes = file(&body[..len]);
        let mut records = AmosFile::parse(&bytes).expect("a program").records();
        let mut held = 0;
        for record in records.by_ref().flatten() {
            held += record.bytes().len();
            if let Record::Line(line) = record {
                let tokens: usize = line.tokens().map(|token| token.bytes().len()).sum();
                assert_eq!(tokens + 2, line.bytes().len());
            }
        }
        assert_eq!(held + records.unread().len(), len);
    }
}
