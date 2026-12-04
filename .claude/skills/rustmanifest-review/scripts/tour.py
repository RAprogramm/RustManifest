#!/usr/bin/env python3
"""Assemble an evidence-backed onboarding tour of a Rust path.

Runs three engine passes and stitches them into one Markdown document:
`meaning` (what the program does for an observer outside the process),
`graph --kind modules` (module dependency diagram), and `overview`
(central types, roles, boundaries, contended state). Every statement in
the tour is engine output, so a newcomer can verify each claim.

Usage: tour.py PATH [--top N] > TOUR.md
"""

import argparse
import subprocess
import sys


def run(cmd: list[str]) -> str:
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=600)
    if proc.returncode != 0:
        sys.exit(f"{' '.join(cmd)} failed: {proc.stderr.strip()}")
    return proc.stdout.strip()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path")
    parser.add_argument("--top", type=int, default=5)
    args = parser.parse_args()

    meaning = run(["rustmanifest", "meaning", args.path])
    graph = run(["rustmanifest", "graph", args.path, "--kind", "modules"])
    overview = run(["rustmanifest", "overview", args.path, "--top", str(args.top)])

    print(f"# Onboarding tour: {args.path}\n")
    print("## What the program does from the outside\n")
    print("Entry points and the effects each one provably has on the world:\n")
    print(meaning + "\n")
    print("## Module map\n")
    print("One node per module, one edge per resolved intra-crate dependency:\n")
    print(graph + "\n")
    print("## What the engine knows\n")
    print(overview + "\n")


if __name__ == "__main__":
    main()
