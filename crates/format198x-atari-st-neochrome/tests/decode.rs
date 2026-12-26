use format198x_atari_st_neochrome::{Cycle, Error, Resolution, SCREEN_LEN, decode};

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

fn file(mode: u16, range: u16, speed: u16) -> Vec<u8> {
    let mut file = vec![0; 128];
    file[2..4].copy_from_slice(&mode.to_be_bytes());
    for i in 0..16_u8 {
        file[4 + usize::from(i) * 2] = i & 7;
    }
    file[48..50].copy_from_slice(&range.to_be_bytes());
    file[50..52].copy_from_slice(&speed.to_be_bytes());
    file.extend(screen());
    file
}

#[test]
fn reads_a_picture_in_each_mode() {
    for (mode, resolution, width, height, planes) in [
        (0, Resolution::Low, 320, 200, 4),
        (1, Resolution::Medium, 640, 200, 2),
        (2, Resolution::High, 640, 400, 1),
    ] {
        let picture = decode(&file(mode, 0, 0)).expect("reads");
        assert_eq!(picture.resolution, resolution);
        assert_eq!(resolution.planes(), planes);
        assert_eq!(picture.palette[7], 0x700);
        assert_eq!(picture.screen, screen());
        assert_eq!(picture.cycle, None);
        assert_eq!(picture.pixels().len(), width * height);
        assert_eq!(picture.colour_index(width, 0), None);
        assert_eq!(picture.colour_index(0, height), None);
    }
}

#[test]
fn a_pixel_takes_a_bit_from_each_plane() {
    let mut bytes = file(0, 0, 0);
    bytes[128..].fill(0);
    // Line 1, the second group of 16 pixels, its tenth pixel: planes 0 and 3.
    let group = 128 + 160 + 8;
    bytes[group + 1] = 0x40;
    bytes[group + 7] = 0x40;
    let picture = decode(&bytes).expect("reads");
    assert_eq!(picture.colour_index(25, 1), Some(0b1001));
    assert_eq!(picture.pixels().iter().filter(|&&p| p != 0).count(), 1);
}

#[test]
fn a_cycle_needs_both_valid_bits() {
    let cycle = |range, speed| decode(&file(0, range, speed)).expect("reads").cycle;
    let left = Cycle {
        first: 8,
        last: 15,
        speed: -5,
    };
    assert_eq!(cycle(0x808F, 0x80FB), Some(left));
    assert_eq!(cycle(0x808F, 0x8003).map(|c| c.speed), Some(3));
    assert_eq!(cycle(0x808F, 0x0003), None);
    assert_eq!(cycle(0x008F, 0x8003), None);
}

#[test]
fn refuses_what_it_cannot_read() {
    let good = file(0, 0, 0);
    assert_eq!(good.len(), 128 + SCREEN_LEN);
    for length in [0, 3] {
        assert_eq!(decode(&good[..length]), Err(Error::NotNeochrome));
    }
    for length in [4, 100, 128, good.len() - 1] {
        assert_eq!(decode(&good[..length]), Err(Error::Truncated));
    }
    assert_eq!(decode(&file(3, 0, 0)), Err(Error::NotNeochrome));
    let mut wrong = good;
    wrong[1] = 1;
    assert_eq!(decode(&wrong), Err(Error::NotNeochrome));
}
