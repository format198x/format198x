#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_dragon_data_dragon_pak as pak;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(pak::parse_dragon_pak(rest)) {
            if let Ok(bytes) = tap!(pak::encode_dragon_pak(&image)) {
                let again = pak::parse_dragon_pak(&bytes).expect("re-encoded cartridge parses");
                assert_eq!(again.rom, image.rom);
            } else {
                // Only a headered file is refused: nothing else may go wrong on a parsed image.
                assert!(image.header_offset != 0 || image.rom.len() <= 256);
            }
        }
        if let Ok(snapshot) = tap!(pak::parse_pcdragon_snapshot(rest)) {
            // The load address 0xFFF5 is the compression marker, so an uncompressed snapshot at
            // that address would be misread: the writer must refuse it.
            if snapshot.load_address == 0xFFF5 {
                assert_eq!(
                    pak::encode_pcdragon_snapshot(&snapshot),
                    Err(pak::DragonPakEncodeError::CompressionMarkerAddress)
                );
                return;
            }
            if let Ok(bytes) = tap!(pak::encode_pcdragon_snapshot(&snapshot)) {
                let again =
                    pak::parse_pcdragon_snapshot(&bytes).expect("re-encoded snapshot parses");
                assert_eq!(again.ram, snapshot.ram);
                assert_eq!(again.load_address, snapshot.load_address);
                assert_eq!(again.registers, snapshot.registers);
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let size = match args::len(&mut u, 8) {
        0 => pak::MAX_CART_ROM_SIZE + 1,
        1 => 0,
        2 => 256 * args::len(&mut u, 8) + 1 + args::len(&mut u, 254),
        _ => 256 * args::len(&mut u, 40),
    };
    let rom = args::exact(&mut u, size);
    let image = pak::DragonPakImage {
        kind: if args::flag(&mut u) {
            pak::DragonCartridgeKind::Rom
        } else {
            pak::DragonCartridgeKind::GamesMaster
        },
        header_offset: args::len(&mut u, 300),
        rom: rom.clone().into(),
    };
    if let Ok(bytes) = tap!(pak::encode_dragon_pak(&image)) {
        assert_eq!(bytes, rom, "a cartridge is written without any header");
        let back = pak::parse_dragon_pak(&bytes).expect("the crate's own cartridge parses");
        assert_eq!(back.rom, image.rom);
        assert_eq!(back.header_offset, 0);
    }
    // PC-Dragon snapshot.
    let ram_len = match args::len(&mut u, 6) {
        0 => 0,
        1 => 0x10001,
        2 => 0x10000,
        _ => args::len(&mut u, 5000),
    };
    let ram = args::exact(&mut u, ram_len);
    let snapshot = pak::PcDragonSnapshot {
        ram: ram.clone().into(),
        load_address: args::num(&mut u),
        registers: pak::PcDragonRegisters {
            pc: args::num(&mut u),
            x: args::num(&mut u),
            y: args::num(&mut u),
            u: args::num(&mut u),
            s: args::num(&mut u),
            dp: args::num(&mut u),
            b: args::num(&mut u),
            a: args::num(&mut u),
            cc: args::num(&mut u),
        },
        peripherals: args::flag(&mut u).then(|| pak::PcDragonPeripherals {
            ff02: args::num(&mut u),
            ff03: args::num(&mut u),
            ff22: args::num(&mut u),
        }),
        display_base: args::flag(&mut u).then(|| args::num(&mut u)),
    };
    match tap!(pak::encode_pcdragon_snapshot(&snapshot)) {
        Ok(bytes) => {
            let back =
                pak::parse_pcdragon_snapshot(&bytes).expect("the crate's own snapshot parses");
            assert_eq!(back.ram, snapshot.ram);
            assert_eq!(back.load_address, snapshot.load_address);
            assert_eq!(back.registers, snapshot.registers);
            // Documented: absent peripherals read back as zeros. The display base is stored in
            // 256-byte units, so its low byte does not survive.
            let p = snapshot.peripherals.unwrap_or(pak::PcDragonPeripherals {
                ff02: 0,
                ff03: 0,
                ff22: 0,
            });
            assert_eq!(back.peripherals, Some(p));
            assert_eq!(
                back.display_base,
                Some(snapshot.display_base.unwrap_or(0) & 0xFF00)
            );
        }
        Err(error) => {
            if ram_len == 0 || ram_len > 0x10000 {
                assert!(matches!(
                    error,
                    pak::DragonPakEncodeError::BadRamLength { .. }
                ));
            } else {
                assert_eq!(snapshot.load_address, 0xFFF5);
                assert_eq!(error, pak::DragonPakEncodeError::CompressionMarkerAddress);
            }
        }
    }
});
