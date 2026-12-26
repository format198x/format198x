//! Disks made by other software, and disks made here.

use format198x_fat12::{Disk, Error, File, Layout, SECTOR_LENGTH};

const MSX: &[u8] = include_bytes!("fixtures/msx-rom.img");
const MACOS: &[u8] = include_bytes!("fixtures/macos.img");

fn file<'a>(disk: &'a Disk, name: &str) -> &'a File {
    disk.files
        .iter()
        .find(|f| f.full_name() == name)
        .expect("the file")
}

#[test]
fn reads_a_disk_an_msx_formatted_and_saved_to() {
    let disk = Disk::read(MSX).unwrap();
    assert_eq!(disk.layout, Layout::SINGLE_SIDED_360K);
    let names: Vec<_> = disk.files.iter().map(File::full_name).collect();
    assert_eq!(names, ["HELLO.BAS", "AGAIN.ASC", "MEM.BIN"]);
    assert_eq!(disk.files[0].data[0], 0xFF);
    assert_eq!(disk.files[1].data, b"10 PRINT \"HI\"\r\n\x1a");
    assert_eq!(disk.files[2].data.len(), 0x1007);
    assert_eq!(disk.files[2].data[..5], [0xFE, 0x00, 0xA0, 0xFF, 0xAF]);
}

#[test]
fn an_early_disk_is_known_by_its_file_table() {
    let mut image = MSX.to_vec();
    image[..SECTOR_LENGTH].fill(0);
    let disk = Disk::read(&image).unwrap();
    assert_eq!(disk.files, Disk::read(MSX).unwrap().files);
    assert_eq!(disk.layout, Layout::SINGLE_SIDED_360K);
}

#[test]
fn writing_the_msx_disk_again_gives_the_same_directory_and_files() {
    let disk = Disk::read(MSX).unwrap();
    let image = disk.write().unwrap();
    // The boot sector, both file tables and the directory. The space after the files keeps
    // what the ROM formatted it with.
    let end = 12 * SECTOR_LENGTH;
    assert_eq!(image[..end], MSX[..end]);
}

#[test]
fn reads_a_disk_macos_wrote() {
    let disk = Disk::read(MACOS).unwrap();
    assert_eq!(disk.label.as_ref(), Some(b"TESTDISK   "));
    assert_eq!(
        file(&disk, "README.TXT").data,
        b"Files written by macOS.\r\n"
    );
    assert_eq!(file(&disk, "BIG.BIN").data.len(), 50_000);
    assert!(file(&disk, "EMPTY.DAT").data.is_empty());
    assert_eq!(file(&disk, "LONGFI~4.TXT").data, [b'x'; 600]);
    assert!(disk.folders.contains(b"SUB        "));
    assert_eq!(
        disk.write(),
        Err(Error::Folder(
            String::from_utf8_lossy(&disk.folders[0]).trim_end().into()
        ))
    );
}

#[test]
fn every_format_holds_what_it_says() {
    for (layout, kilobytes, free) in [
        (Layout::SINGLE_SIDED_360K, 360, 362_496),
        (Layout::DOUBLE_SIDED_720K, 720, 730_112),
        (Layout::SINGLE_SIDED_320K, 320, 322_560),
        (Layout::DOUBLE_SIDED_640K, 640, 649_216),
        (Layout::SINGLE_SIDED_180K, 180, 179_712),
        (Layout::DOUBLE_SIDED_360K, 360, 362_496),
        (Layout::SINGLE_SIDED_160K, 160, 160_256),
        (Layout::DOUBLE_SIDED_320K, 320, 322_560),
    ] {
        assert_eq!(layout.capacity(), free);
        let mut disk = Disk::new(layout);
        let data: Vec<u8> = (0..free).map(|i| (i % 251) as u8).collect();
        disk.files.push(File::new("FULL.BIN", data).unwrap());
        let image = disk.write().unwrap();
        assert_eq!(image.len(), kilobytes * 1024);
        assert_eq!(Disk::read(&image).as_ref(), Ok(&disk));
        disk.files.push(File::new("MORE.BIN", vec![1]).unwrap());
        assert_eq!(disk.write(), Err(Error::Full("MORE.BIN".into())));
    }
}

