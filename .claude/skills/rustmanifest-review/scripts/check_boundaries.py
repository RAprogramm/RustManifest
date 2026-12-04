#!/usr/bin/env python3
"""Boundary guard: prove a path keeps its declared effect-free promise.

Runs `rustmanifest facts` over a path and reports every function whose
recorded effects violate the forbidden set. Direct effects are hard
violations; transitive ones (reached through calls) are leaks through
abstractions — the interesting kind. Evidence per violation is the
function's own effect sites.

Usage: check_boundaries.py PATH --forbid fs,net[,db-read,db-write,process,env,console,unsafe]
                        [--transitive] [--json]

Exit code 0 when the boundary holds, 1 when violated.
"""

import argparse
import json
import subprocess
import sys

EFFECTS = {"fs", "net", "process", "env", "console", "db-read", "db-write", "db", "unsafe"}


def load_facts(path: str) -> list[dict]:
    proc = subprocess.run(
        ["rustmanifest", "facts", path],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if proc.returncode != 0:
        sys.exit(f"engine failed: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path")
    parser.add_argument("--forbid", required=True)
    parser.add_argument("--transitive", action="store_true")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    forbidden = {e.strip() for e in args.forbid.split(",")} - {""}
    unknown = forbidden - EFFECTS
    if unknown:
        sys.exit(f"unknown effects: {', '.join(sorted(unknown))}; known: {', '.join(sorted(EFFECTS))}")

    violations = []
    for fn in load_facts(args.path):
        direct = forbidden & set(fn.get("effects") or [])
        trans = forbidden & set(fn.get("transitive-effects") or []) if args.transitive else set()
        if direct or trans:
            violations.append({
                "function": fn["function"],
                "file": fn.get("file", ""),
                "direct": sorted(direct),
                "transitive": sorted(trans - direct),
                "role": fn.get("role", ""),
            })

    if args.json:
        print(json.dumps({"path": args.path, "forbidden": sorted(forbidden),
                          "violations": violations}, indent=2))
    else:
        if not violations:
            print(f"boundary holds: no function under {args.path} carries {sorted(forbidden)}")
        else:
            print(f"boundary violated under {args.path}: {len(violations)} functions")
            for v in violations:
                kind = "direct" if v["direct"] else "transitive"
                effs = ",".join(v["direct"] + v["transitive"])
                print(f"  [{kind}] {v['function']} ({v['file']}) — {effs}, role: {v['role']}")
    sys.exit(1 if violations else 0)


if __name__ == "__main__":
    main()
