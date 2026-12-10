#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_rzx as rzx;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use rzx::deflate::Level;

fn frames(u: &mut Unstructured<'_>) -> Vec<rzx::Frame> {
    let mut out = Vec::new();
    for _ in 0..args::len(u, 40) {
        let size = match args::len(u, 40) {
            0 => 65_535,
            1 => 65_536,
            _ => args::len(u, 6),
        };
        let inputs = if args::len(u, 3) == 0 {
            // Repeat the last frame's inputs: the format stores that as a back reference.
            out.last()
                .map(|f: &rzx::Frame| f.inputs.clone())
                .unwrap_or_default()
        } else {
            args::payload(u, size)
        };
        out.push(rzx::Frame {
            fetch_count: args::num(u),
            inputs,
        });
    }
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(file) = tap!(rzx::Rzx::parse(rest)) {
            // Blocks keep their bytes as stored, so the file writes back unchanged.
            assert_eq!(
                file.encode().as_deref(),
                Ok(rest),
                "parse then encode changed the file"
            );
            for block in &file.blocks {
                match block {
                    rzx::Block::Input(i) => {
                        probe!(i.frames());
                    }
                    rzx::Block::Snapshot(s) => {
                        probe!(s.snapshot());
                    }
                    _ => {}
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let mut blocks = Vec::new();
    let mut expected_frames: Vec<(usize, Vec<rzx::Frame>)> = Vec::new();
    let mut expected_snapshots: Vec<(usize, Vec<u8>)> = Vec::new();
    for _ in 0..args::len(&mut u, 6) {
        match args::len(&mut u, 4) {
            0 => {
                let mut name = [0u8; 20];
                let fill = args::payload(&mut u, 20);
                name[..fill.len()].copy_from_slice(&fill);
                blocks.push(rzx::Block::Creator(rzx::Creator {
                    name,
                    version_major: args::num(&mut u),
                    version_minor: args::num(&mut u),
                    custom: args::payload(&mut u, 30),
                }));
            }
            1 => {
                let data = args::payload(&mut u, 5000);
                let ext: [u8; 4] = args::num(&mut u);
                let level = Level::new(args::len(&mut u, 9) as u8);
                let made = if args::flag(&mut u) {
                    rzx::SnapshotBlock::embedded(ext, data.clone())
                } else {
                    rzx::SnapshotBlock::compressed(ext, &data, level)
                };
                let block = tap!(made).expect("a small snapshot fits");
                assert_eq!(
                    block.snapshot().as_deref(),
                    Ok(&data[..]),
                    "snapshot reads back"
                );
                expected_snapshots.push((blocks.len(), data));
                blocks.push(rzx::Block::Snapshot(block));
            }
            2 => {
                let list = frames(&mut u);
                let ticks: u32 = args::num(&mut u);
                let made = if args::flag(&mut u) {
                    rzx::InputBlock::from_frames(ticks, &list)
                } else {
                    rzx::InputBlock::from_frames_compressed(ticks, &list, Level::new(6))
                };
                match tap!(made) {
                    Ok(block) => {
                        assert_eq!(block.frame_count as usize, list.len());
                        assert_eq!(block.tstate_counter, ticks);
                        assert_eq!(block.frames().as_ref(), Ok(&list), "frames read back");
                        expected_frames.push((blocks.len(), list));
                        blocks.push(rzx::Block::Input(block));
                    }
                    Err(e) => {
                        // Only an input run that cannot be counted in 16 bits may be refused.
                        assert_eq!(e, rzx::RzxError::TooLong);
                        assert!(list.iter().any(|f| f.inputs.len() >= 0xFFFF));
                    }
                }
            }
            _ => {
                let id = [0x20u8, 0x21, 0x31, 0x40, 0xFF][args::len(&mut u, 4)];
                blocks.push(rzx::Block::Other {
                    id,
                    payload: args::payload(&mut u, 100),
                });
            }
        }
    }
    let file = rzx::Rzx {
        major: args::num(&mut u),
        minor: args::num(&mut u),
        flags: args::num(&mut u),
        blocks,
    };
    let bytes = file.encode().expect("small files encode");
    let back = rzx::Rzx::parse(&bytes).expect("the crate's own RZX parses");
    assert_eq!(back, file);
    for (at, list) in expected_frames {
        let rzx::Block::Input(block) = &back.blocks[at] else {
            panic!("block kind")
        };
        assert_eq!(block.frames().as_ref(), Ok(&list));
    }
    for (at, data) in expected_snapshots {
        let rzx::Block::Snapshot(block) = &back.blocks[at] else {
            panic!("block kind")
        };
        assert_eq!(block.snapshot().as_deref(), Ok(&data[..]));
    }
    // The stream helpers on their own.
    let list = frames(&mut u);
    if let Ok(stream) = tap!(rzx::encode_frames(&list)) {
        assert_eq!(
            rzx::decode_frames(&stream, list.len() as u32).as_ref(),
            Ok(&list)
        );
    }
});
