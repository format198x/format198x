//! Listings, compared with AMOS Professional's own.

use std::fmt::Write as _;

use format198x_commodore_amiga_amos::{
    AmosFile, Command, Edition, Extension, Line, Lister, OTHER_EXTENSIONS, Record, Spacing,
    TokenKind, parameters,
};

/// Made-up lines and AMOS's text for each, both in hex. Made with
/// `scripts/amos-lister.py record`.
const RECORDED: &str = include_str!("listings.tsv");

/// The name `a`.
const NAME: [u8; 8] = [0, 6, 0, 0, 2, 0, b'a', 0];

fn from_hex(text: &str) -> Vec<u8> {
    let digits = text.as_bytes().chunks(2);
    digits
        .map(|pair| {
            let pair = std::str::from_utf8(pair).expect("ASCII");
            u8::from_str_radix(pair, 16).expect("hex")
        })
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").expect("a string takes any text");
        text
    })
}

/// A file whose only line is `line`.
fn file(line: &[u8]) -> Vec<u8> {
    let length = u32::try_from(line.len()).expect("a short line");
    [b"AMOS Basic V1.3 ", &length.to_be_bytes()[..], line].concat()
}

fn first_line(bytes: &[u8]) -> Line<'_> {
    let file = AmosFile::parse(bytes).expect("a program");
    let Some(Ok(Record::Line(line))) = file.records().next() else {
        panic!("not a line");
    };
    line
}

/// A file whose only line holds `tokens`, ended by `end`.
fn line_ending(tokens: &[u8], end: [u8; 2]) -> Vec<u8> {
    let words = u8::try_from(tokens.len() / 2 + 2).expect("a short line");
    file(&[&[words, 1], tokens, &end].concat())
}

/// The text of `tokens` and whether it is complete.
fn list(lister: &Lister<'_>, tokens: &[u8]) -> (Vec<u8>, bool) {
    let bytes = line_ending(tokens, [0, 0]);
    let listing = lister.list(&first_line(&bytes));
    (listing.to_bytes(), listing.is_complete())
}

