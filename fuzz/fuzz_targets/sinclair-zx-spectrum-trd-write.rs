#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_sinclair_zx_spectrum_trd as trd;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(image) = tap!(trd::decode(rest)) {
            assert_eq!(
                trd::encode(image),
                rest,
                "encode writes the image byte for byte"
            );
            for track in 0..image.geometry().tracks() {
                for side in 0..image.geometry().sides() {
                    for sector in 0..16 {
                        assert!(image.sector(track, side, sector).is_some());
                    }
                }
            }
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let geometry = [
        trd::Geometry::Tracks80DoubleSided,
        trd::Geometry::Tracks40DoubleSided,
        trd::Geometry::Tracks80SingleSided,
        trd::Geometry::Tracks40SingleSided,
    ][args::len(&mut u, 3)];
    let mut label = [b' '; 8];
    let fill = args::payload(&mut u, 8);
    label[..fill.len()].copy_from_slice(&fill);
    let count = if args::len(&mut u, 15) == 0 {
        129
    } else {
        args::len(&mut u, 10)
    };
    let mut headers = Vec::new();
    let mut bodies = Vec::new();
    for _ in 0..count {
        let mut header = [0u8; 14];
        let fill = args::payload(&mut u, 14);
        header[..fill.len()].copy_from_slice(&fill);
        if args::len(&mut u, 15) != 0 {
            header[0] = header[0].max(2);
        }
        header[13] = match args::len(&mut u, 9) {
            0 => args::num(&mut u),
            1 => 255,
            _ => args::len(&mut u, 40) as u8,
        };
        let size = usize::from(header[13]) * 256;
        let mut body = args::payload(&mut u, size);
        body.resize(size, 0);
        if args::len(&mut u, 31) == 0 {
            body.push(0);
        }
        headers.push(header);
        bodies.push(body);
    }
    let files: Vec<_> = headers
        .iter()
        .zip(&bodies)
        .map(|(header, sectors)| trd::File { header, sectors })
        .collect();
    let Ok(bytes) = tap!(trd::pack_files(geometry, label, &files)) else {
        return;
    };
    let image = trd::decode(&bytes).expect("the crate's own TRD decodes");
    assert_eq!(image.geometry(), geometry);
    assert_eq!(trd::encode(image), bytes);
    // Info sector: file count, free sectors, label.
    let info = &bytes[8 * 256..9 * 256];
    assert_eq!(usize::from(info[228]), files.len(), "file count");
    assert_eq!(&info[245..253], &label, "label");
    let used: usize = bodies.iter().map(|b| b.len() / 256).sum();
    let total = bytes.len() / 256;
    let free = u16::from_le_bytes([info[229], info[230]]);
    assert_eq!(usize::from(free), total - 16 - used, "free sector count");
    // Files are contiguous after the first track, and their catalogue entries point at them.
    let mut next = 16;
    for (n, file) in files.iter().enumerate() {
        let entry = &bytes[n * 16..n * 16 + 16];
        assert_eq!(&entry[..14], file.header);
        let at = usize::from(entry[15]) * 16 + usize::from(entry[14]);
        assert_eq!(at, next, "file {n} starts where the last ended");
        assert_eq!(
            &bytes[at * 256..at * 256 + file.sectors.len()],
            file.sectors,
            "file {n}"
        );
        if !file.sectors.is_empty() {
            let sides = usize::from(geometry.sides());
            let track = at / 16 / sides;
            let side = at / 16 % sides;
            let sector = image
                .sector(track as u8, side as u8, (at % 16) as u8)
                .expect("sector in range");
            assert_eq!(&sector[..], &file.sectors[..256]);
        }
        next += file.sectors.len() / 256;
    }
    // Edits keep every file after the one before, up to the free sectors.
    let mut disk = trd::Disk::from(image);
    edit(&mut disk, &mut u);
    let info = disk
        .image()
        .sector(0, 0, 8)
        .expect("the information sector");
    let mut next = 16;
    for entry in disk.entries() {
        assert_eq!(
            usize::from(entry.bytes[15]) * 16 + usize::from(entry.bytes[14]),
            next
        );
        next += usize::from(entry.sectors());
    }
    assert_eq!(disk.entries().count(), usize::from(info[228]), "file count");
    assert_eq!(
        usize::from(info[226]) * 16 + usize::from(info[225]),
        next,
        "first free"
    );
    let free = u16::from_le_bytes([info[229], info[230]]);
    assert_eq!(usize::from(free), total - next, "free sector count");
    // Whatever a damaged disk says of itself, editing it must not panic.
    let mut damaged = disk.image().as_bytes().to_vec();
    for _ in 0..args::len(&mut u, 8) {
        let at = match args::len(&mut u, 2) {
            // An entry's sector count and place, or what is free.
            0 => args::len(&mut u, 12) * 16 + 13 + args::len(&mut u, 2),
            1 => 8 * 256 + 225 + args::len(&mut u, 5),
            _ => args::len(&mut u, 9 * 256 - 1),
        };
        damaged[at] = args::num(&mut u);
    }
    if let Ok(image) = trd::decode(&damaged) {
        edit(&mut trd::Disk::from(image), &mut u);
    }
});

/// Makes up to 12 changes. One that fails leaves the disk as it was.
fn edit(disk: &mut trd::Disk, u: &mut Unstructured<'_>) {
    for _ in 0..args::len(u, 12) {
        let before = disk.clone();
        let index = args::len(u, 12);
        let mut data = args::payload(u, 1500);
        let failed = match args::len(u, 2) {
            0 => {
                let mut header = [b'A'; 14];
                header[13] = data.len().div_ceil(256) as u8;
                if args::len(u, 15) == 0 {
                    data.push(0);
                }
                disk.add(&header, &data).is_err()
            }
            1 => disk.delete(index).is_err(),
            _ => disk.append(index, &data).is_err(),
        };
        if failed {
            assert_eq!(*disk, before, "a failed edit changes nothing");
        }
    }
}
