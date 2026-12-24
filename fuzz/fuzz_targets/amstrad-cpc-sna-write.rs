#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_amstrad_cpc_sna as sna;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut u = Unstructured::new(data);
    let u = &mut u;
    // Mostly the two sizes the format allows.
    let len = match args::len(u, 9) {
        0 => args::len(u, 300),
        1 => sna::BANK_LEN + 1,
        2..=5 => 2 * sna::BANK_LEN,
        _ => sna::BANK_LEN,
    };
    let snapshot = sna::Snapshot {
        version: if args::flag(u) {
            sna::Version::V1
        } else {
            sna::Version::V2
        },
        registers: sna::Registers {
            af: args::num(u),
            bc: args::num(u),
            de: args::num(u),
            hl: args::num(u),
            r: args::num(u),
            i: args::num(u),
            iff: args::array(u),
            ix: args::num(u),
            iy: args::num(u),
            sp: args::num(u),
            pc: args::num(u),
            im: args::num(u),
            af_alt: args::num(u),
            bc_alt: args::num(u),
            de_alt: args::num(u),
            hl_alt: args::num(u),
        },
        gate_array: sna::GateArray {
            selected_ink: args::num(u),
            inks: args::array(u),
            configuration: args::num(u),
            ram_configuration: args::num(u),
        },
        crtc: sna::Crtc {
            selected: args::num(u),
            registers: args::array(u),
        },
        upper_rom: args::num(u),
        pio: sna::Pio {
            a: args::num(u),
            b: args::num(u),
            c: args::num(u),
            control: args::num(u),
        },
        psg: sna::Psg {
            selected: args::num(u),
            registers: args::array(u),
        },
        model: args::num(u),
        interrupt: args::num(u),
        modes: args::array(u),
        ram: args::exact(u, len),
        unused_start: args::array(u),
        unused_end: args::array(u),
    };
    match tap!(snapshot.encode()) {
        Ok(bytes) => {
            assert_eq!(bytes.len(), sna::HEADER_LEN + len);
            assert_eq!(sna::Snapshot::parse(&bytes), Ok(snapshot));
        }
        Err(_) => assert!(len != sna::BANK_LEN && len != 2 * sna::BANK_LEN),
    }
});