#[test]
fn text_is_the_same_as_amos_gives() {
    let lister = Lister::default();
    let mut wrong = String::new();
    let mut count = 0;
    for row in RECORDED.lines() {
        let (line, expected) = row.split_once('\t').expect("two columns");
        let bytes = file(&from_hex(line));
        let listing = lister.list(&first_line(&bytes));
        if !listing.is_complete() || hex(&listing.to_bytes()) != expected {
            let ours = String::from_utf8_lossy(&listing.to_bytes()).into_owned();
            let amos = String::from_utf8_lossy(&from_hex(expected)).into_owned();
            writeln!(wrong, "{line}: {ours:?}, but AMOS gives {amos:?}").expect("a string");
        }
        count += 1;
    }
    assert!(count > 1_500, "only {count} lines were compared");
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn pieces_say_which_bytes_they_come_from() {
    // `   Print A`, with an indentation of 4.
    let bytes = file(&[&[7, 4, 0x04, 0x76], &NAME[..], &[0, 0]].concat());
    let line = first_line(&bytes);
    let listing = Lister::default().list(&line);
    let pieces: Vec<_> = listing
        .pieces()
        .iter()
        .map(|piece| (piece.source(), piece.text().expect("a text")))
        .collect();
    assert_eq!(
        pieces,
        [
            (None, &b" "[..]),
            (None, b" "),
            (None, b" "),
            (Some(22..24), b"Print"),
            (None, b" "),
            (Some(24..32), b"A"),
        ]
    );
    assert_eq!(listing.to_bytes(), b"   Print A");
}

#[test]
fn an_extension_without_a_table_leaves_a_gap() {
    // A command from slot 7, then `A`.
    let tokens = [&[0, 0x4E, 7, 0, 0, 6], &NAME[..]].concat();
    let bytes = line_ending(&tokens, [0, 0]);
    let listing = Lister::default().list(&first_line(&bytes));
    assert!(!listing.is_complete());
    assert_eq!(listing.to_bytes(), b"A");
    let gap = &listing.pieces()[0];
    assert_eq!((gap.source(), gap.text()), (Some(22..28), None));
}

#[test]
fn the_caller_chooses_the_extensions() {
    // `Sam Play` in the Music extension.
    let music = Lister::default();
    let commands = [Command {
        code: 6,
        name: "td load",
        spacing: Spacing::Instruction,
    }];
    let other = [Extension {
        slot: 1,
        commands: &commands,
    }];
    let tokens = [0, 0x4E, 1, 0, 0, 6];
    assert!(list(&music, &tokens).1);
    assert_ne!(list(&music, &tokens).0, b"Td Load ");
    let other = Lister::with_extensions(&other);
    assert_eq!(list(&other, &tokens), (b"Td Load ".to_vec(), true));
    let none = Lister::with_extensions(&[]);
    assert_eq!(list(&none, &tokens), (Vec::new(), false));
}

#[test]
fn text_from_the_file_keeps_its_bytes() {
    // `Print "\xE9"`, then the same byte in a remark.
    let text = [0x04, 0x76, 0, 0x26, 0, 1, 0xE9, 0];
    let (text, complete) = list(&Lister::default(), &text);
    assert_eq!((&text[..], complete), (&b"Print \"\xE9\""[..], true));
    let remark = [0x06, 0x4A, 0, 2, 0xE9, 0];
    let (remark, complete) = list(&Lister::default(), &remark);
    assert_eq!((&remark[..], complete), (&b"Rem\xE9"[..], true));
}

#[test]
fn a_number_after_a_name_keeps_its_digits() {
    // AMOS gives `A $` here, because it takes the number of digits from the
    // command before. No program we have does this.
    let tokens = [&NAME[..], &[0, 0x36, 0, 0, 0, 0xFF]].concat();
    let (text, complete) = list(&Lister::default(), &tokens);
    assert_eq!((&text[..], complete), (&b"A $FF"[..], true));
}

#[test]
fn a_junk_end_word_is_not_listed() {
    let bytes = line_ending(&[0x03, 0x90], [0x9A, 0xD7]);
    let listing = Lister::default().list(&first_line(&bytes));
    assert_eq!(listing.to_bytes(), b"End Proc");
    assert!(listing.is_complete());
}

#[test]
fn a_damaged_number_leaves_a_gap() {
    // AMOS never stores a fraction whose top bit is clear.
    let bytes = line_ending(&[0, 0x46, 0x10, 0, 0, 0x41], [0, 0]);
    let line = first_line(&bytes);
    let kind = line.tokens().next().expect("a token").kind();
    assert!(matches!(kind, TokenKind::Float(_)));
    assert!(!Lister::default().list(&line).is_complete());
}

#[test]
fn a_whole_double_with_an_exponent_ends_in_point_nought() {
    // AMOS's own slip, which we keep.
    let tokens = [&[0x2B, 0x6A], &1e20_f64.to_be_bytes()[..]].concat();
    let (text, complete) = list(&Lister::default(), &tokens);
    assert_eq!((&text[..], complete), (&b"1e+020.0"[..], true));
}

#[test]
fn easy_amos_has_its_own_names() {
    let named = |edition, code: u16| {
        let lister = Lister::default().for_edition(edition);
        let (text, complete) = list(&lister, &code.to_be_bytes());
        assert!(complete);
        String::from_utf8(text).expect("ASCII")
    };
    for code in [0x1BAE, 0x1BC8] {
        assert_eq!(named(Edition::EasyAmos, code), "Get Bob Palette ");
        assert_eq!(named(Edition::Amos, code), "Get Sprite Palette ");
        assert_eq!(named(Edition::AmosPro, code), "Get Sprite Palette ");
    }
    assert_eq!(named(Edition::EasyAmos, 0x2562), "Tutor ");
    let placeholder = format!("{}/ ", "\\".repeat(15));
    assert_eq!(named(Edition::AmosPro, 0x2562), placeholder);
    // A command that Easy AMOS does not have, and one that all three have.
    assert_eq!(named(Edition::EasyAmos, 0x2578), "Set Accessory ");
    assert_eq!(named(Edition::EasyAmos, 0x0476), "Print ");
}

#[test]
fn an_edition_knows_its_commands() {
    use Edition::{Amos, AmosPro, EasyAmos};
    let has = |code| [Amos, EasyAmos, AmosPro].map(|edition| edition.has_command(code));
    assert_eq!(has(0x0476), [true; 3], "Print");
    assert_eq!(has(0xFFC0), [true; 3], "an operator");
    assert_eq!(has(0x23C4), [true; 3], "the last in AMOS 1.1");
    assert_eq!(has(0x23D0), [false, true, true], "Multi Wait");
    assert_eq!(has(0x2562), [false, true, true], "Tutor");
    assert_eq!(has(0x0477), [false; 3], "no command has an odd code");

    let count = |edition: Edition| (0..0xFF00).filter(|&c| edition.has_command(c)).count();
    assert_eq!(count(Amos), 633);
    assert_eq!(count(EasyAmos), 658);
}

#[test]
fn an_edition_lists_its_commands_under_its_own_names() {
    for (edition, count) in [
        (Edition::Amos, 633),
        (Edition::EasyAmos, 658),
        (Edition::AmosPro, 765),
    ] {
        let commands: Vec<_> = edition.commands().collect();
        assert!(commands.is_sorted_by_key(|command| command.code));
        assert!(
            commands
                .iter()
                .all(|command| edition.has_command(command.code))
        );
        let operators = commands.iter().filter(|command| command.code >= 0xFF00);
        assert_eq!(operators.count(), 18);
        assert_eq!(commands.len(), count + 18, "{edition:?}");
    }
    let tutor = |edition: Edition| edition.commands().any(|command| command.name == "tutor");
    assert!(tutor(Edition::EasyAmos) && !tutor(Edition::AmosPro));
}

#[test]
fn the_tables_say_what_commands_take() {
    assert_eq!(parameters(0, 0x0702), Some("15"), "Sin gives a decimal");
    assert_eq!(parameters(0, 0x175A), Some("V2"), "a reserved string");
    assert_eq!(parameters(0, 0x0476), Some("I"), "Print");
    assert_eq!(parameters(1, 0x0006), Some("0"), "Mubase, from Music");
    assert_eq!(parameters(0, 0x0094), None, "To");
    assert_eq!(parameters(8, 0x0006), None, "no extension is in slot 8");

    for command in Edition::AmosPro.commands() {
        let instruction = command.spacing == Spacing::Instruction;
        let given = parameters(0, command.code).unwrap_or_default();
        assert_eq!(instruction, given.starts_with('I'), "{}", command.name);
    }
}

#[test]
fn separate_extensions_have_names_if_asked_for() {
    let load_3d = b"\0\x4E\x04\0\0\x16\0\x26\0\x02oe";
    let map_view = b"\0\x4E\x07\0\0\x26\0\x3E\0\0\0\x05";
    let shuffle = b"\0\x4E\x09\0\0\x16\0\x3E\0\0\0\x05";
    let lister = Lister::with_extensions(OTHER_EXTENSIONS);
    for (tokens, text) in [
        (&load_3d[..], "Td Load \"oe\""),
        (map_view, "Map View 5"),
        (shuffle, "Shuffle 5"),
    ] {
        assert_eq!(list(&lister, tokens), (text.into(), true));
        assert!(!list(&Lister::default(), tokens).1);
    }
    assert_eq!(parameters(4, 0x0016), Some("I2"));
    assert_eq!(parameters(7, 0x0026), Some("I0,0t0,0"));
    assert_eq!(parameters(9, 0x0016), Some("I0,0,0"));
}

/// Each entry of a table takes 4 bytes, the name, the arguments and an end
/// mark, made up to an even number.
#[test]
fn separate_extensions_fit_their_codes() {
    for extension in OTHER_EXTENSIONS {
        for pair in extension.commands.windows(2) {
            let [one, next] = pair else { continue };
            let given = parameters(extension.slot, one.code).unwrap_or_default();
            let size = (4 + one.name.len() + given.len() + 1).next_multiple_of(2);
            let gap = usize::from(next.code - one.code);
            // A name can be shared with an earlier entry, or marked to be, and
            // TOME has commands that we have not named.
            let known = match (extension.slot, one.code) {
                (4, _) => gap <= size + 2,
                (7, 0x00C8 | 0x00EC | 0x0110 | 0x018E) => gap > size,
                _ => gap == size,
            };
            assert!(known, "slot {} {}: {size}, {gap}", extension.slot, one.name);
        }
    }
}
