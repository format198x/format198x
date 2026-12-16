#!/usr/bin/env python3
"""Type a listing into a BBC Micro's own BASIC and record what it stores.

Writes <listing>.hex, each line's stored text, and <listing>.list, what LIST
prints. With --save it writes neither: it has the machine SAVE the program and
keeps that tape instead. See README.md.
"""

import argparse
import hashlib
import json
import subprocess
from pathlib import Path

# The stock Model B's firmware. Any other is refused.
MOS_SHA256 = "2d9fea69017864f6962704481829f95fee08446c8c3a13826d5d4e44000ac9de"
BASIC_SHA256 = "45bd55dc0f6f0f8f1fe9e2481de7def206565eec8f600ba3068b849ca4132079"

PAGE = 0x0E00
# MOS's keyboard buffer: its last 32 bytes of page 3, with the index it reads
# from, the index it writes to, and a flag whose top bit means "empty".
BUFFER, READ, WRITE, EMPTY = 0x0300, 0x02D8, 0x02E1, 0x02CF
# Code that takes over the print vector, WRCHV, and keeps each character from
# SPOOL up instead of drawing it: PHA:STY &72:LDY #0:STA (&70),Y:INC &70:
# BNE P%+4:INC &71:LDY &72:PLA:RTS.
WRCHV, HOOK, POINTER, SPOOL = 0x020E, 0x0900, 0x70, 0x5000
HOOK_CODE = bytes.fromhex("488472a0009170e670d002e671a4726860")
# Lines per program, so that LIST's output fits above the program.
BATCH = 100


class Bbc:
    """A Model B driven through Emu198x's MCP server."""

    def __init__(self, emulator, mos, basic):
        self.calls = 0
        self.process = subprocess.Popen(
            [emulator, "--mos", mos, "--rom", f"acorn-bbc-basic={basic}", "--mcp"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        self.request(
            "initialize",
            protocolVersion="2024-11-05",
            capabilities={},
            clientInfo={"name": "capture", "version": "1"},
        )
        self.call("run_frames", frames=100)
        self.poke(HOOK, HOOK_CODE)
        self.clear()
        self.poke(WRCHV, HOOK.to_bytes(2, "little"))

    def request(self, method, **params):
        self.calls += 1
        message = {"jsonrpc": "2.0", "id": self.calls, "method": method, "params": params}
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()
        for line in self.process.stdout:
            reply = json.loads(line)
            if reply.get("id") == self.calls:
                if "error" in reply or reply["result"].get("isError"):
                    raise RuntimeError(reply)
                return reply["result"]
        raise RuntimeError("the emulator stopped")

    def call(self, tool, **arguments):
        return self.request("tools/call", name=tool, arguments=arguments)

    def peek(self, address, length=1):
        out = b""
        while len(out) < length:
            step = min(length - len(out), 256)
            reply = self.call("memory_read", addr=address + len(out), len=step)
            out += bytes(json.loads(reply["content"][0]["text"])["bytes"])
        return out

    def poke(self, address, data):
        for offset, value in enumerate(data):
            self.call("poke_byte", addr=address + offset, value=value)

    def clear(self):
        self.poke(POINTER, SPOOL.to_bytes(2, "little"))

    def type(self, text):
        """Put `text` in the keyboard buffer as fast as BASIC empties it."""
        while True:
            read, write = self.peek(READ)[0], self.peek(WRITE)[0]
            if not text:
                if read == write:
                    break
            else:
                room = (read - write - 1) % 32
                chunk, text = text[:room], text[room:]
                for value in chunk:
                    self.call("poke_byte", addr=BUFFER + write, value=value)
                    write = 0xE0 if write == 0xFF else write + 1
                if chunk:
                    self.poke(WRITE, [write])
                    self.poke(EMPTY, [self.peek(EMPTY)[0] & 0x7F])
            self.call("run_frames", frames=1)
        self.call("run_frames", frames=2)

    def program(self):
        """Each stored line's number and text."""
        address = PAGE
        while True:
            mark, high, low, length = self.peek(address, 4)
            assert mark == 0x0D, f"no line at {address:#06x}"
            if high >= 0x80:
                return
            yield high << 8 | low, self.peek(address + 4, length - 4)
            address += length

    def save(self, name, tape):
        """SAVE the program and write what the machine recorded to `tape`."""
        self.type(f'SAVE "{name}"\r'.encode())
        # MOS asks for RECORD then RETURN.
        self.call("run_frames", frames=20)
        self.type(b"\r")
        # A 5-second tone each end, and under 4 seconds a block between them.
        self.call("run_frames", frames=700 + 200 * (len(tape_bytes(self)) // 256 + 1))
        tape.unlink(missing_ok=True)
        self.call("export_media", slot="tape-1", format="uef", path=str(tape.resolve()))

    def listing(self):
        self.clear()
        self.type(b"LIST\r")
        self.call("run_frames", frames=100)
        end = int.from_bytes(self.peek(POINTER, 2), "little")
        shown = self.peek(SPOOL, end - SPOOL)
        head, tail = b"LIST\n\r", b"\n\r>"
        assert shown.startswith(head) and shown.endswith(tail), shown[-40:]
        return shown[len(head) : -len(tail)].split(b"\n\r")


def tape_bytes(bbc):
    return b"".join(text + bytes(4) for _, text in bbc.program())


def typed(line):
    """A line of the listing in the BBC Micro's character codes."""
    data = line.replace("£", "`").encode("ascii")
    assert len(data) <= 238, f"too long to type: {line}"
    return data


def shown(data):
    return "".join("£" if b == 0x60 else chr(b) for b in data)


def check_rom(path, want):
    got = hashlib.sha256(Path(path).read_bytes()).hexdigest()
    if got != want:
        raise SystemExit(f"{path} is not the stock ROM (SHA-256 {got})")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("listing", type=Path)
    parser.add_argument("--emulator", required=True)
    parser.add_argument("--mos", required=True)
    parser.add_argument("--basic", required=True)
    parser.add_argument("--save", nargs=2, metavar=("NAME", "TAPE"))
    args = parser.parse_args()
    check_rom(args.mos, MOS_SHA256)
    check_rom(args.basic, BASIC_SHA256)

    lines = args.listing.read_text().splitlines()
    bbc = Bbc(args.emulator, args.mos, args.basic)
    stored, listed = [], []
    for start in range(0, len(lines), BATCH):
        bbc.clear()
        bbc.type(b"NEW\r")
        for line in lines[start : start + BATCH]:
            bbc.clear()
            bbc.type(typed(line) + b"\r")
        if args.save:
            bbc.save(args.save[0], Path(args.save[1]))
            bbc.process.kill()
            return
        stored += [f"{number} {text.hex()}" for number, text in bbc.program()]
        listed += [shown(line) for line in bbc.listing()]
    bbc.process.kill()
    args.listing.with_suffix(".hex").write_text("\n".join(stored) + "\n")
    args.listing.with_suffix(".list").write_text("\n".join(listed) + "\n")
    print(f"{len(lines)} lines typed, {len(stored)} stored, {len(listed)} listed")


if __name__ == "__main__":
    main()
