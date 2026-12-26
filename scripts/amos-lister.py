#!/usr/bin/env python3
"""Get AMOS's command names, and its own listing of tokenised lines.

  amos-lister.py names SOURCE          print src/names.rs for the AMOS crate
  amos-lister.py parameters SOURCE     print src/parameters.rs for it
  amos-lister.py record SOURCE FILE    list each line in FILE with AMOS's code

SOURCE is a checkout of the publisher's released AMOS Professional source
(AOZ-Studio/AMOS-Professional-Official, commit 533b4b1f). `record` assembles
the editor's own lister, `Detok`, and the number routines it calls, then runs
them on an emulated 68000. FILE holds one tokenised line per row, in hex. It
prints each with its text, both in hex, separated by a tab.

`record` needs `vasmm68k_mot` on the path and the `unicorn` Python package.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

EXTENSIONS = {1: "Music", 2: "Compact", 3: "Request", 5: "Compiler", 6: "IOPorts"}
# AMOS 3D was sold separately. Its source is there, but not the built library.
AMOS_3D = 4
# Codes that carry a name, a value or an extension's command, not a command.
NOT_COMMANDS = {
    0x00, 0x06, 0x0C, 0x12, 0x18, 0x1E, 0x26, 0x2E, 0x36, 0x3E, 0x46, 0x4E, 0x2B6A,
}  # fmt: skip


def source(root, name):
    return (root / name).read_text(encoding="latin-1")


def token_table(root, name):
    """The token table of a library, from the sizes at the start of its code."""
    data = (root / "AMOS/APSystem" / name).read_bytes()
    offsets, size = (int.from_bytes(data[at : at + 4], "big") for at in (0x20, 0x24))
    start = data.index(b"AP20") + 4 + offsets
    return data[start : start + size]


def assembled(text):
    """The bytes of a token table in assembler source."""
    table = bytearray()
    for size, values in re.findall(r"^\S*\s+dc\.([bw])\s+(.*)", text, re.M):
        if size == "w":
            table += bytes(len(table) % 2) + b"\0\1\0\1"
            continue
        values = re.match(r'(?:"[^"]*"|[^\s"])+', values)[0]
        for word, last, number in re.findall(r'"([^"]*)"(\+\$80)?|(-\d|\$80)', values):
            part = {"-1": b"\xff", "-2": b"\xfe", "$80": b"\x80"}.get(number) or word.encode()
            table += part[:-1] + bytes([part[-1] | 0x80 if last else part[-1]])
    return bytes(table) + bytes(len(table) % 2 + 2)


def amos_3d(root):
    text = source(root, "AMOSPro Sources/+3d.s")
    return assembled(text[text.index("\nExTk:") : text.index("* End of token table")].rpartition("dc.w")[0])


def operators(root):
    """`Dtk_Operateurs` as bytes. Codes count back from its end."""
    text = source(root, "+Edit.s")
    text = text[text.index("Dtk_Operateurs\n") : text.index("Dtk_OpFin\n")]
    table = bytearray()
    for line in re.findall(r"dc\.b\s+(.*)", text):
        table += b"\0\1\0\1"
        for word, last, end in re.findall(r'"([^"]*)"(\+\$80)?|(-1)', line):
            part = bytearray(b"\xff" if end else word.encode())
            if last:
                part[-1] |= 0x80
            table += part
        table += bytes(len(table) % 2)
    return bytes(table)


def entries(table):
    """Each entry's place, and its parameters."""
    at = 0
    while at + 4 < len(table) and (at == 0 or table[at : at + 2] != b"\0\0"):
        end = at + 4
        while table[end] < 0x80:
            end += 1
        end += 1
        start = end
        while table[end] < 0x80:
            end += 1
        yield at, table[start:end]
        end += 1
        at = end + end % 2


def command_name(table, entry):
    """An entry's name, found as `Detok` does from its label `Dtk4`.

    An entry can use an earlier one's name, a fixed distance back or the
    nearest that is marked for sharing.
    """
    at = entry + 4
    while 0x80 <= table[at] <= 0x9F:
        back = table[at] - 0x80
        at -= 4 + back
        if back:
            break
        at -= 1
        while table[at] not in (0x21, 0x80):
            at -= 1
    if table[at] == ord("!"):
        at += 1
    end = at
    while table[end] < 0x80:
        end += 1
    return bytes(byte & 0x7F for byte in table[at : end + 1])


