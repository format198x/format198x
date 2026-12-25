//! Records what MSX BASIC's ROM stores and lists for each line of a file.
//!
//! It is not part of the crate. To run it, make it the `main.rs` of a new
//! package that depends on `emu198x-zilog-z80`, then:
//!
//! ```text
//! capture <memory.bin> cases random
//! ```
//!
//! The memory file comes from `snapshot.lua`: the 64 KB the processor sees,
//! ROM and all. For each name it reads `NAME.bas` and writes `NAME.hex` and
//! `NAME.list`.

use emu198x_zilog_z80::{BusOp, Z80};

/// The routine that stores the text at HL, and the one that lists it.
const CRUNCH: u16 = 0x42B2;
const LIST: u16 = 0x5284;
/// Where each leaves its result.
const STORED: usize = 0xF41F;
const LISTED: usize = 0xF55E;
/// Where BASIC goes with an error's number in E.
const ERROR: u16 = 0x406F;
/// Where the ROM's routine returns to: a HALT.
const RETURN: u16 = 0xD000;
const LINE: u16 = 0xC000;

/// Call a ROM routine with HL at `text`, on a fresh copy of the memory.
fn call(memory: &[u8], pc: u16, text: &[u8]) -> Result<Vec<u8>, u8> {
    let mut memory = memory.to_vec();
    let line = usize::from(LINE);
    memory[line..line + text.len()].copy_from_slice(text);
    memory[line + text.len()..line + text.len() + 3].fill(0);
    memory[usize::from(RETURN)] = 0x76;
    memory[usize::from(ERROR)] = 0x76;
    memory[0xDFFE..0xE000].copy_from_slice(&RETURN.to_le_bytes());
    let mut cpu = Z80::new();
    cpu.restart_at_instruction_boundary();
    cpu.regs.pc = pc;
    cpu.regs.sp = 0xDFFE;
    cpu.regs.hl = LINE;
    for _ in 0..20_000_000 {
        cpu.tick();
        let at = usize::from(cpu.addr);
        match cpu.bus_request() {
            Some(BusOp::MemRead) => cpu.data_in = memory[at],
            Some(BusOp::MemWrite) if at >= 0x8000 => memory[at] = cpu.data,
            Some(BusOp::IoRead | BusOp::IntAck) => cpu.data_in = 0xFF,
            _ => {}
        }
        if cpu.halt {
            return if cpu.regs.pc.wrapping_sub(RETURN) < 2 {
                Ok(memory)
            } else {
                Err(cpu.regs.de as u8)
            };
        }
    }
    panic!("the ROM never answered");
}

/// DATA and its text, which is stored as typed up to a colon.
fn data_length(text: &[u8]) -> usize {
    let mut quoted = false;
    let end = text.iter().position(|b| {
        quoted ^= *b == b'"';
        *b == 0 || (*b == b':' && !quoted)
    });
    end.expect("ends")
}

fn stored(memory: &[u8], text: &[u8]) -> Result<Vec<u8>, u8> {
    // The routine leaves the length in BC, but the text ends at the first
    // zero that is not part of a number, so walk it as BASIC does.
    let after = call(memory, CRUNCH, text)?;
    let text = &after[STORED..];
    let mut at = 0;
    while text[at] != 0 {
        at += match text[at] {
            0x0B..=0x0E | 0x1C => 3,
            0x0F | 0xFF => 2,
            0x1D => 5,
            0x1F => 9,
            b'"' => {
                let string = &text[at + 1..];
                let end = string.iter().position(|b| matches!(b, 0 | b'"'));
                let end = end.expect("a string ends");
                1 + end + usize::from(string[end] != 0)
            }
            0x84 => data_length(&text[at..]),
            0x8F => text[at..].iter().position(|b| *b == 0).expect("ends"),
            _ => 1,
        };
    }
    Ok(text[..at].to_vec())
}

fn listed(memory: &[u8], text: &[u8]) -> Result<Vec<u8>, u8> {
    let after = call(memory, LIST, text)?;
    Ok(after[LISTED..].iter().copied().take_while(|b| *b != 0).collect())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The characters the test lines use that are not ASCII.
const CHARACTERS: [(char, &[u8]); 4] = [
    ('£', &[0x9C]),
    ('é', &[0x82]),
    ('█', &[0xDB]),
    ('♥', &[1, 0x43]),
];

fn to_msx(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in text.chars() {
        match CHARACTERS.iter().find(|(c, _)| *c == ch) {
            Some((_, bytes)) => out.extend_from_slice(bytes),
            None => out.push(u8::try_from(ch).expect("a character in the table")),
        }
    }
    out
}

fn from_msx(bytes: &[u8]) -> String {
    let mut text: String = bytes.iter().copied().map(char::from).collect();
    for (ch, bytes) in CHARACTERS {
        let raw: String = bytes.iter().copied().map(char::from).collect();
        text = text.replace(&raw, &ch.to_string());
    }
    text
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [memory, names @ ..] = &arguments[..] else {
        panic!("usage: capture MEMORY NAME...");
    };
    let memory = std::fs::read(memory).expect("the memory");
    for name in names {
        let source = std::fs::read_to_string(format!("{name}.bas")).expect("the lines");
        let (mut hexes, mut lists) = (String::new(), String::new());
        for line in source.lines() {
            let (number, text) = line.split_once(' ').expect("a number and a space");
            let (stored, listed) = match stored(&memory, &to_msx(text)) {
                Ok(stored) => {
                    let listed = listed(&memory, &stored).expect("lists");
                    (hex(&stored), from_msx(&listed))
                }
                Err(code) => (format!("error {code}"), format!("error {code}")),
            };
            hexes += &format!("{number} {stored}\n");
            lists += &format!("{number} {listed}\n");
        }
        std::fs::write(format!("{name}.hex"), hexes).expect("writes");
        std::fs::write(format!("{name}.list"), lists).expect("writes");
    }
}
