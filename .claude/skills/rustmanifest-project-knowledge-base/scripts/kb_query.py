#!/usr/bin/env python3
"""Project knowledge base: answer structural questions from recorded facts.

Runs `rustmanifest facts PATH` once and answers a query against the
recorded graph — who writes a field, who reads it, who calls a function,
what a function calls, its effects and role. Every answer is a fact
trace, not a text search.

Usage:
  kb_query.py who-writes FIELD PATH
  kb_query.py who-reads FIELD PATH
  kb_query.py who-calls FUNCTION PATH
  kb_query.py what-calls FUNCTION PATH
  kb_query.py effects FUNCTION PATH
  kb_query.py role FUNCTION PATH
"""

import argparse
import json
import subprocess
import sys


def load(path: str) -> list[dict]:
    proc = subprocess.run(
        ["rustmanifest", "facts", path],
        capture_output=True,
        text=True,
        timeout=600,
    )
    if proc.returncode != 0:
        sys.exit(f"engine failed: {proc.stderr.strip()}")
    return json.loads(proc.stdout)


def bare(name: str) -> str:
    return name.split("::")[-1]


def match(a: str, b: str) -> bool:
    return a == b or a.endswith("::" + b) or b.endswith("::" + a)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("query", choices=[
        "who-writes", "who-reads", "who-calls", "what-calls", "effects", "role"])
    parser.add_argument("target")
    parser.add_argument("path")
    args = parser.parse_args()

    facts = load(args.path)
    q, t = args.query, args.target
    hits: list[str] = []

    for fn in facts:
        name = fn["function"]
        if q == "who-writes" and any(match(w, t) for w in fn.get("writes") or []):
            hits.append(name)
        elif q == "who-reads" and any(match(r, t) for r in fn.get("reads") or []):
            hits.append(name)
        elif q == "who-calls" and any(match(c, t) for c in fn.get("calls") or []):
            hits.append(name)
        elif q == "what-calls" and match(name, t):
            hits.extend(fn.get("calls") or [])
        elif q in ("effects", "role") and match(name, t):
            if q == "effects":
                direct = sorted(set(fn.get("effects") or []))
                trans = sorted(set(fn.get("transitive-effects") or []))
                hits.append(f"direct: {', '.join(direct) or '-'}")
                hits.append(f"transitive: {', '.join(trans) or '-'}")
            else:
                hits.append(f"{name}: {fn.get('role', 'unknown')} ({fn.get('file', '')})")

    if not hits:
        print(f"no recorded facts for {q} {t!r} under {args.path}")
    else:
        print(f"{q} {t} — {len(hits)} fact(s):")
        for h in sorted(set(hits)):
            print(f"  {h}")


if __name__ == "__main__":
    main()
