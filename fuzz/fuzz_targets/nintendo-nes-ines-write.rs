#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_nintendo_nes_ines as ines;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// A ROM length: whole banks, off by one, or the NES 2.0 exponent form (m * 2^e).
fn rom_len(u: &mut Unstructured<'_>, bank: usize) -> usize {
    match args::len(u, 7) {
        0 => 0,
        1 => args::len(u, 4) * bank + 1,
        2 => (2 * args::len(u, 3) + 1) << args::len(u, 16),
        3 => args::len(u, 300) * bank / 8,
        _ => args::len(u, 4) * bank,
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(ines::parse(rest)) {
            assert_eq!(
                image.to_bytes().as_deref(),
                Ok(rest),
                "parse then to_bytes changed the file"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let trainer_len = if args::len(&mut u, 15) == 0 {
        511
    } else {
        ines::TRAINER_LEN
    };
    let trainer_bytes = args::exact(&mut u, trainer_len);
    let prg_len = rom_len(&mut u, 16 * 1024);
    let chr_len = rom_len(&mut u, 8 * 1024);
    let prg = args::exact(&mut u, prg_len);
    let chr = args::exact(&mut u, chr_len);
    let new = ines::NewImage {
        mapper_number: match args::len(&mut u, 5) {
            0 => args::num(&mut u),
            1 => 0x0FFF,
            2 => 0x0100,
            _ => args::len(&mut u, 255) as u16,
        },
        mirroring: [
            ines::HeaderMirroring::Horizontal,
            ines::HeaderMirroring::Vertical,
            ines::HeaderMirroring::FourScreen,
        ][args::len(&mut u, 2)],
        has_battery: args::flag(&mut u),
        nes_2_0: args::flag(&mut u),
        trainer: args::flag(&mut u).then_some(&trainer_bytes[..]),
        prg_rom: &prg,
        chr_rom: &chr,
    };
    let Ok(bytes) = tap!(ines::encode(&new)) else {
        return;
    };
    let back = ines::parse(&bytes).expect("the crate's own iNES file parses");
    assert_eq!(back.header.mapper_number, new.mapper_number, "mapper");
    assert_eq!(back.header.mirroring, new.mirroring, "mirroring");
    assert_eq!(back.header.has_battery, new.has_battery, "battery");
    assert_eq!(back.header.is_nes_2_0, new.nes_2_0, "NES 2.0 flag");
    assert_eq!(back.trainer, new.trainer, "trainer");
    assert_eq!(back.prg_rom, new.prg_rom, "PRG ROM");
    assert_eq!(back.chr_rom, new.chr_rom, "CHR ROM");
    assert!(back.trailing.is_empty());
    assert_eq!(back.to_bytes().as_deref(), Ok(&bytes[..]));
});
