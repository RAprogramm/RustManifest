#!/usr/bin/env python3
"""Blast radius: which functions break if the target changes.

Runs `rustmanifest facts` over a path, builds the reverse call graph from
recorded call facts, and walks callers transitively from the target.
Only workspace-resolved edges are followed: `crate::name` free functions
and `Type::method` where the type is defined in the analyzed workspace;
unresolved (`?::`) and external calls are skipped, so the radius is
evidence, not guesswork.

Usage: blast_radius.py FUNCTION [PATH] [--json]
"""

import argparse
import json
import subprocess
import sys
from collections import deque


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


def workspace_types(facts: list[dict]) -> set[str]:
    return {f["function"].split("::")[0] for f in facts if "::" in f["function"]}


def resolve(callee: str, names: set[str], types: set[str]) -> str | None:
    if callee.startswith("crate::"):
        bare = callee[len("crate::"):]
        return next((n for n in names if n == bare or n.endswith("::" + bare)), None)
    head = callee.split("::")[0]
    if head in types:
        return callee if callee in names else None
    return None


def reverse_graph(facts: list[dict]) -> dict[str, list[str]]:
    names = {f["function"] for f in facts}
    types = workspace_types(facts)
    callers: dict[str, list[str]] = {}
    for fn in facts:
        for callee in fn.get("calls") or []:
            target = resolve(callee, names, types)
            if target and target != fn["function"]:
                callers.setdefault(target, []).append(fn["function"])
    return callers


def blast(target: str, callers: dict[str, list[str]]) -> list[dict]:
    seen = {target}
    queue = deque([(target, 0)])
    hits: list[dict] = []
    while queue:
        current, depth = queue.popleft()
        for caller in callers.get(current, []):
            if caller in seen:
                continue
            seen.add(caller)
            hits.append({"function": caller, "depth": depth + 1})
            queue.append((caller, depth + 1))
    return hits


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("function")
    parser.add_argument("path", nargs="?", default=".")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    facts = load_facts(args.path)
    by_name = {f["function"]: f for f in facts}
    target = next(
        (n for n in by_name if n == args.function or n.endswith("::" + args.function)),
        None,
    )
    if target is None:
        sys.exit(f"function {args.function!r} not found under {args.path}")

    hits = blast(target, reverse_graph(facts))
    for hit in hits:
        fn = by_name.get(hit["function"], {})
        hit["file"] = fn.get("file", "")
        hit["role"] = fn.get("role", "")
        hit["transitive_effects"] = sorted(set(fn.get("transitive-effects") or []))

    if args.json:
        print(json.dumps({"target": target, "affected": hits}, indent=2))
        return

    print(f"blast radius of {target}: {len(hits)} affected functions")
    for hit in sorted(hits, key=lambda h: (h["depth"], h["function"])):
        effects = ",".join(hit["transitive_effects"]) or "-"
        print(f"  depth {hit['depth']}  {hit['function']}  [{hit['role']}]  effects: {effects}")


if __name__ == "__main__":
    main()