def commands(table, skip, base=0):
    rows = []
    for at, parameters in entries(table):
        if at in skip:
            continue
        name = command_name(table, at)
        if not name.strip(b"\0 "):
            continue
        spacing = "Spaced"
        if parameters.startswith(b"I"):
            spacing = "Instruction"
        elif parameters:
            spacing = "Tight"
        text = name.decode("ascii").replace("\\", "\\\\")
        rows.append(f'    c(0x{base + at:04X}, "{text}", {spacing}),\n')
    return "".join(rows)


def names(root):
    table = operators(root)
    built_in = commands(token_table(root, "AMOSPro.Lib"), NOT_COMMANDS)
    built_in += commands(table, (), 0x10000 - len(table))
    parts = [("BUILT_IN", "AMOS Professional's own commands, then its operators.", built_in)]
    for slot, name in EXTENSIONS.items():
        rows = commands(token_table(root, f"AMOSPro_{name}.Lib"), (0,))
        parts.append((name.upper(), f"The {name} extension, normally in slot {slot}.", rows))
    rows = commands(amos_3d(root), (0,))
    parts.append(("AMOS_3D", f"AMOS 3D, normally in slot {AMOS_3D}.", rows))
    text = """\
//! The names of AMOS's commands, by token code.
//!
//! Made by `scripts/amos-lister.py` from the token tables in the publisher's
//! released AMOS Professional source. See `LICENSE-AMOS`. Do not edit by hand.

use crate::listing::Command;
use crate::listing::Spacing::{self, Instruction, Spaced, Tight};

pub(crate) const fn c(code: u16, name: &'static str, spacing: Spacing) -> Command<'static> {
    Command {
        code,
        name,
        spacing,
    }
}
"""
    for constant, about, rows in parts:
        text += f"\n/// {about}\npub(crate) static {constant}: &[Command] = &[\n{rows}];\n"
    return text


def parameters(root):
    parts = [(0, token_table(root, "AMOSPro.Lib"), NOT_COMMANDS)]
    for slot, name in EXTENSIONS.items():
        parts.append((slot, token_table(root, f"AMOSPro_{name}.Lib"), (0,)))
    parts.append((AMOS_3D, amos_3d(root), (0,)))
    text = """\
//! What AMOS's commands take, by extension slot and token code.
//!
//! Made by `scripts/amos-lister.py` from the token tables in the publisher's
//! released AMOS Professional source. See `LICENSE-AMOS`. Do not edit by hand.

/// Slot 0 is AMOS itself. Commands that list none are left out.
pub(crate) static PARAMETERS: &[((u8, u16), &str)] = &[
"""
    for slot, table, skip in sorted(parts):
        for at, given in entries(table):
            if at not in skip and given and command_name(table, at).strip(b"\0 "):
                text += f'    (({slot}, 0x{at:04X}), "{given.decode("ascii")}"),\n'
    return text + "];\n"


# Where the lister's working storage goes. Only these fields are used.
NUMBERS = ["LongToDec", "LongToAsc", "LongToHex", "LongToBin", "FloatToAsc", "DoubleToAsc"]
FIELDS = ["AdTokens", "DtkMaj1", "DtkMaj2", "BuFloat", "DeFloat", "TempFl", "TempBuf"]
CODE, END, GLOBALS, LINE, TEXT, TABLES, STACK = (
    0x1000, 0x800, 0x10000, 0x40000, 0x60000, 0x20000, 0x1F0000,
)  # fmt: skip


def between(lines, start, stop):
    first = next(at for at, line in enumerate(lines) if re.match(start, line))
    last = next(at for at in range(first + 1, len(lines)) if re.match(stop, lines[at]))
    return lines[first:last]


