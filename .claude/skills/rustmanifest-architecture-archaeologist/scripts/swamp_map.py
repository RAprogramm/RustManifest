#!/usr/bin/env python3
"""Architecture archaeologist: extract the shape-of-code sections.

Runs `rustmanifest overview` and prints only the sections that reveal
structural sediment: module map with cycle warnings, central types,
most contended state, and inferred layers — the material for judging
where a codebase is turning into a swamp and why.

Usage: swamp_map.py PATH [--top N]
"""

import argparse
import subprocess
import sys

SECTIONS = ("Modules", "Central types", "Most contended state", "Inferred layers")


def extract(overview: str) -> list[str]:
    out, keep = [], False
    for line in overview.splitlines():
        if line.startswith("## "):
            keep = line[3:].strip() in SECTIONS
        if keep:
            out.append(line)
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path")
    parser.add_argument("--top", type=int, default=10)
    args = parser.parse_args()

    proc = subprocess.run(
        ["rustmanifest", "overview", args.path, "--top", str(args.top)],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if proc.returncode != 0:
        sys.exit(f"engine failed: {proc.stderr.strip()}")

    lines = extract(proc.stdout)
    if not lines:
        sys.exit(f"no structural sections found under {args.path}")
    print(f"# Architecture shape: {args.path}\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
