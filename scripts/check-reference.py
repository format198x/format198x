#!/usr/bin/env python3
"""Run the reference-tool checks and print a JSON evidence record.

Each check compares a crate with an independent implementation of its format,
in the direction it names. CI's Reference checks job installs every tool and
runs this with --strict. The record names tools and generated fixtures by
SHA-256, never by local path.
"""

import argparse
import hashlib
import json
import os
import shutil
import struct
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OBSERVATION_LINES = 20
PYTHON_VERSION = [
    "-I",
    "-c",
    "import sys, zlib; print(sys.version.split()[0], 'zlib', zlib.ZLIB_RUNTIME_VERSION)",
]

# crate: the crate the check exercises, without its format198x- prefix.
# version: arguments that make the tool print its version, or None.
# package: for a tool installed with pip or pipx, the Python distribution whose
#   version the tool's own interpreter reports, when the tool has no flag.
# env: variables for the test; {tool}, {scratch} and {fixtures} are filled in.
# fixtures: a generator that writes public synthetic inputs into {fixtures}.
# also: further tools the test needs, each {tool, version, variable}: it must
#   be on PATH, its path goes in the variable, and its version is recorded.
# evidence: files the test leaves in {scratch} whose hashes the record keeps.
CHECKS = {
    "ilbm-decode": {
        "crate": "commodore-amiga-ilbm",
        "tool": "ppmtoilbm",
        "version": ["-version"],
        "target": ["--test", "netpbm"],
        "test": "ppmtoilbm_output_decodes_with_our_decoder",
        "direction": "netpbm-encode/format198x-decode",
        "env": {"FORMAT198X_REFERENCE_EVIDENCE_DIR": "{scratch}"},
        "evidence": ["in.ppm"],
    },
    "ilbm-encode": {
        "crate": "commodore-amiga-ilbm",
        "tool": "ilbmtoppm",
        "version": ["-version"],
        "target": ["--test", "netpbm"],
        "test": "ilbmtoppm_reads_our_encoder_output",
        "direction": "format198x-encode/netpbm-decode",
        "env": {"FORMAT198X_REFERENCE_EVIDENCE_DIR": "{scratch}"},
        "evidence": ["out-uncompressed.iff", "out-byterun1.iff"],
    },
    "d64": {
        "crate": "commodore-c64-d64",
        "tool": "c1541",
        "version": ["-version"],
        "target": ["--test", "c1541"],
        "test": "independent_images_extract_and_validate_without_allocation_repairs",
        "direction": "both",
        "env": {"C1541": "{tool}"},
    },
    "c64-bas": {
        "crate": "commodore-c64-bas",
        "tool": "petcat",
        "version": None,
        "target": ["--test", "petcat"],
        "test": "programs_petcat_tokenises_match_and_list_here",
        "direction": "petcat-tokenise/format198x-match-and-list",
        "env": {"PETCAT": "{tool}"},
    },
    "c64-bas-list": {
        "crate": "commodore-c64-bas",
        "tool": "petcat",
        "version": None,
        "target": ["--test", "petcat"],
        "test": "programs_this_crate_tokenises_list_through_petcat",
        "direction": "format198x-tokenise/petcat-list",
        "env": {"PETCAT": "{tool}"},
    },
    "c64-bas-question-mark": {
        "crate": "commodore-c64-bas",
        "tool": "petcat",
        "version": None,
        "target": ["--test", "petcat"],
        "test": "question_mark_differs_from_petcat_as_documented",
        "direction": "the documented ? difference",
        "env": {"PETCAT": "{tool}"},
    },
    "d71": {
        "crate": "commodore-c128-d71",
        "tool": "c1541",
        "version": ["-version"],
        "target": ["--test", "c1541"],
        "test": "independent_images_extract_and_validate_without_allocation_repairs",
        "direction": "both",
        "env": {"C1541": "{tool}"},
    },
    "d81": {
        "crate": "commodore-c64-d81",
        "tool": "c1541",
        "version": ["-version"],
        "target": ["--test", "c1541"],
        "test": "independent_images_extract_and_validate_without_allocation_repairs",
        "direction": "both",
        "env": {"C1541": "{tool}"},
    },
    "msa": {
        "crate": "atari-st-msa",
        "tool": "hmsa",
        "version": None,
        "target": ["--test", "hatari"],
        "test": "archives_agree_with_hatari_both_ways",
        "direction": "both",
        "env": {"FORMAT198X_HMSA": "{tool}", "FORMAT198X_ST_CORPUS_DIR": "{fixtures}"},
        "fixtures": "synthetic_st",
    },
    "adf-read": {
        "crate": "commodore-amiga-adf",
        "tool": "xdftool",
        "version": None,
        "package": "amitools",
        "target": ["--test", "xdftool"],
        "test": "disks_xdftool_writes_read_back_here",
        "direction": "xdftool-write/format198x-read",
        "env": {"FORMAT198X_XDFTOOL": "{tool}"},
    },
    "adf-write": {
        "crate": "commodore-amiga-adf",
        "tool": "xdftool",
        "version": None,
        "package": "amitools",
        "target": ["--test", "xdftool"],
        "test": "disks_this_crate_writes_pass_xdftool",
        "direction": "format198x-write/xdftool-fsck-and-read",
        "env": {"FORMAT198X_XDFTOOL": "{tool}"},
    },
    "hdf-write": {
        "crate": "commodore-amiga-hdf",
        "tool": "rdbtool",
        "version": None,
        "package": "amitools",
        "also": [{"tool": "xdftool", "variable": "FORMAT198X_XDFTOOL"}],
        "target": ["--test", "amitools"],
        "test": "generated_disk_exports_and_recovers_with_amitools",
        "direction": "format198x-write/rdbtool-export-and-xdftool-read",
        "env": {"FORMAT198X_RDBTOOL": "{tool}"},
    },
    "mod-encode": {
        "crate": "commodore-amiga-mod",
        "tool": "openmpt123",
        "version": ["--version"],
        "also": [{"tool": "xmp", "version": ["--version"], "variable": "XMP"}],
        "target": ["--test", "players"],
        "test": "modules_this_crate_writes_load_in_openmpt_and_xmp",
        "direction": "format198x-encode/openmpt-and-xmp-load",
        "env": {"OPENMPT123": "{tool}"},
    },
    "tap-list": {
        "crate": "sinclair-zx-spectrum-tap",
        "tool": "tzxlist",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "tzxlist_lists_the_tapes_this_crate_writes",
        "direction": "format198x-write/libspectrum-list",
        "env": {"TZXLIST": "{tool}"},
    },
    "tap-convert": {
        "crate": "sinclair-zx-spectrum-tap",
        "tool": "tapeconv",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "tapes_libspectrum_rewrites_come_back_byte_for_byte",
        "direction": "libspectrum-write/format198x-read",
        "env": {"TAPECONV": "{tool}"},
    },
    "tzx-list": {
        "crate": "tzx",
        "tool": "tzxlist",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "tzxlist_lists_the_tapes_this_crate_writes",
        "direction": "format198x-write/libspectrum-list",
        "env": {"TZXLIST": "{tool}"},
    },
    "tzx-convert": {
        "crate": "tzx",
        "tool": "tapeconv",
        "version": ["--version"],
        "also": [{"tool": "tzxlist", "version": ["--version"], "variable": "TZXLIST"}],
        "target": ["--test", "fuse"],
        "test": "tapes_libspectrum_writes_decode_here",
        "direction": "libspectrum-write/format198x-read",
        "env": {"TAPECONV": "{tool}"},
    },
    "sna-dump": {
        "crate": "sinclair-zx-spectrum-sna",
        "tool": "snapdump",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapdump_reads_the_snapshots_this_crate_writes",
        "direction": "format198x-write/libspectrum-read",
        "env": {"SNAPDUMP": "{tool}"},
    },
    "sna-convert": {
        "crate": "sinclair-zx-spectrum-sna",
        "tool": "snapconv",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapshots_libspectrum_writes_decode_here",
        "direction": "libspectrum-write/format198x-read",
        "env": {"SNAPCONV": "{tool}"},
    },
    "z80-dump": {
        "crate": "sinclair-zx-spectrum-z80",
        "tool": "snapdump",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapdump_reads_the_snapshots_this_crate_writes",
        "direction": "format198x-write/libspectrum-read",
        "env": {"SNAPDUMP": "{tool}"},
    },
    "z80-modes": {
        "crate": "sinclair-zx-spectrum-z80",
        "tool": "snapdump",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "every_hardware_mode_names_the_machine_libspectrum_loads",
        "direction": "format198x-read/libspectrum-read",
        "env": {"SNAPDUMP": "{tool}"},
    },
    "z80-convert": {
        "crate": "sinclair-zx-spectrum-z80",
        "tool": "snapconv",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapshots_libspectrum_writes_decode_here",
        "direction": "libspectrum-write/format198x-read",
        "env": {"SNAPCONV": "{tool}"},
    },
    "szx-dump": {
        "crate": "sinclair-zx-spectrum-szx",
        "tool": "snapdump",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapdump_reads_the_snapshots_this_crate_writes",
        "direction": "format198x-write/libspectrum-read",
        "env": {"SNAPDUMP": "{tool}"},
    },
    "szx-convert": {
        "crate": "sinclair-zx-spectrum-szx",
        "tool": "snapconv",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "snapshots_libspectrum_writes_decode_here",
        "direction": "libspectrum-write/format198x-read",
        "env": {"SNAPCONV": "{tool}"},
    },
    "rzx-dump": {
        "crate": "sinclair-zx-spectrum-rzx",
        "tool": "rzxdump",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "rzxdump_reads_the_recordings_this_crate_writes",
        "direction": "format198x-write/libspectrum-read",
        "env": {"RZXDUMP": "{tool}"},
    },
    "rzx-inflate": {
        "crate": "sinclair-zx-spectrum-rzx",
        "tool": "rzxtool",
        "version": ["--version"],
        "also": [{"tool": "snapdump", "version": ["--version"], "variable": "SNAPDUMP"}],
        "target": ["--test", "fuse"],
        "test": "libspectrum_inflates_the_compressed_recordings_this_crate_writes",
        "direction": "format198x-write/libspectrum-read",
        "env": {"RZXTOOL": "{tool}"},
    },
    "rzx-convert": {
        "crate": "sinclair-zx-spectrum-rzx",
        "tool": "rzxtool",
        "version": ["--version"],
        "target": ["--test", "fuse"],
        "test": "recordings_libspectrum_writes_decode_here",
        "direction": "libspectrum-write/format198x-read",
        "env": {"RZXTOOL": "{tool}"},
    },
    "bas-list": {
        "crate": "sinclair-zx-spectrum-bas",
        "tool": "listbasic",
        "version": ["--version"],
        "target": ["--test", "listbasic"],
        "test": "listbasic_lists_what_the_rom_lists_for_this_crates_programs",
        "direction": "format198x-tokenise/libspectrum-list",
        "env": {"LISTBASIC": "{tool}"},
    },
    "bas-zmakebas": {
        "crate": "sinclair-zx-spectrum-bas",
        "tool": "zmakebas",
        "version": ["-h"],
        "also": [{"tool": "listbasic", "version": ["--version"], "variable": "LISTBASIC"}],
        "target": ["--test", "zmakebas"],
        "test": "this_crate_lists_zmakebas_programs_as_listbasic_does",
        "direction": "zmakebas-tokenise/format198x-list",
        "env": {"ZMAKEBAS": "{tool}"},
    },
    "deflate-decode": {
        "crate": "deflate",
        "tool": "python3",
        "version": PYTHON_VERSION,
        "target": ["--test", "python"],
        "test": "python_zlib_output_inflates_here",
        "direction": "zlib-encode/format198x-decode",
        "env": {},
    },
    "deflate-encode": {
        "crate": "deflate",
        "tool": "python3",
        "version": PYTHON_VERSION,
        "target": ["--test", "python"],
        "test": "python_zlib_inflates_our_output",
        "direction": "format198x-encode/zlib-decode",
        "env": {},
    },
    "dms": {
        "crate": "commodore-amiga-dms",
        "tool": "xdms",
        # xDMS prints its version with its usage, given nothing to do.
        "version": [],
        "target": ["--test", "xdms"],
        "test": "xdms_unpacks_the_same_disks",
        "direction": "disk-masher-encode/xdms-and-format198x-decode",
        "env": {"XDMS": "{tool}"},
    },
    "lha": {
        "crate": "lha",
        "tool": "lha",
        # Lhasa prints its version with its usage, given nothing to do.
        "version": [],
        "target": ["--test", "lhasa"],
        "test": "lhasa_unpacks_the_same_files",
        "direction": "test-encode/lhasa-and-format198x-decode",
        "env": {"LHA": "{tool}"},
    },
    "degas": {
        "crate": "atari-st-degas",
        "tool": "pi1toppm",
        "version": ["--version"],
        "also": [
            {"tool": "pc1toppm", "variable": "PC1TOPPM"},
            {"tool": "pi3topbm", "variable": "PI3TOPBM"},
        ],
        "target": ["--test", "netpbm"],
        "test": "netpbm_reads_the_same_pictures",
        "direction": "test-encode/netpbm-and-format198x-decode",
        "env": {"PI1TOPPM": "{tool}"},
    },
    "neochrome": {
        "crate": "atari-st-neochrome",
        "tool": "neotoppm",
        "version": ["--version"],
        "target": ["--test", "netpbm"],
        "test": "netpbm_reads_the_same_picture",
        "direction": "test-encode/netpbm-and-format198x-decode",
        "env": {"NEOTOPPM": "{tool}"},
    },
}


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def st_image(sides, sectors, fill):
    """An 80-track Atari ST floppy whose boot sector describes its geometry,
    so Hatari's hmsa can find it."""
    total = 80 * sides * sectors
    image = bytearray(fill(total * 512))
    boot = bytearray(512)
    boot[0:2] = b"\x60\x38"  # BRA over the parameter block, as TOS formats
    struct.pack_into(
        "<HBHBHHBHHH", boot, 0x0B, 512, 2, 1, 2, 112, total, 0xF9, 5, sectors, sides
    )
    image[:512] = boot
    return bytes(image)


