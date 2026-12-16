//! Compares this crate with the BBC Micro's own BASIC II ROM, from what the
//! ROM stored and listed when each line was typed in (tests/fixtures/rom).

use format198x_acorn_bbc_micro_bas::{lex_line, list, list_line, listed_form, tokenise};

const CASES: [&str; 3] = [
    include_str!("fixtures/rom/cases.bas"),
    include_str!("fixtures/rom/cases.hex"),
    include_str!("fixtures/rom/cases.list"),
];
const RANDOM: [&str; 3] = [
    include_str!("fixtures/rom/random.bas"),
    include_str!("fixtures/rom/random.hex"),
    include_str!("fixtures/rom/random.list"),
];

/// Each line the ROM kept: its number and stored text in hex, and how LIST
/// shows it.
fn rom_lines([_, stored, listed]: [&'static str; 3]) -> Vec<(u16, &'static str, &'static str)> {
    assert_eq!(stored.lines().count(), listed.lines().count());
    stored
        .lines()
        .zip(listed.lines())
        .map(|(stored, listed)| {
            let (number, text) = stored.split_once(' ').expect("number and text");
            (number.parse().expect("number"), text, listed)
        })
        .collect()
}

#[test]
fn each_line_stores_and_lists_as_on_the_rom() {
    let mut wrong = Vec::new();
    for fixture in [CASES, RANDOM] {
        let rom = rom_lines(fixture);
        assert_eq!(fixture[0].lines().count(), rom.len());
        for line in fixture[0].lines() {
            let lexed = lex_line(line).expect("lexes");
            let text: Vec<u8> = lexed.pieces.into_iter().flat_map(|p| p.bytes).collect();
            let hex: String = text.iter().map(|b| format!("{b:02x}")).collect();
            let listed = list_line(lexed.number, &text);
            let (_, want_hex, want_listed) = rom
                .iter()
                .find(|(number, ..)| *number == lexed.number)
                .expect("the ROM stored this line");
            if hex != *want_hex || listed != *want_listed {
                wrong.push(format!(
                    "`{line}`\n  ROM  {want_hex} `{want_listed}`\n  here {hex} `{listed}`"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_whole_program_lists_as_the_rom_lists_it() {
    let program = tokenise(CASES[0]).expect("tokenises");
    let want: Vec<&str> = CASES[2].lines().collect();
    assert_eq!(list(&program.bytes).expect("lists"), want);
}

#[test]
fn what_the_rom_lists_is_its_own_listed_form() {
    for [_, _, listed] in [CASES, RANDOM] {
        for (index, again) in listed_form(listed).expect("lexes") {
            assert_eq!(Some(again.as_str()), listed.lines().nth(index));
        }
    }
}
