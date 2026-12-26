//! Extensions by other authors, whose tables we do not have in source.
//!
//! An extension's code is a command's place in its table. Each entry there takes
//! 4 bytes, the name, what the command takes, and an end mark, made up to an even
//! number. So the names and arguments in a manual can be checked against codes in
//! saved programs. A command is only here if a program that we have read uses it,
//! or if the table itself is published.

use crate::listing::Command;
use crate::listing::Spacing::{Instruction, Tight};
use crate::names::c;

/// TOME, the map system by Aaron Fothergill, normally in slot 7. The names are
/// from its manual, *TOME Series IV* (1991). Codes missing here are unknown.
pub(crate) static TOME: &[Command] = &[
    c(0x0006, "map do", Instruction),
    c(0x0016, "map bank", Instruction),
    c(0x0026, "map view", Instruction),
    c(0x003C, "map left", Instruction),
    c(0x004E, "map right", Instruction),
    c(0x0060, "map top", Instruction),
    c(0x0070, "map bottom", Instruction),
    c(0x0084, "tile size", Instruction),
    c(0x0096, "map tile", Tight),
    c(0x00A8, "map plot", Instruction),
    c(0x00BC, "map x", Tight),
    c(0x00C8, "map y", Tight),
    c(0x00EC, "map brik", Instruction),
    c(0x0110, "paste brik", Instruction),
    c(0x0142, "tile val", Tight),
    c(0x0156, "map scan x", Tight),
    c(0x0172, "map scan y", Tight),
    c(0x018E, "briks", Tight),
    c(0x01DC, "tiny map", Instruction),
    c(0x01F0, "tiny bank", Instruction),
    c(0x0200, "map check", Tight),
];

/// The AMOS Club extension, normally in slot 9. Its source is printed in the
/// AMOS Club Newsletter, issue 5/6. The Club kept that slot for experiments, so
/// a program may have used another extension there.
pub(crate) static AMOS_CLUB: &[Command] = &[
    c(0x0006, "range", Tight),
    c(0x0016, "shuffle", Instruction),
    c(0x0028, "rand", Tight),
];

/// What they take, by slot and code.
pub(crate) static PARAMETERS: &[((u8, u16), &str)] = &[
    ((7, 0x0006), "I0,0"),
    ((7, 0x0016), "I0"),
    ((7, 0x0026), "I0,0t0,0"),
    ((7, 0x003C), "I0,0"),
    ((7, 0x004E), "I0,0"),
    ((7, 0x0060), "I0,0"),
    ((7, 0x0070), "I0,0"),
    ((7, 0x0084), "I0,0"),
    ((7, 0x0096), "00,0"),
    ((7, 0x00A8), "I0,0,0"),
    ((7, 0x00BC), "0"),
    ((7, 0x00C8), "0"),
    ((7, 0x00EC), "I0,0,0"),
    ((7, 0x0110), "I0,0,0"),
    ((7, 0x0142), "00,0,0"),
    ((7, 0x0156), "00,0,0t0,0,0"),
    ((7, 0x0172), "00,0,0t0,0,0"),
    ((7, 0x018E), "0"),
    ((7, 0x01DC), "I0,0,0"),
    ((7, 0x01F0), "I0"),
    ((7, 0x0200), "0"),
    ((9, 0x0006), "00,0t0"),
    ((9, 0x0016), "I0,0,0"),
    ((9, 0x0028), "00,0"),
];