def synthetic_st(directory):
    """Three public images that exercise MSA's run-length coding: one all
    0xE5 (the byte TOS formats with, and MSA's run marker), one of runs with
    stray 0xE5 bytes, and one that does not compress."""

    def runs(n):
        out = bytearray()
        value = 0
        while len(out) < n:
            out += bytes([value]) * (1 + value % 9)
            out += b"\xe5" if value % 5 == 0 else b""
            value = (value + 1) % 256
        return out[:n]

    def noise(n):
        out = bytearray(n)
        state = 0x2545F491
        for i in range(n):
            state = (state * 1103515245 + 12345) & 0x7FFFFFFF
            out[i] = state >> 16 & 0xFF
        return out

    images = {
        "format-fill-ds9.st": st_image(2, 9, lambda n: b"\xe5" * n),
        "runs-ss9.st": st_image(1, 9, runs),
        "noise-ds10.st": st_image(2, 10, noise),
    }
    for name, data in images.items():
        (directory / name).write_bytes(data)
    return sorted(images)


def redact(text, places):
    for local, name in places:
        text = text.replace(str(local), name)
    return text


def run_check(name, selected):
    spec = CHECKS[name]
    record = {
        "check": name,
        "crate": f"format198x-{spec['crate']}",
        "direction": spec["direction"],
        "test": " ".join([*spec["target"], spec["test"]]),
        "tool": {"name": spec["tool"]},
    }
    if not selected:
        return dict(record, status="not_run", reason="check was not selected")
    executable = shutil.which(spec["tool"])
    if executable is None:
        return dict(
            record, status="skipped", reason=f"{spec['tool']} was not found on PATH"
        )
    record["tool"]["sha256"] = sha256(Path(executable))
    also_env = {}
    for also in spec.get("also", []):
        path = shutil.which(also["tool"])
        if path is None:
            return dict(
                record, status="skipped", reason=f"{also['tool']} was not found on PATH"
            )
        info = {"name": also["tool"], "sha256": sha256(Path(path))}
        if "version" in also:
            version = subprocess.run(
                [path, *also["version"]], capture_output=True, text=True, check=False
            )
            info["version"] = (version.stdout + version.stderr).strip()
        record.setdefault("also", []).append(info)
        also_env[also["variable"]] = path
    with (
        tempfile.TemporaryDirectory(prefix="format198x-ref-") as scratch,
        tempfile.TemporaryDirectory(prefix="format198x-fix-") as fixtures,
    ):
        places = [
            (Path(scratch).resolve(), "$SCRATCH"),
            (Path(scratch), "$SCRATCH"),
            (Path(fixtures).resolve(), "$FIXTURES"),
            (Path(fixtures), "$FIXTURES"),
        ]
        try:
            if spec["version"] is not None:
                version = subprocess.run(
                    [executable, *spec["version"]],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                record["tool"]["version"] = (version.stdout + version.stderr).strip()
            if "package" in spec:
                interpreter = Path(executable).resolve().parent / "python"
                version = subprocess.run(
                    [
                        str(interpreter),
                        "-I",
                        "-c",
                        f"import importlib.metadata as m; print('{spec['package']}', m.version('{spec['package']}'))",
                    ],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                record["tool"]["version"] = (version.stdout + version.stderr).strip()
            if "fixtures" in spec:
                names = globals()[spec["fixtures"]](Path(fixtures))
                record["fixtures"] = [
                    {"name": n, "sha256": sha256(Path(fixtures) / n)} for n in names
                ]
            values = {"tool": executable, "scratch": scratch, "fixtures": fixtures}
            env = {key: value.format(**values) for key, value in spec["env"].items()}
            env.update(also_env)
            run = subprocess.run(
                [
                    "cargo",
                    "test",
                    "-q",
                    "--locked",
                    "-p",
                    record["crate"],
                    *spec["target"],
                    "--",
                    "--ignored",
                    "--exact",
                    spec["test"],
                ],
                cwd=ROOT,
                env={**os.environ, **env},
                capture_output=True,
                text=True,
                check=False,
            )
        except OSError as error:
            return dict(record, status="failed", reason=str(error))
        stdout, stderr = (redact(text, places) for text in (run.stdout, run.stderr))
        observations = [line for line in stderr.splitlines() if line.strip()]
        record["observations"] = observations[:OBSERVATION_LINES]
        evidence = []
        for file in spec.get("evidence", []):
            path = Path(scratch) / file
            if path.is_file() and path.stat().st_size:
                evidence.append({"name": file, "sha256": sha256(path)})
        if spec.get("evidence"):
            record["evidence"] = evidence
    if run.returncode:
        return dict(record, status="failed", reason=(stdout + stderr).strip()[-2000:])
    if "1 passed" not in stdout:
        return dict(record, status="failed", reason="the test did not run")
    if len(evidence) != len(spec.get("evidence", [])):
        return dict(
            record, status="failed", reason="required evidence files are missing"
        )
    return dict(record, status="passed", reason=None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--strict", action="store_true", help="fail for a missing selected tool"
    )
    parser.add_argument(
        "--check", choices=CHECKS, action="append", help="select a check"
    )
    parser.add_argument(
        "--crate", action="append", help="select every check for a crate"
    )
    args = parser.parse_args()
    unknown = sorted(
        set(args.crate or []) - {spec["crate"] for spec in CHECKS.values()}
    )
    if unknown:
        parser.error(f"no reference checks for {', '.join(unknown)}")
    selected = set(args.check or [])
    selected |= {
        name for name, spec in CHECKS.items() if spec["crate"] in (args.crate or [])
    }
    if not selected:
        selected = set(CHECKS)
    revision = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    dirty = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT))
    results = [run_check(name, name in selected) for name in CHECKS]
    print(
        json.dumps({"revision": revision, "dirty": dirty, "results": results}, indent=2)
    )
    failures = {"failed", "skipped"} if args.strict else {"failed"}
    return int(any(result["status"] in failures for result in results))


if __name__ == "__main__":
    raise SystemExit(main())