def lister(root):
    """`Detok` and what it calls, assembled from the publisher's source.

    `+Token.s` has another copy, which adds a space before `Abs` and `Int`.
    The editor does not, so this uses the editor's.
    """
    editor = source(root, "+Edit.s").split("\n")
    library = source(root, "+Lib.s").split("\n")
    codes = dict(
        re.findall(r"^(_Tk\w+)\s+equ\s+(\$[0-9A-F]+)", source(root, "+Equ.s"), re.M)
    )
    lines = ["\tmc68000"]
    lines += [f"{name} equ {code}" for name, code in codes.items()]
    lines += [f"{name} equ {at * 256}" for at, name in enumerate(FIELDS)]
    lines += [f"\torg {CODE}", "\tbra Detok"]
    lines += between(editor, r"Mon_Detok", r";\s+Passe en minuscules")
    # Its own assembler starts every dc.w at an even address.
    for line in between(editor, r"Dtk_Operateurs", r"\s+Even"):
        lines += ["\teven", line] if "dc.w" in line else [line]
    for name in NUMBERS:
        lines += [f"\teven\nL_{name}:"]
        lines += between(library, rf"\s+Lib_Def\s+{name}\b", r"\s+Lib_(?!Def\s+%s\b)" % name)[1:]
    text = "\n".join(lines) + "\n"
    text = re.sub(r"\bJJsrR\s+(\w+),a1", r"jsr \1", text)
    text = re.sub(r"\bRbsr\b", "bsr", text)
    text = re.sub(r"\n\s+Rdata\b.*", "", text)
    with tempfile.TemporaryDirectory() as folder:
        code, binary = Path(folder, "detok.s"), Path(folder, "detok.bin")
        code.write_text(text, encoding="latin-1")
        command = ["vasmm68k_mot", "-quiet", "-Fbin", "-no-opt", "-o", binary, code]
        run = subprocess.run(command, capture_output=True, text=True, check=False)
        if run.returncode:
            sys.exit(run.stderr)
        return binary.read_bytes()


def record(root, path):
    from unicorn import UC_ARCH_M68K, UC_MODE_BIG_ENDIAN, Uc, UcError
    from unicorn import m68k_const as m68k

    cpu = Uc(UC_ARCH_M68K, UC_MODE_BIG_ENDIAN)
    cpu.ctl_set_cpu_model(m68k.UC_CPU_M68K_M68000)
    cpu.mem_map(0, 0x200000)
    cpu.mem_write(CODE, lister(root))
    # The editor's defaults: commands with capital initials, names in capitals.
    cpu.mem_write(GLOBALS + 256 * FIELDS.index("DtkMaj1"), b"\2")
    cpu.mem_write(GLOBALS + 256 * FIELDS.index("DtkMaj2"), b"\1")
    tables = {0: "AMOSPro.Lib"} | {slot: f"AMOSPro_{name}.Lib" for slot, name in EXTENSIONS.items()}
    for slot, name in tables.items():
        address = TABLES + 0x4000 * slot
        cpu.mem_write(address, token_table(root, name))
        cpu.mem_write(GLOBALS + 4 * slot, address.to_bytes(4, "big"))
    for row in path.read_text().split():
        cpu.mem_write(LINE, bytes.fromhex(row) + bytes(16))
        # A very small number can show a digit left here by the one before it.
        cpu.mem_write(GLOBALS + 256 * FIELDS.index("BuFloat"), bytes(64))
        cpu.mem_write(STACK, END.to_bytes(4, "big"))
        for register, value in (
            (m68k.UC_M68K_REG_A0, LINE),
            (m68k.UC_M68K_REG_A1, TEXT),
            (m68k.UC_M68K_REG_A5, GLOBALS),
            (m68k.UC_M68K_REG_A7, STACK),
            (m68k.UC_M68K_REG_D0, 0),
            (m68k.UC_M68K_REG_D3, 0),
        ):
            cpu.reg_write(register, value)
        try:
            cpu.emu_start(CODE, END, count=2_000_000)
        except UcError as error:
            sys.exit(f"{row}: {error}")
        if cpu.reg_read(m68k.UC_M68K_REG_PC) != END:
            sys.exit(f"{row}: the lister did not finish")
        size = int.from_bytes(cpu.mem_read(TEXT, 2), "big")
        print(row, bytes(cpu.mem_read(TEXT + 2, size)).hex(), sep="\t")


def main():
    match sys.argv[1:]:
        case ["names", root]:
            print(names(Path(root)), end="")
        case ["parameters", root]:
            print(parameters(Path(root)), end="")
        case ["record", root, path]:
            record(Path(root), Path(path))
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main()
