#!/usr/bin/env python3
"""Validate levels.toml against the workspace and write levels.json.

Rules from decisions/format-maturity-levels.md:
- every workspace crate has an entry, and every entry is a workspace crate;
- a level is 0 to 3;
- above 0, a crate has evidence links and either a check in
  scripts/check-reference.py or an exemption naming its decision record;
- above 1, a crate names the decision record that states its period
  authority.

--write rewrites levels.json; --check fails if it is stale. Either fails on
any rule broken.
"""

import argparse
import importlib.util
import json
import sys
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parent.parent
PREFIX = "format198x-"
LEVELS = ROOT / "levels.toml"
OUTPUT = ROOT / "levels.json"
NAMES = {0: "graduated", 1: "witnessed", 2: "grounded", 3: "stable"}


def workspace_crates():
    crates = set()
    for manifest in (ROOT / "crates").glob("*/Cargo.toml"):
        name = tomllib.loads(manifest.read_text())["package"]["name"]
        crates.add(name.removeprefix(PREFIX))
    return crates


def reference_crates():
    spec = importlib.util.spec_from_file_location(
        "reference", ROOT / "scripts" / "check-reference.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return {check["crate"] for check in module.CHECKS.values()}


def repo_file(value):
    return not value.startswith("https://") and (ROOT / value).is_file()


def problems(levels, crates, witnessed):
    found = []
    for missing in sorted(crates - levels.keys()):
        found.append(f"{missing}: workspace crate has no entry")
    for unknown in sorted(levels.keys() - crates):
        found.append(f"{unknown}: entry names no workspace crate")
    for crate, entry in sorted(levels.items()):
        level = entry.get("level")
        if level not in NAMES:
            found.append(f"{crate}: level must be 0 to 3, not {level!r}")
            continue
        evidence = entry.get("evidence", [])
        for link in evidence:
            if not (link.startswith("https://") or repo_file(link)):
                found.append(
                    f"{crate}: evidence {link!r} is neither a URL nor a file here"
                )
        if level >= 1:
            if not evidence:
                found.append(f"{crate}: level {level} needs evidence links")
            exemption = entry.get("exemption")
            if exemption is not None and not repo_file(exemption):
                found.append(
                    f"{crate}: exemption {exemption!r} is not a decision record here"
                )
            if crate not in witnessed and exemption is None:
                found.append(
                    f"{crate}: level {level} needs a check in scripts/check-reference.py or an exemption"
                )
        if level >= 2:
            decision = entry.get("decision")
            if decision is None or not repo_file(decision):
                found.append(
                    f"{crate}: level {level} needs `decision`, the record naming its period authority"
                )
    return found


def render(levels):
    crates = {}
    for crate, entry in sorted(levels.items()):
        crates[f"{PREFIX}{crate}"] = {
            "level": entry["level"],
            "name": NAMES[entry["level"]],
            "evidence": entry.get("evidence", []),
        }
    return json.dumps({"source": "levels.toml", "crates": crates}, indent=2) + "\n"


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument(
        "--check", action="store_true", help="fail if levels.json is stale"
    )
    mode.add_argument("--write", action="store_true", help="rewrite levels.json")
    args = parser.parse_args()

    levels = tomllib.loads(LEVELS.read_text())
    found = problems(levels, workspace_crates(), reference_crates())
    for problem in found:
        print(f"levels.toml: {problem}", file=sys.stderr)
    if found:
        return 1
    rendered = render(levels)
    if args.write:
        OUTPUT.write_text(rendered)
        return 0
    if not OUTPUT.is_file() or OUTPUT.read_text() != rendered:
        print("levels.json is stale: run scripts/levels.py --write", file=sys.stderr)
        return 1
    counts = {}
    for entry in levels.values():
        counts[entry["level"]] = counts.get(entry["level"], 0) + 1
    print(", ".join(f"{counts.get(n, 0)} {NAMES[n]}" for n in NAMES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
