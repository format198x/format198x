#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_nintendo_famicom_fds as fds;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// A side laid out as the drive reads it: disk info, file amount, then headers and data.
fn side(u: &mut Unstructured<'_>) -> Vec<u8> {
    let mut out = vec![1u8];
    out.extend_from_slice(&fds::DISK_SIGNATURE);
    out.extend(args::exact(u, 41));
    out.push(2);
    let files = args::len(u, 4);
    out.push(files as u8);
    for n in 0..files {
        let size = args::len(u, 300);
        let mut header = args::exact(u, 16);
        header[0] = 3;
        header[13..15].copy_from_slice(&(size as u16).to_le_bytes());
        header[1] = n as u8;
        out.extend_from_slice(&header);
        out.push(4);
        out.extend(args::exact(u, size));
    }
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(fds::parse(rest)) {
            let sides: Vec<&[u8]> = image.sides.iter().map(|s| s.bytes).collect();
            let bytes = fds::write(&sides, image.has_header).expect("parsed sides write");
            let again = fds::parse(&bytes).expect("re-written FDS parses");
            assert_eq!(again, image);
            for side in &image.sides {
                let scan = side.scan();
                for block in &scan.blocks {
                    probe!(block.disk_info());
                    probe!(block.file_amount());
                    probe!(block.file_header());
                    probe!(block.file_data().map(<[u8]>::len));
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let count = if args::len(&mut u, 31) == 0 {
        256
    } else {
        args::len(&mut u, 3)
    };
    let mut sides: Vec<Vec<u8>> = Vec::new();
    for _ in 0..count {
        sides.push(match args::len(&mut u, 5) {
            0 => {
                let n = fds::SIDE_LEN + args::len(&mut u, 2);
                args::exact(&mut u, n)
            }
            1 => {
                let n = args::len(&mut u, 100);
                args::exact(&mut u, n)
            }
            _ => side(&mut u),
        });
    }
    let header = args::flag(&mut u);
    let written = tap!(fds::write(&sides, header));
    // An image with no sides is one `parse` rejects, so `write` must refuse it.
    if sides.is_empty() {
        assert_eq!(written, Err(fds::FdsError::NoSides));
        return;
    }
    // Without a header, a first side that starts like one cannot be told apart.
    if !header
        && sides[0].starts_with(&fds::HEADER_MAGIC)
        && sides.iter().all(|side| side.len() <= fds::SIDE_LEN)
    {
        assert_eq!(written, Err(fds::FdsError::SideLooksLikeHeader));
        return;
    }
    let Ok(bytes) = written else {
        return;
    };
    let image = fds::parse(&bytes).expect("the crate's own FDS parses");
    assert_eq!(image.has_header, header);
    assert_eq!(image.sides.len(), sides.len());
    for (read, sent) in image.sides.iter().zip(&sides) {
        // Documented layout: each side is padded with zeros to 65,500 bytes.
        assert_eq!(read.bytes.len(), fds::SIDE_LEN);
        assert_eq!(&read.bytes[..sent.len()], &sent[..]);
        assert!(read.bytes[sent.len()..].iter().all(|&b| b == 0));
        let scan = read.scan();
        probe!(scan.blocks.len());
    }
});
