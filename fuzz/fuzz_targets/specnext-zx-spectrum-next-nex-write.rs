#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_specnext_zx_spectrum_next_nex as nex;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// A block, mostly of the length it must be, or none.
fn block(u: &mut Unstructured<'_>, len: usize) -> Option<Vec<u8>> {
    match args::len(u, 40) {
        0 => Some(args::payload(u, 300)),
        1..=8 => Some(args::exact(u, len)),
        _ => None,
    }
}

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    let u = &mut u;
    let version = match args::len(u, 5) {
        0 => nex::Version::V1_0,
        1 => nex::Version::V1_1,
        2 => nex::Version::V1_2,
        _ => nex::Version::V1_3,
    };
    let mut program = nex::Nex {
        version,
        ram_required: args::num(u),
        border: args::num(u),
        sp: args::num(u),
        pc: args::num(u),
        extra_files: args::num(u),
        loading_bar: args::num(u),
        loading_bar_colour: args::num(u),
        bank_delay: args::num(u),
        start_delay: args::num(u),
        preserve_next_registers: args::num(u),
        core: args::array(u),
        hires_colour: args::num(u),
        entry_bank: args::num(u),
        file_handle: args::num(u),
        preserve_expansion_bus: args::num(u),
        no_palette: args::flag(u),
        bank_flag: args::num(u),
        palette: block(u, nex::PALETTE_LEN),
        screens: nex::Screens {
            layer2: block(u, nex::LAYER2_LEN),
            ula: block(u, nex::ULA_LEN),
            lores: block(u, nex::DOUBLE_LEN),
            hires: block(u, nex::DOUBLE_LEN),
            hicolour: block(u, nex::DOUBLE_LEN),
        },
        trailing: args::payload(u, 40),
        ..nex::Nex::default()
    };
    if version == nex::Version::V1_3 || args::len(u, 20) == 0 {
        program.extended = nex::Extended {
            checksum: match args::len(u, 2) {
                0 => nex::Checksum::None,
                1 => nex::Checksum::Correct,
                _ => nex::Checksum::Other(args::num(u)),
            },
            command_line: args::num(u),
            command_line_len: args::num(u),
            screen: match args::len(u, 8) {
                0 => block(u, nex::LARGE_LEN).map(nex::LargeScreen::Layer2x320),
                1 => block(u, nex::LARGE_LEN).map(nex::LargeScreen::Layer2x640),
                2 => Some(nex::LargeScreen::Tilemap),
                _ => None,
            },
            copper: block(u, nex::COPPER_LEN),
            tilemap: args::array(u),
            loading_bar_y: args::num(u),
        };
    }
    for _ in 0..args::len(u, 3) {
        let bank = args::len(u, usize::from(nex::BANKS)) as u8;
        if let Some(data) = block(u, nex::BANK_LEN) {
            program.banks.insert(bank, data);
        }
    }
    let count: u8 = args::num(u);
    if args::flag(u) && usize::from(count) != program.banks.len() {
        program.bank_count = Some(count);
    }
    if program.banks.is_empty() {
        // Nothing in the file says what it would have been.
        program.bank_flag = 1;
    }
    if let Ok(bytes) = tap!(program.encode()) {
        if let nex::Checksum::Other(sum) = program.extended.checksum
            && nex::checksum(&bytes) == Some(sum)
        {
            program.extended.checksum = nex::Checksum::Correct;
        }
        assert_eq!(nex::Nex::parse(&bytes), Ok(program));
    }
});
