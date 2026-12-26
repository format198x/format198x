use format198x_atari_st_degas::{Cycle, Direction, Error, Resolution, SCREEN_LEN, decode};

/// A screen whose bytes all differ from their neighbours.
fn screen() -> Vec<u8> {
    let mut seed = 1_u32;
    (0..SCREEN_LEN)
        .map(|i| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            // Runs as well as noise, so that packing has something to do.
            if i / 96 % 3 == 0 {
                0xAA
            } else {
                (seed >> 16) as u8
            }
        })
        .collect()
}

fn header(mode: u16) -> Vec<u8> {
    let palette = (0..16).map(|i| i * 0x111);
    std::iter::once(mode)
        .chain(palette)
        .flat_map(u16::to_be_bytes)
        .collect()
}

/// Pack a screen as DEGAS Elite does: a line's planes in turn, each by itself.
fn pack(screen: &[u8], planes: usize, row: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for line in screen.chunks(planes * row) {
        for plane in 0..planes {
            let bytes: Vec<u8> = (0..row)
                .map(|x| line[x / 2 * 2 * planes + plane * 2 + x % 2])
                .collect();
            for run in bytes.chunk_by(|a, b| a == b) {
                if run.len() > 1 {
                    out.extend([(257 - run.len()) as u8, run[0]]);
                } else {
                    out.extend([0, run[0]]);
                }
            }
        }
    }
    out
}

const TRAILER: [u16; 16] = [1, 0, 8, 0, 14, 1, 15, 0, 2, 1, 0, 1, 128, 0, 98, 0];

#[test]
fn reads_a_plain_picture_in_each_mode() {
    for (mode, resolution, width, height, planes) in [
        (0, Resolution::Low, 320, 200, 4),
        (1, Resolution::Medium, 640, 200, 2),
        (2, Resolution::High, 640, 400, 1),
    ] {
        let mut file = header(mode);
        file.extend(screen());
        let picture = decode(&file).expect("reads");
        assert_eq!(picture.resolution, resolution);
        assert_eq!((resolution.width(), resolution.height()), (width, height));
        assert_eq!(resolution.planes(), planes);
        assert_eq!(picture.palette[15], 0xFFF);
        assert_eq!(picture.screen, screen());
        assert_eq!(picture.cycles, None);
        assert!(!picture.compressed);
        assert_eq!(picture.pixels().len(), width * height);
        assert_eq!(picture.colour_index(width, 0), None);
        assert_eq!(picture.colour_index(0, height), None);
    }
}

#[test]
fn a_pixel_takes_a_bit_from_each_plane() {
    let mut file = header(0);
    file.extend([0; SCREEN_LEN]);
    // Line 1, the second group of 16 pixels, its tenth pixel: planes 0 and 3.
    let group = 34 + 160 + 8;
    file[group + 1] = 0x40;
    file[group + 7] = 0x40;
    let picture = decode(&file).expect("reads");
    assert_eq!(picture.colour_index(25, 1), Some(0b1001));
    assert_eq!(picture.pixels().iter().filter(|&&p| p != 0).count(), 1);
}

#[test]
fn a_compressed_picture_matches_the_plain_one() {
    for (mode, planes, row) in [(0x8000, 4, 40), (0x8001, 2, 80), (0x8002, 1, 80)] {
        let mut file = header(mode);
        file.extend(pack(&screen(), planes, row));
        file.extend(TRAILER.iter().flat_map(|word| word.to_be_bytes()));
        let picture = decode(&file).expect("reads");
        assert!(picture.compressed);
        assert!(picture.screen == screen(), "{mode:X}");
        assert!(picture.cycles.is_some());
    }
}

#[test]
fn reads_the_colour_cycles() {
    let mut file = header(0);
    file.extend(screen());
    file.extend(TRAILER.iter().flat_map(|word| word.to_be_bytes()));
    // Padding, as a file that came by modem has.
    file.extend([0x1A; 62]);
    let cycles = decode(&file).expect("reads").cycles.expect("has cycles");
    let right = Cycle {
        first: 1,
        last: 14,
        direction: Direction::Right,
        delay: 128,
    };
    assert_eq!(cycles[0], right);
    assert_eq!(cycles[1].direction, Direction::Off);
    assert_eq!(cycles[2].direction, Direction::Left);
    assert_eq!((cycles[0].sixtieths(), cycles[2].sixtieths()), (0, 30));
}

#[test]
fn padding_is_not_taken_for_cycles() {
    let mut file = header(0);
    file.extend(screen());
    file.extend([0x1A; 94]);
    assert_eq!(decode(&file).expect("reads").cycles, None);
}

#[test]
fn refuses_what_it_cannot_read() {
    assert_eq!(decode(&[]), Err(Error::NotDegas));
    assert_eq!(decode(&header(3)), Err(Error::NotDegas));
    assert_eq!(decode(&header(0)[..20]), Err(Error::Truncated));
    assert_eq!(decode(&header(0)), Err(Error::Truncated));
    assert_eq!(decode(&header(0x8000)), Err(Error::Truncated));
    let mut over = header(0x8000);
    // 41 bytes in a 40-byte line.
    over.extend([216, 7]);
    assert_eq!(decode(&over), Err(Error::BadRun));
}

#[test]
fn every_cut_is_an_error_and_not_a_panic() {
    let mut file = header(0x8000);
    file.extend(pack(&screen(), 4, 40));
    for length in (0..file.len()).step_by(97) {
        assert!(decode(&file[..length]).is_err());
    }
}
