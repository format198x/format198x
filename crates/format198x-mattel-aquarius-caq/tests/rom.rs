//! Tapes the Aquarius's own ROM (revision S2) saved on 2 January 2027, decoded
//! from the levels it wrote to port `$FC` in Emu198x. The program was typed for
//! these tests.

use format198x_mattel_aquarius_caq::{Recording, read_caq, write_caq};

/// `CSAVE"SQUARE"`, of this:
///
/// ```text
/// 10 DIM A(9):FOR I=0 TO 9:A(I)=I*I:NEXT
/// 20 T=0:FOR I=0 TO 9:T=T+A(I):NEXT
/// 30 PRINT "SUM"T
/// ```
#[test]
fn a_program() {
    let image = include_bytes!("fixtures/program.caq");
    let tape = read_caq(image).expect("reads");
    let [Recording::Program { name, data }] = &tape[..] else {
        panic!("{tape:?}");
    };
    assert_eq!(name, b"SQUARE");
    // The first line starts at $3901, and links to the one at $3921.
    assert_eq!(data[..4], [0x21, 0x39, 10, 0]);
    assert!(data.ends_with(b"\x95 \"SUM\"T\0\0\0"));
    assert_eq!(write_caq(&tape).as_deref(), Ok(&image[..]));
}

/// `CSAVE*A`, once the program had filled the array.
#[test]
fn an_array() {
    let image = include_bytes!("fixtures/array.caq");
    let tape = read_caq(image).expect("reads");
    let [Recording::Array(data)] = &tape[..] else {
        panic!("{tape:?}");
    };
    // Ten numbers of four bytes. The last is 81, with its exponent at the end.
    assert_eq!(data.len(), 40);
    assert_eq!(data[36..], [0, 0, 0x22, 0x87]);
    assert_eq!(write_caq(&tape).as_deref(), Ok(&image[..]));
}
