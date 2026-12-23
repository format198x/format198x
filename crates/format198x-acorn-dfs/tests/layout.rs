//! What is refused, and the edges of what is accepted.

use format198x_acorn_dfs::{
    Boot, EIGHTY_TRACKS, Error, FORTY_TRACKS, File, MOST_FILES, Side, join_sides, split_sides,
};

fn file(name: &str, length: usize) -> File {
    File {
        directory: b'$',
        name: name.as_bytes().to_vec(),
        load_address: 0xffff_1900,
        execution_address: 0xffff_1900,
        locked: false,
        data: (0..length).map(|i| (i % 253) as u8).collect(),
    }
}

fn side(files: Vec<File>) -> Side {
    Side {
        files,
        ..Side::new(FORTY_TRACKS)
    }
}

fn read_back(side: &Side) {
    let image = side.write().expect("writes");
    assert_eq!(Side::read(&image).as_ref(), Ok(side));
}

#[test]
fn sides_read_back_as_written() {
    read_back(&side(vec![]));
    for boot in [Boot::Off, Boot::Load, Boot::Run, Boot::Exec] {
        read_back(&Side {
            title: b"TWELVE CHARS".to_vec(),
            cycle: 0x99,
            boot,
            ..side(vec![
                file("A", 1),
                file("EMPTY", 0),
                file("B", 256),
                file("C", 257),
            ])
        });
    }
    let names: Vec<_> = (0..MOST_FILES).map(|i| format!("F{i}")).collect();
    let mut full = side(names.iter().map(|n| file(n, 300)).collect());
    read_back(&full);
    full.files.push(file("LAST", 1));
    assert_eq!(full.write(), Err(Error::TooManyFiles(32)));
}

#[test]
fn a_file_can_fill_the_side_and_no_more() {
    let room = (800 - 2) * 256;
    let mut all = Side {
        files: vec![file("BIG", room)],
        ..Side::new(EIGHTY_TRACKS)
    };
    read_back(&all);
    all.files[0].data.push(0);
    assert_eq!(
        all.write(),
        Err(Error::Full {
            needed: 801,
            sectors: 800
        })
    );
}

#[test]
fn addresses_keep_their_top_bits() {
    for (address, ok) in [
        (0, true),
        (0xffff, true),
        (0x1_2345, true),
        (0x2_ffff, true),
        (0x3_0000, false),
        (0xffff_0000, true),
        (0xffff_ffff, true),
        (0xfffe_1900, false),
        (0x0100_0000, false),
    ] {
        for which in 0..2 {
            let mut one = side(vec![file("A", 1)]);
            if which == 0 {
                one.files[0].load_address = address;
            } else {
                one.files[0].execution_address = address;
            }
            if ok {
                read_back(&one);
            } else {
                assert_eq!(one.write(), Err(Error::BadAddress(address)));
            }
        }
    }
}

#[test]
fn names_the_catalogue_cannot_hold_are_refused() {
    for (name, ok) in [
        ("!BOOT", true),
        ("SEVENCH", true),
        ("EIGHTCHR", false),
        ("", false),
        ("Arc3.0", true),
        ("EAG#1", true),
        ("A B", true),
        ("A ", false),
    ] {
        assert_eq!(side(vec![file(name, 1)]).write().is_ok(), ok, "{name}");
    }
    let mut odd = side(vec![file("A", 1)]);
    odd.files[0].directory = 0xa4;
    assert!(matches!(odd.write(), Err(Error::BadName(_))));
    odd.files[0].directory = b'.';
    read_back(&odd);

    let twice = side(vec![file("Game", 1), file("GAME", 1)]);
    assert_eq!(twice.write(), Err(Error::SameName("$.GAME".to_owned())));
    let mut apart = twice;
    apart.files[1].directory = b'A';
    read_back(&apart);
}

#[test]
fn titles_and_sizes_that_do_not_fit_are_refused() {
    let titled = |title: &[u8]| Side {
        title: title.to_vec(),
        ..side(vec![])
    };
    let long = titled(b"THIRTEEN CHAR").write();
    assert_eq!(long, Err(Error::LongTitle("THIRTEEN CHAR".to_owned())));
    read_back(&titled(b"\x86LOGOTEXT"));
    for (sectors, ok) in [
        (1, false),
        (2, true),
        (702, true),
        (1023, true),
        (1024, false),
    ] {
        assert_eq!(Side::new(sectors).write().is_ok(), ok, "{sectors}");
    }
}

#[test]
fn images_may_stop_after_the_last_file_but_not_before() {
    let one = side(vec![file("A", 300)]);
    let image = one.write().expect("writes");
    assert_eq!(Side::read(&image[..512 + 300]), Ok(one));
    assert_eq!(
        Side::read(&image[..512 + 299]),
        Err(Error::BadPlace {
            file: "$.A".to_owned(),
            sector: 2,
            length: 300
        })
    );
    assert_eq!(Side::read(&image[..511]), Err(Error::TooShort(511)));
}

#[test]
fn images_that_are_not_dfs_discs_are_refused() {
    let image = side(vec![file("A", 1)]).write().expect("writes");
    let change = |at: usize, value: u8| {
        let mut bad = image.clone();
        bad[at] = value;
        Side::read(&bad)
    };
    assert_eq!(change(256 + 5, 9), Err(Error::BadCount(9)));
    let sizeless = [&image[..256 + 6], &[0, 0], &image[256 + 8..]].concat();
    assert_eq!(Side::read(&sizeless), Err(Error::BadSize(0)));
    assert!(matches!(
        change(256 + 15, 1),
        Err(Error::BadPlace { sector: 1, .. })
    ));
    assert!(Side::read(&[0xff; 204_800]).is_err());
}

#[test]
fn two_sides_share_an_image_a_track_at_a_time() {
    let a = side(vec![file("A", 6000)]).write().expect("writes");
    let b = side(vec![file("B", 9000)]).write().expect("writes");
    let dsd = join_sides(&a, &b);
    assert_eq!(dsd.len(), 204_800);
    assert_eq!(dsd[2560..5120], b[..2560], "side 2's first track is second");
    assert_eq!(split_sides(&dsd), [a.clone(), b]);
    // A side cut short is filled out.
    let [first, second] = split_sides(&join_sides(&a, &a[..600]));
    assert_eq!(first, a);
    assert_eq!(second[..600], a[..600]);
    assert_eq!(split_sides(&[]), [vec![], vec![]]);
}
