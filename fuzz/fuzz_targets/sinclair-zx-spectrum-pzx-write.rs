#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_pzx as pzx;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// A DATA block payload that is well formed, so the encoder sees real data blocks.
fn data_payload(u: &mut Unstructured<'_>) -> Vec<u8> {
    let bits = args::len(u, 400) as u32;
    let high = if args::flag(u) { 1u32 << 31 } else { 0 };
    let (p0, p1) = (args::len(u, 4) as u8, args::len(u, 4) as u8);
    let mut out = (bits | high).to_le_bytes().to_vec();
    out.extend_from_slice(&args::num::<u16>(u).to_le_bytes());
    out.push(p0);
    out.push(p1);
    out.extend(
        args::payload(u, usize::from(p0) * 2 + usize::from(p1) * 2)
            .iter()
            .cycle()
            .take((usize::from(p0) + usize::from(p1)) * 2),
    );
    out.extend(
        args::payload(u, bits.div_ceil(8) as usize)
            .iter()
            .cycle()
            .take(bits.div_ceil(8) as usize),
    );
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(blocks) = tap!(pzx::decode(rest)) {
            let bytes = pzx::encode(&blocks).expect("decoded blocks re-encode");
            assert_eq!(bytes, rest, "decode then encode changed the file");
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let tags: [[u8; 4]; 7] = [
        *b"PULS", *b"DATA", *b"PAUS", *b"BRWS", *b"STOP", *b"TEXT", *b"PZXT",
    ];
    // Payload storage first: blocks borrow it.
    let mut specs: Vec<([u8; 4], Vec<u8>)> = Vec::new();
    let mut header = vec![1u8, args::num(&mut u)];
    header.extend(args::payload(&mut u, 40));
    if args::len(&mut u, 15) == 0 {
        header[0] = args::num(&mut u);
    }
    specs.push((*b"PZXT", header));
    for _ in 0..args::len(&mut u, 6) {
        let tag = tags[args::len(&mut u, 6)];
        let payload = if &tag == b"DATA" && args::len(&mut u, 3) != 0 {
            data_payload(&mut u)
        } else {
            // Any bytes; a prefix that frames is picked below.
            args::payload(&mut u, 60)
        };
        specs.push((tag, payload));
    }
    let mut blocks = Vec::new();
    for (tag, payload) in &specs {
        // Take the longest prefix the block type accepts.
        for n in (0..=payload.len()).rev() {
            if let Ok(block) = tap!(pzx::Block::new(*tag, &payload[..n])) {
                assert_eq!((block.tag(), block.payload()), (*tag, &payload[..n]));
                blocks.push(block);
                break;
            }
        }
    }
    // Sometimes drop the header block: the encoder must refuse.
    if args::len(&mut u, 7) == 0 && !blocks.is_empty() {
        blocks.remove(0);
    }
    if let Ok(bytes) = tap!(pzx::encode(&blocks)) {
        let back = pzx::decode(&bytes).expect("the crate's own PZX decodes");
        assert_eq!(back, blocks);
        // Pulses and data must iterate without panicking.
        for block in &back {
            match block.kind() {
                pzx::Kind::Pulses(p) => {
                    probe!(p.runs().count());
                }
                pzx::Kind::Data(d) => {
                    probe!(d.bits().count());
                    probe!(d.symbol(false).len() + d.symbol(true).len());
                }
                _ => {}
            }
        }
    } else {
        assert!(blocks.first().map(|b| b.tag()) != Some(*b"PZXT"));
    }
});
