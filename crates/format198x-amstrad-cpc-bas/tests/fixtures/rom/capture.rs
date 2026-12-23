//! Records what the CPC's BASIC ROMs store and list for each line of a file.
//!
//! It is not part of the crate. To run it, make it the `main.rs` of a new
//! package that depends on `emu198x-zilog-z80`, then:
//!
//! ```text
//! capture 1.0 <CPC 464 ROM> <ram464.bin> cases random
//! capture 1.1 <CPC 6128 ROM> <ram6128.bin> cases random
//! ```
//!
//! Each ROM file is 32 KB: the firmware, then BASIC. Each memory file comes
//! from `snapshot.lua`. For each name it reads `NAME.bas` and writes
//! `NAME.VERSION.hex` and `NAME.VERSION.list`.

use emu198x_zilog_z80::{BusOp, Z80};

/// Where the ROM's routine returns to: a HALT.
const RETURN: u16 = 0x9000;
const SOURCE: u16 = 0x9100;
const LINE: u16 = 0x5000;
/// Where BASIC builds a line before it adds it to the program.
const BUILT: usize = 0x0040;

struct Machine {
    firmware: Vec<u8>,
    basic: Vec<u8>,
    memory: Vec<u8>,
    /// The routine that tokenises the text at HL, and leaves its length in BC.
    tokenise: u16,
    /// The routine that lists the line at HL, numbered DE.
    list: u16,
    /// Where it leaves the text.
    listed: usize,
}

impl Machine {
    /// Call a ROM routine on a fresh copy of the memory, changed by `setup`.
    fn call(&self, pc: u16, hl: u16, de: u16, setup: &[(u16, &[u8])]) -> (Vec<u8>, u16) {
        let mut memory = self.memory.clone();
        for (at, bytes) in setup {
            let at = usize::from(*at);
            memory[at..at + bytes.len()].copy_from_slice(bytes);
        }
        memory[usize::from(RETURN)] = 0x76;
        memory[0xBEFE..0xBF00].copy_from_slice(&RETURN.to_le_bytes());
        let mut cpu = Z80::new();
        cpu.restart_at_instruction_boundary();
        cpu.regs.pc = pc;
        cpu.regs.sp = 0xBEFE;
        cpu.regs.hl = hl;
        cpu.regs.de = de;
        // The firmware keeps the ROM and screen mode setting here.
        cpu.regs.bc_alt = 0x7F85;
        let (mut firmware_in, mut basic_in) = (false, true);
        for _ in 0..20_000_000 {
            cpu.tick();
            let at = usize::from(cpu.addr);
            match cpu.bus_request() {
                Some(BusOp::MemRead) => {
                    cpu.data_in = match at {
                        0..0x4000 if firmware_in => self.firmware[at],
                        0xC000.. if basic_in => self.basic[at - 0xC000],
                        _ => memory[at],
                    }
                }
                Some(BusOp::MemWrite) => memory[at] = cpu.data,
                Some(BusOp::IoWrite) if at >> 14 == 1 && cpu.data >> 6 == 2 => {
                    firmware_in = cpu.data & 4 == 0;
                    basic_in = cpu.data & 8 == 0;
                }
                Some(BusOp::IoRead | BusOp::IntAck) => cpu.data_in = 0xFF,
                _ => {}
            }
            if cpu.halt {
                return (memory, cpu.regs.bc);
            }
        }
        panic!("the ROM never answered");
    }

    fn capture(&self, line: &str) -> (String, String) {
        let (number, text) = line.split_once(' ').expect("a number and a space");
        let mut source: Vec<u8> = text
            .chars()
            .map(|c| if c == '£' { 0xA3 } else { u8::try_from(c).expect("ASCII") })
            .collect();
        source.push(0);
        let (memory, length) = self.call(self.tokenise, SOURCE, 0, &[(SOURCE, &source)]);
        let stored = &memory[BUILT..BUILT + usize::from(length)];

        let value: u16 = number.parse().expect("a line number");
        let mut whole = (stored.len() as u16 + 4).to_le_bytes().to_vec();
        whole.extend_from_slice(&value.to_le_bytes());
        whole.extend_from_slice(stored);
        let (memory, _) = self.call(self.list, LINE, value, &[(LINE, &whole)]);
        let listed = memory[self.listed..].iter().take_while(|b| **b != 0);

        let text = &stored[..stored.len() - 1];
        let hex: String = text.iter().map(|b| format!("{b:02x}")).collect();
        (
            format!("{number} {hex}\n"),
            listed.map(|b| char::from(*b)).chain(['\n']).collect(),
        )
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [version, rom, memory, names @ ..] = &arguments[..] else {
        panic!("usage: capture VERSION ROM MEMORY NAME...");
    };
    let (tokenise, list, listed) = match version.as_str() {
        "1.0" => (0xDEBB, 0xE163, 0xACA4),
        "1.1" => (0xDFA4, 0xE254, 0xAC8A),
        _ => panic!("the version is 1.0 or 1.1"),
    };
    let rom = std::fs::read(rom).expect("the ROM");
    let machine = Machine {
        firmware: rom[..0x4000].to_vec(),
        basic: rom[0x4000..0x8000].to_vec(),
        memory: std::fs::read(memory).expect("the memory"),
        tokenise,
        list,
        listed,
    };
    for name in names {
        let source = std::fs::read_to_string(format!("{name}.bas")).expect("the lines");
        let (stored, listed): (String, String) =
            source.lines().map(|line| machine.capture(line)).unzip();
        std::fs::write(format!("{name}.{version}.hex"), stored).expect("writes");
        std::fs::write(format!("{name}.{version}.list"), listed).expect("writes");
    }
}
