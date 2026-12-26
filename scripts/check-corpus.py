#!/usr/bin/env python3
"""Run the private real-media corpus checks and print a JSON evidence record.

The corpora are real media this repository never commits, so these checks
run only where the media is, never in public CI. The record names each
fixture by content hash, not by local path.
"""

import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OBSERVATION_LINES = 40
CHECKS = {
    "pp20": {
        "crate": "format198x-commodore-amiga-powerpacker",
        "target": ["--test", "pp20"],
        "test": "decrunches_a_genuine_pp20_module",
        "variable": "FORMAT198X_PP20_ADF_FIXTURE",
        "kind": "file",
        "describes": "Gathering '92 music disk ADF with three PP20-crunched modules",
    },
    "mod": {
        "crate": "format198x-commodore-amiga-mod",
        "target": ["--test", "mod_format"],
        "test": "decodes_a_directory_of_real_modules",
        "variable": "MOD198X_CORPUS",
        "kind": "directory",
        "describes": "directory of real ProTracker-family modules",
    },
    "wb30": {
        "crate": "format198x-commodore-amiga-adf",
        "target": ["--lib"],
        "test": "tests::international::reads_every_file_on_the_workbench_3_0_disk",
        "variable": "FORMAT198X_WB30_ADF_FIXTURE",
        "kind": "file",
        "describes": "Commodore Workbench 3.0 Workbench disk (DOS\\3, international)",
    },
    "spectrum-tap": {
        "crate": "format198x-sinclair-zx-spectrum-tap",
        "target": ["--test", "corpus"],
        "test": "real_tapes_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_TAP_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [TAP] sets, unpacked, one file per distinct tape",
        "tool": {"variable": "TZXLIST", "default": "tzxlist", "version": ["--version"]},
    },
    "spectrum-tzx": {
        "crate": "format198x-tzx",
        "target": ["--test", "corpus"],
        "test": "real_tapes_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_TZX_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [TZX] sets, unpacked, one file per distinct tape",
        "tool": {"variable": "TZXLIST", "default": "tzxlist", "version": ["--version"]},
    },
    "spectrum-sna": {
        "crate": "format198x-sinclair-zx-spectrum-sna",
        "target": ["--test", "corpus"],
        "test": "real_snapshots_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_SNA_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [SNA] sets, unpacked, one file per distinct snapshot",
        "tool": {
            "variable": "SNAPDUMP",
            "default": "snapdump",
            "version": ["--version"],
        },
    },
    "spectrum-slt": {
        "crate": "format198x-sinclair-zx-spectrum-z80",
        "target": ["--test", "corpus"],
        "test": "real_snapshots_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_SLT_CORPUS",
        # The Z80 test reads SLT files too, from its own variable.
        "test_variable": "FORMAT198X_SPECTRUM_Z80_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [SLT] set, unpacked, one file per distinct snapshot",
        "tool": {
            "variable": "SNAPDUMP",
            "default": "snapdump",
            "version": ["--version"],
        },
    },
    "spectrum-szx": {
        "crate": "format198x-sinclair-zx-spectrum-szx",
        "target": ["--test", "corpus"],
        "test": "real_snapshots_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_SZX_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [SZX] sets, unpacked, one file per distinct snapshot",
        "tool": {
            "variable": "SNAPDUMP",
            "default": "snapdump",
            "version": ["--version"],
        },
    },
    "spectrum-z80": {
        "crate": "format198x-sinclair-zx-spectrum-z80",
        "target": ["--test", "corpus"],
        "test": "real_snapshots_read_as_libspectrum_reads_them",
        "variable": "FORMAT198X_SPECTRUM_Z80_CORPUS",
        "kind": "directory",
        "describes": "the TOSEC ZX Spectrum [Z80] sets, unpacked, one file per distinct snapshot",
        "tool": {
            "variable": "SNAPDUMP",
            "default": "snapdump",
            "version": ["--version"],
        },
    },
    "lha": {
        "crate": "format198x-lha",
        "target": ["--test", "corpus"],
        "test": "real_archives_unpack_as_lhasa_unpacks_them",
        "variable": "FORMAT198X_LHA_CORPUS",
        "kind": "directory",
        "describes": "WHDLoad game archives, one .lha per game",
        "tool": {"variable": "LHA", "default": "lha", "version": []},
    },
    "degas": {
        "crate": "format198x-atari-st-degas",
        "target": ["--test", "netpbm"],
        "test": "real_pictures_match_netpbm",
        "variable": "FORMAT198X_DEGAS_CORPUS",
        "kind": "directory",
        "describes": "directory of real .pi1 to .pc3 pictures",
        "tool": {"variable": "PI1TOPPM", "default": "pi1toppm", "version": ["--version"]},
    },
    "neochrome": {
        "crate": "format198x-atari-st-neochrome",
        "target": ["--test", "netpbm"],
        "test": "real_pictures_match_netpbm",
        "variable": "FORMAT198X_NEOCHROME_CORPUS",
        "kind": "directory",
        "describes": "directory of real .neo pictures",
        "tool": {"variable": "NEOTOPPM", "default": "neotoppm", "version": ["--version"]},
    },
}


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def redact(text, path, variable):
    """Replace a fixture's local path, as given and resolved, with `$variable`."""
    for form in {str(path.resolve()), str(path)}:
        text = text.replace(form, f"${variable}")
    return text


