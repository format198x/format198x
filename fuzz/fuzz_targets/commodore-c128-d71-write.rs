#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

/// Follows a file's sector chain by hand, through the public `read_sector`.
fn chain(image: &[u8], mut track: u8, mut sector: u8) -> Vec<u8> {
    use format198x_commodore_c128_d71 as d71;
    let mut out = Vec::new();
    for _ in 0..4000 {
        let block = d71::read_sector(image, track, sector).expect("chain sector reads");
        if block[0] == 0 {
            // Last block: byte 1 is the index of the last used byte.
            out.extend_from_slice(&block[2..=usize::from(block[1])]);
            return out;
        }
        out.extend_from_slice(&block[2..]);
        (track, sector) = (block[0], block[1]);
    }
    panic!("file chain does not end");
}

fuzz_target!(|data: &[u8]| {
    use format198x_commodore_c128_d71 as d71;
    let mut u = Unstructured::new(data);
    let disk_name = args::alnum_name(&mut u, 18);
    let disk_id = args::alnum_name(&mut u, 3);
    let count = args::len(&mut u, 12);
    let mut files = Vec::new();
    for _ in 0..count {
        let name = args::alnum_name(&mut u, 18);
        let size = if args::flag(&mut u) { 3000 } else { 340_000 };
        let data = args::payload(&mut u, size);
        files.push(d71::D71Program {
            name,
            data,
            blocks: args::num(&mut u),
        });
    }
    let mastered = tap!(d71::master(&disk_name, &disk_id, &files));
    // Documented (master `# Errors`): a name that ends in a space reads back trimmed, so it is
    // refused (as InvalidName, unless another limit, such as a full disk, is hit first).
    let trailing_space = disk_name.ends_with(' ') || files.iter().any(|f| f.name.ends_with(' '));
    if trailing_space {
        assert!(
            mastered.is_err(),
            "a name ending in a space must be refused"
        );
    }
    if let Ok(image) = mastered {
        let dir = d71::parse_directory(&image).expect("mastered image has a readable directory");
        // The docs: names are 16 characters, A-Z a-z 0-9 and space, padded with 0xA0.
        assert_eq!(dir.disk_id, disk_id, "disk id reads back");
        assert_eq!(dir.entries.len(), files.len(), "entry count");
        for (entry, file) in dir.entries.iter().zip(&files) {
            assert_eq!(entry.name, file.name, "file name reads back");
            assert_eq!(entry.file_type, d71::D71FileType::Prg);
            assert!(entry.closed, "entry is closed");
            let bytes = chain(&image, entry.start_track, entry.start_sector);
            assert_eq!(bytes, file.data, "file data reads back");
            assert_eq!(
                usize::from(entry.blocks),
                file.data.len().div_ceil(254).max(1),
                "block count"
            );
        }
        assert_eq!(dir.disk_name, disk_name, "disk name reads back");
        if let Some(first) = files.first() {
            let program = d71::extract_first_prg(&image).expect("first PRG extracts");
            assert_eq!(program.data, first.data);
            assert_eq!(program.name, first.name);
        }
    }

    // write_sector on an arbitrary-sized buffer.
    let size = match args::len(&mut u, 3) {
        0 => 349_696,
        1 => 351_062,
        2 => 174_848,
        _ => args::len(&mut u, 400_000),
    };
    let mut image = args::payload(&mut u, size);
    image.resize(size, 0);
    let track: u8 = args::num(&mut u);
    let sector: u8 = args::num(&mut u);
    let mut block = [0xA5u8; 256];
    let fill = args::payload(&mut u, 256);
    block[..fill.len()].copy_from_slice(&fill);
    let before = image.clone();
    let result = tap!(d71::write_sector(&mut image, track, sector, &block));
    if result.is_ok() {
        assert_eq!(d71::read_sector(&image, track, sector), Ok(&block[..]));
    } else {
        assert_eq!(image, before, "a failed write left the image untouched");
    }
});
