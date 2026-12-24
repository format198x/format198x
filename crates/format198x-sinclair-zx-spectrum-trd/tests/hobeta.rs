use format198x_sinclair_zx_spectrum_trd::hobeta_header;

/// The headers SjASMPlus 1.24.0's `SAVEHOB` wrote.
#[test]
fn a_hobeta_header_has_the_directory_entry_and_a_checksum() {
    for (entry, checksum) in [
        (b"name    C\x00\x80\x05\x00\x01", [0x53, 0xED]),
        (b"prog    B\x05\x00\x05\x00\x01", [0xEE, 0x87]),
        (b"verylongC\x00\x80\x2C\x01\x02", [0xD1, 0x6C]),
        (b"n       C\x00\x40\x01\xBF\xC0", [0xBA, 0x54]),
    ] {
        let hobeta = hobeta_header(entry);
        assert_eq!(hobeta[..13], entry[..13]);
        assert_eq!(hobeta[13..15], [0, entry[13]]);
        assert_eq!(hobeta[15..], checksum);
    }
}
