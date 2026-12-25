//! Compares this crate with an MSX's own BASIC ROM, from what the ROM stored
//! and listed for each line (tests/fixtures/rom).

use format198x_microsoft_msx_bas::{lex_line, list, list_line, tokenise};

/// The lines, then what BASIC stored and listed for each.
struct Fixture {
    lines: &'static str,
    stored: &'static str,
    listed: &'static str,
}

macro_rules! fixture {
    ($name:literal) => {
        Fixture {
            lines: include_str!(concat!("fixtures/rom/", $name, ".bas")),
            stored: include_str!(concat!("fixtures/rom/", $name, ".hex")),
            listed: include_str!(concat!("fixtures/rom/", $name, ".list")),
        }
    };
}

#[test]
fn each_line_stores_and_lists_as_on_the_rom() {
    let mut wrong = Vec::new();
    for fixture in [fixture!("cases"), fixture!("random")] {
        let count = fixture.lines.lines().count();
        assert!(count >= 50);
        assert_eq!(fixture.stored.lines().count(), count);
        assert_eq!(fixture.listed.lines().count(), count);
        let rom = fixture.stored.lines().zip(fixture.listed.lines());
        for (line, (want_stored, want_listed)) in fixture.lines.lines().zip(rom) {
            let (stored, listed) = match lex_line(line) {
                Ok(lexed) => {
                    let text: Vec<u8> = lexed.pieces.into_iter().flat_map(|p| p.bytes).collect();
                    let hex: String = text.iter().map(|b| format!("{b:02x}")).collect();
                    (
                        format!("{} {hex}", lexed.number),
                        list_line(lexed.number, &text),
                    )
                }
                Err(_) => {
                    // The ROM's error 6 is `Overflow`.
                    let number = line.split(' ').next().unwrap_or_default();
                    let error = format!("{number} error 6");
                    (error.clone(), error)
                }
            };
            if stored != want_stored || listed != want_listed {
                wrong.push(format!(
                    "`{line}`\n  ROM  {want_stored} `{want_listed}`\n  \
                     here {stored} `{listed}`"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_whole_program_lists_as_the_rom_lists_it() {
    let Fixture { lines, listed, .. } = fixture!("cases");
    let (lines, want): (Vec<&str>, Vec<&str>) = lines
        .lines()
        .zip(listed.lines())
        .filter(|(_, listed)| !listed.contains(" error "))
        .unzip();
    let program = tokenise(&lines.join("\n")).expect("tokenises");
    assert_eq!(list(&program.bytes).expect("lists"), want);
}

/// The program an HX-10 saved to tape after these two lines were typed in.
#[test]
fn a_program_is_the_one_the_machine_saves() {
    let program = tokenise("20 goto 10\n10 print \"HELLO\"\n").expect("tokenises");
    let saved = b"\x0F\x80\x0A\0\x91 \"HELLO\"\0\x19\x80\x14\0\x89 \x0E\x0A\0\0\0\0";
    assert_eq!(program.bytes, saved);
}