def describe_fixture(path, kind):
    """Identify a fixture by content. A directory gets a manifest hash over
    each regular file's SHA-256 and name, so an empty corpus shows as zero
    files rather than as evidence."""
    if kind == "file":
        return {"name": path.name, "bytes": path.stat().st_size, "sha256": sha256(path)}
    lines = []
    total = 0
    for entry in sorted(p for p in path.iterdir() if p.is_file()):
        total += entry.stat().st_size
        lines.append(f"{sha256(entry)}  {entry.name}\n")
    manifest = hashlib.sha256("".join(lines).encode()).hexdigest()
    return {"files": len(lines), "bytes": total, "manifest_sha256": manifest}


def tool_version(tool):
    """The first line a check's witness tool prints for its version."""
    name = os.environ.get(tool["variable"], tool["default"])
    try:
        run = subprocess.run(
            [name, *tool["version"]], capture_output=True, text=True, check=False
        )
    except OSError as error:
        return {"name": Path(name).name, "version": None, "error": str(error)}
    lines = (run.stdout + run.stderr).strip().splitlines()
    return {"name": Path(name).name, "version": lines[0] if lines else None}


def run_check(check, selected):
    spec = CHECKS[check]
    record = {
        "check": check,
        "crate": spec["crate"],
        "test": " ".join([*spec["target"], spec["test"]]),
        "fixture": {"variable": spec["variable"], "describes": spec["describes"]},
    }
    if not selected:
        return dict(record, status="not_run", reason="check was not selected")
    value = os.environ.get(spec["variable"])
    if not value:
        return dict(record, status="skipped", reason=f"{spec['variable']} is not set")
    path = Path(value)
    expected = path.is_file() if spec["kind"] == "file" else path.is_dir()
    if not expected:
        return dict(
            record,
            status="skipped",
            reason=f"{spec['variable']} is not a {spec['kind']}",
        )
    if "tool" in spec:
        record["tool"] = tool_version(spec["tool"])
    try:
        record["fixture"].update(describe_fixture(path, spec["kind"]))
        run = subprocess.run(
            [
                "cargo",
                "test",
                "-q",
                "--locked",
                "-p",
                spec["crate"],
                *spec["target"],
                "--",
                "--ignored",
                "--exact",
                spec["test"],
                "--nocapture",
            ],
            cwd=ROOT,
            env={
                **os.environ,
                spec.get("test_variable", spec["variable"]): value,
                "FORMAT198X_REQUIRE_FIXTURES": "1",
            },
            capture_output=True,
            text=True,
            check=False,
        )
    except OSError as error:
        return dict(record, status="failed", reason=str(error))
    # The test's own messages can quote the fixture path; the record names
    # fixtures by hash, so the path becomes its variable.
    stdout, stderr = (
        redact(text, path, spec["variable"]) for text in (run.stdout, run.stderr)
    )
    observations = [line for line in stderr.splitlines() if line.strip()]
    record["observations"] = observations[:OBSERVATION_LINES]
    if len(observations) > OBSERVATION_LINES:
        record["observations_truncated"] = len(observations) - OBSERVATION_LINES
    if run.returncode:
        return dict(record, status="failed", reason=(stdout + stderr).strip()[-2000:])
    if "1 passed" not in run.stdout:
        return dict(record, status="failed", reason="the test did not run")
    return dict(record, status="passed", reason=None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--strict", action="store_true", help="fail for a missing selected fixture"
    )
    parser.add_argument(
        "--check", choices=CHECKS, action="append", help="select a check"
    )
    args = parser.parse_args()
    revision = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    dirty = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT))
    selected = args.check or CHECKS
    results = [run_check(check, check in selected) for check in CHECKS]
    print(
        json.dumps({"revision": revision, "dirty": dirty, "results": results}, indent=2)
    )
    failures = {"failed", "skipped"} if args.strict else {"failed"}
    return int(any(result["status"] in failures for result in results))


if __name__ == "__main__":
    raise SystemExit(main())
