//! Compares this crate with the Amstrad CPC's own BASIC ROMs, from what each
//! ROM stored and listed for each line (tests/fixtures/rom).

use format198x_amstrad_cpc_bas::{Basic, lex_line, list, list_line, tokenise};

/// The lines, then what a version of BASIC stored and listed for each.
struct Fixture {
    basic: Basic,
    lines: &'static str,
    stored: &'static str,
    listed: &'static str,
}

macro_rules! fixture {
    ($basic:expr, $name:literal, $version:literal) => {
        Fixture {
            basic: $basic,
            lines: include_str!(concat!("fixtures/rom/", $name, ".bas")),
            stored: include_str!(concat!("fixtures/rom/", $name, ".", $version, ".hex")),
            listed: include_str!(concat!("fixtures/rom/", $name, ".", $version, ".list")),
        }
    };
}

const CASES: [Fixture; 2] = [
    fixture!(Basic::V1_0, "cases", "1.0"),
    fixture!(Basic::V1_1, "cases", "1.1"),
];
const RANDOM: [Fixture; 2] = [
    fixture!(Basic::V1_0, "random", "1.0"),
    fixture!(Basic::V1_1, "random", "1.1"),
];

#[test]
fn each_line_stores_and_lists_as_on_the_rom() {
    let mut wrong = Vec::new();
    for fixture in CASES.iter().chain(&RANDOM) {
        let basic = fixture.basic;
        let count = fixture.lines.lines().count();
        assert!(count >= 50);
        assert_eq!(fixture.stored.lines().count(), count);
        assert_eq!(fixture.listed.lines().count(), count);
        let rom = fixture.stored.lines().zip(fixture.listed.lines());
        for (line, (want_stored, want_listed)) in fixture.lines.lines().zip(rom) {
            let lexed = lex_line(basic, line).expect("lexes");
            let text: Vec<u8> = lexed.pieces.into_iter().flat_map(|p| p.bytes).collect();
            let hex: String = text.iter().map(|b| format!("{b:02x}")).collect();
            let stored = format!("{} {hex}", lexed.number);
            let listed = list_line(basic, lexed.number, &text);
            if stored != want_stored || listed != want_listed {
                wrong.push(format!(
                    "{basic:?} `{line}`\n  ROM  {want_stored} `{want_listed}`\n  \
                     here {stored} `{listed}`"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_whole_program_lists_as_the_rom_lists_it() {
    for fixture in &CASES {
        let program = tokenise(fixture.basic, fixture.lines).expect("tokenises");
        let want: Vec<&str> = fixture.listed.lines().collect();
        assert_eq!(list(fixture.basic, &program.bytes).expect("lists"), want);
    }
}
