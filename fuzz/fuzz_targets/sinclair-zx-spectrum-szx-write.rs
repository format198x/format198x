#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_szx as szx;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use szx::deflate::Level;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(file) = tap!(szx::Szx::parse(rest)) {
            assert_eq!(
                file.encode().as_deref(),
                Ok(rest),
                "parse then encode changed the file"
            );
            probe!(file.z80_registers());
            probe!(file.spectrum_registers());
            probe!(file.ay());
            if let Ok(pages) = tap!(file.ram_pages()) {
                for page in pages {
                    probe!(page.page().map(|p| p.len()));
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut file = szx::Szx::new(
        args::num(&mut u),
        args::num(&mut u),
        args::num(&mut u),
        args::num(&mut u),
    );
    let regs = szx::Z80Registers {
        af: args::num(&mut u),
        bc: args::num(&mut u),
        de: args::num(&mut u),
        hl: args::num(&mut u),
        af_alt: args::num(&mut u),
        bc_alt: args::num(&mut u),
        de_alt: args::num(&mut u),
        hl_alt: args::num(&mut u),
        ix: args::num(&mut u),
        iy: args::num(&mut u),
        sp: args::num(&mut u),
        pc: args::num(&mut u),
        i: args::num(&mut u),
        r: args::num(&mut u),
        iff1: args::flag(&mut u),
        iff2: args::flag(&mut u),
        im: args::num(&mut u),
        timing: szx::Z80Timing {
            cycles_start: args::num(&mut u),
            hold_int_req_cycles: args::num(&mut u),
            flags: args::num(&mut u),
            memptr: args::num(&mut u),
        },
    };
    let spcr = szx::SpectrumRegisters {
        border: args::num(&mut u),
        port_7ffd: args::num(&mut u),
        port_1ffd_or_eff7: args::num(&mut u),
        port_fe: args::num(&mut u),
    };
    let ay = szx::AyBlock {
        flags: args::num(&mut u),
        current_register: args::num(&mut u),
        registers: args::array(&mut u),
    };
    file.chunks.push(szx::Chunk::from_z80_registers(&regs));
    file.chunks.push(szx::Chunk::from_spectrum_registers(&spcr));
    file.chunks.push(szx::Chunk::from_ay(&ay));
    let mut pages = Vec::new();
    for _ in 0..args::len(&mut u, 4) {
        let bank: u8 = args::num(&mut u);
        let len = if args::len(&mut u, 15) == 0 {
            szx::PAGE_LEN + 1
        } else {
            szx::PAGE_LEN
        };
        let page = args::exact(&mut u, len);
        let made = if args::flag(&mut u) {
            szx::Chunk::compressed_ram_page(bank, &page, Level::new(args::len(&mut u, 9) as u8))
        } else {
            szx::Chunk::uncompressed_ram_page(bank, &page)
        };
        match tap!(made) {
            Ok(chunk) => {
                assert_eq!(len, szx::PAGE_LEN);
                pages.push((bank, page));
                file.chunks.push(chunk);
            }
            Err(_) => assert_ne!(len, szx::PAGE_LEN),
        }
    }
    // An unknown chunk; its id must not collide with a known one.
    let mut id: [u8; 4] = args::array(&mut u);
    id[0] = b'X';
    file.chunks.push(szx::Chunk {
        id,
        data: args::payload(&mut u, 50),
    });
    let bytes = file.encode().expect("small files encode");
    let back = szx::Szx::parse(&bytes).expect("the crate's own SZX parses");
    assert_eq!(back, file);
    assert_eq!(back.z80_registers(), Ok(Some(regs)));
    assert_eq!(back.spectrum_registers(), Ok(Some(spcr)));
    assert_eq!(back.ay(), Ok(Some(ay)));
    let read = back.ram_pages().expect("RAM pages read");
    assert_eq!(read.len(), pages.len());
    for (read, (bank, page)) in read.iter().zip(&pages) {
        assert_eq!(read.bank, *bank);
        assert_eq!(read.page().as_deref(), Ok(&page[..]), "page of bank {bank}");
    }
});
