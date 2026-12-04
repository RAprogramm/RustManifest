#!/usr/bin/env python3
"""Enumerate store candidates: every write target recorded under a path.

Runs `rustmanifest facts` and lists the distinct `Owner.field` write
targets (unresolved `?.field` targets dropped), each with the functions
that write it. These are the candidates to audit with the engine's
`why_kept` answer: which of them the program truly keeps, and which
are written but never justified.

Usage: store_candidates.py PATH [--json]
"""

import argparse
import json
import subprocess
import sys
from collections import defaultdict


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    proc = subprocess.run(
        ["rustmanifest", "facts", args.path],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if proc.returncode != 0:
        sys.exit(f"engine failed: {proc.stderr.strip()}")
    facts = json.loads(proc.stdout)

    writers: dict[str, list[str]] = defaultdict(list)
    for fn in facts:
        for target in fn.get("writes") or []:
            if not target.startswith("?."):
                writers[target].append(fn["function"])

    if args.json:
        print(json.dumps(dict(sorted(writers.items())), indent=2))
    elif not writers:
        print(f"no recorded write targets under {args.path}")
    else:
        print(f"store candidates under {args.path}: {len(writers)}")
        for target in sorted(writers):
            print(f"  {target}  <- {', '.join(sorted(set(writers[target])))}")


if __name__ == "__main__":
    main()