#[test]
fn keeps_the_callers_boot_code_and_label() {
    let mut disk = Disk::new(Layout::DOUBLE_SIDED_720K);
    disk.boot[..3].copy_from_slice(&[0xEB, 0xFE, 0x90]);
    disk.boot[30] = 0xC9;
    disk.label = Some(*b"MY DISK    ");
    disk.files.push(File::new("EMPTY", Vec::new()).unwrap());
    let image = disk.write().unwrap();
    assert_eq!(image[30], 0xC9);
    assert_eq!(image[11..13], [0, 2]);
    assert_eq!(Disk::read(&image), Ok(disk));
}

#[test]
fn reads_an_atari_st_boot_sector_with_gaps() {
    // Reserved sectors, tables and media are all zero on some disks.
    let mut image = MSX.to_vec();
    image[14] = 0;
    image[16] = 0;
    image[21] = 0;
    let disk = Disk::read(&image).unwrap();
    assert_eq!(disk.files, Disk::read(MSX).unwrap().files);
    assert_eq!((disk.layout.reserved_sectors, disk.layout.tables), (1, 2));
}

#[test]
fn a_first_letter_of_e5_survives() {
    let mut disk = Disk::new(Layout::SINGLE_SIDED_360K);
    let mut odd = File::new("X.DAT", vec![7]).unwrap();
    odd.name[0] = 0xE5;
    disk.files.push(odd);
    let image = disk.write().unwrap();
    assert_eq!(image[5 * SECTOR_LENGTH], 0x05);
    assert_eq!(Disk::read(&image).as_ref(), Ok(&disk));
    assert_eq!(disk.files[0].full_name(), "\\xe5.DAT");
}

#[test]
fn refuses_what_the_directory_cannot_hold() {
    for name in [
        "",
        ".BAS",
        "NINELETTE",
        "A.LONG",
        "lower.bas",
        "A.B.C",
        "A B",
        "É",
    ] {
        assert_eq!(File::new(name, vec![]), Err(Error::BadName(name.into())));
    }
    let mut disk = Disk::new(Layout::SINGLE_SIDED_180K);
    let a = File::new("A", vec![]).unwrap();
    disk.files = vec![a.clone(), a.clone()];
    assert_eq!(disk.write(), Err(Error::DuplicateName("A".into())));
    disk.files = vec![File {
        attributes: 0x10,
        ..a
    }];
    assert_eq!(disk.write(), Err(Error::NotAFile("A".into())));
    disk.files = (0..65)
        .map(|i| File::new(&format!("F{i}"), vec![]).unwrap())
        .collect();
    assert_eq!(
        disk.write(),
        Err(Error::TooManyFiles {
            files: 65,
            limit: 64
        })
    );
}

#[test]
fn a_file_that_is_not_all_there_is_an_error() {
    let damaged = Err(Error::DamagedFile("MEM.BIN".into()));
    assert_eq!(Disk::read(&MSX[..12 * 512 + 6 * 1024]), damaged);
    // End MEM.BIN's chain after its first cluster.
    let mut image = MSX.to_vec();
    image[SECTOR_LENGTH + 6] = 0xFF;
    image[SECTOR_LENGTH + 7] |= 0x0F;
    assert_eq!(Disk::read(&image), damaged);
    // Claim more than the disk holds.
    let mut image = MSX.to_vec();
    image[5 * SECTOR_LENGTH + 2 * 32 + 31] = 0x7F;
    assert_eq!(Disk::read(&image), damaged);
}

#[test]
fn refuses_what_is_not_a_disk() {
    assert_eq!(Disk::read(&[]), Err(Error::TooShort));
    assert_eq!(Disk::read(&[0; 4096]), Err(Error::NotFat12));
    assert_eq!(Disk::read(&MSX[..2048]), Err(Error::TooShort));
}
