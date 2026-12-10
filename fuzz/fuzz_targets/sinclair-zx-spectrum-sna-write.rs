#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_sna as sna;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fn registers(u: &mut Unstructured<'_>) -> sna::Registers {
    sna::Registers {
        i: args::num(u),
        r: args::num(u),
        im: args::num(u),
        iff2: args::flag(u),
        af: args::num(u),
        bc: args::num(u),
        de: args::num(u),
        hl: args::num(u),
        af_alt: args::num(u),
        bc_alt: args::num(u),
        de_alt: args::num(u),
        hl_alt: args::num(u),
        ix: args::num(u),
        iy: args::num(u),
        sp: match args::len(u, 4) {
            0 => 0,
            1 => 0x4001,
            2 => 0xFFFF,
            _ => args::num(u),
        },
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(sna::Sna::parse(rest)) {
            let bytes = image.encode().expect("a parsed snapshot encodes");
            assert_eq!(bytes, rest, "parse then encode changed the file");
            probe!(image.pc());
            for bank in 0..=8 {
                probe!(image.bank(bank).map(<[u8]>::len));
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let regs = registers(&mut u);
    let border: u8 = args::num(&mut u);
    let ram_len = if args::len(&mut u, 15) == 0 {
        sna::RAM_LEN - 1
    } else {
        sna::RAM_LEN
    };
    let ram = args::exact(&mut u, ram_len);
    let pc: u16 = args::num(&mut u);
    // 48K: the program counter is pushed on the stack.
    match tap!(sna::Sna::new_48k(regs, pc, border, ram.clone())) {
        Ok(image) => {
            assert_eq!(
                image.registers.sp,
                regs.sp.wrapping_sub(2),
                "SP after the push"
            );
            assert_eq!(image.pc(), Some(pc), "pc reads back from the stack");
            let bytes = image.encode().expect("a built 48K snapshot encodes");
            assert_eq!(bytes.len(), sna::SNA_48K_LEN);
            assert_eq!(sna::Sna::parse(&bytes), Ok(image));
        }
        Err(_) => {}
    }
    // 128K: build the extension by hand, sometimes inconsistently.
    let port_7ffd: u8 = args::num(&mut u);
    let paged = port_7ffd & 7;
    let count = match args::len(&mut u, 9) {
        0 => 4,
        1 => 7,
        _ => {
            if paged == 2 || paged == 5 {
                6
            } else {
                5
            }
        }
    };
    let mut ram = args::exact(&mut u, sna::RAM_LEN);
    // Banks 5 and 2 are the first two blocks; a paged copy of either must match.
    if args::len(&mut u, 7) != 0 {
        let first = match paged {
            5 => Some(0),
            2 => Some(1),
            _ => None,
        };
        if let Some(first) = first {
            let copy = ram[first * sna::BANK_LEN..(first + 1) * sna::BANK_LEN].to_vec();
            ram[2 * sna::BANK_LEN..].copy_from_slice(&copy);
        }
    }
    let mut other_banks: Vec<Vec<u8>> = (0..count)
        .map(|_| args::exact(&mut u, sna::BANK_LEN))
        .collect();
    if args::len(&mut u, 15) == 0 {
        if let Some(bank) = other_banks.first_mut() {
            bank.pop();
        }
    }
    let image = sna::Sna {
        registers: regs,
        border,
        ram,
        extension: Some(sna::Extension128 {
            pc,
            port_7ffd,
            trdos: args::num(&mut u),
            other_banks,
        }),
    };
    if let Ok(bytes) = tap!(image.encode()) {
        let back = sna::Sna::parse(&bytes).expect("the crate's own 128K snapshot parses");
        assert_eq!(back, image);
        assert_eq!(back.pc(), Some(pc));
        // Every bank must be reachable and the right size.
        for bank in 0..8 {
            assert_eq!(
                back.bank(bank).map(<[u8]>::len),
                Some(sna::BANK_LEN),
                "bank {bank}"
            );
        }
    }
});
