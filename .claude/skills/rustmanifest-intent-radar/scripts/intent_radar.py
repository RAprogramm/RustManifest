#!/usr/bin/env python3
"""Intent radar: surface features the code is already asking for.

A call that only an uninstalled ability could satisfy is the author's
stated intent: the code says "I want X" before X exists. The engine
derives these as facts; this script drives the `rustmanifest-mcp`
server over stdio JSON-RPC (no Claude session needed) and aggregates
the intents into a deduplicated backlog with the citing function as
evidence.

Usage: intent_radar.py PATH [PATH...] [--json]
"""

import argparse
import json
import subprocess
import sys


def call_intents(path: str) -> list[dict]:
    msgs = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2024-11-05", "capabilities": {},
            "clientInfo": {"name": "intent-radar", "version": "0.1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
            "name": "derived_intents", "arguments": {"path": path}}},
    ]
    payload = "".join(json.dumps(m) + "\n" for m in msgs)
    proc = subprocess.run(
        ["rustmanifest-mcp"], input=payload,
        capture_output=True, text=True, timeout=600,
    )
    if proc.returncode != 0 and not proc.stdout:
        sys.exit(f"rustmanifest-mcp failed: {proc.stderr.strip()}")
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if msg.get("id") == 2:
            result = msg.get("result", {})
            if result.get("isError"):
                sys.exit(f"engine refused {path}: {result}")
            return result.get("structuredContent", {}).get("intents", [])
    sys.exit(f"no intents response received for {path}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="+")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    seen: set[str] = set()
    intents: list[dict] = []
    for path in args.paths:
        for intent in call_intents(path):
            key = json.dumps(intent, sort_keys=True, default=str)
            if key not in seen:
                seen.add(key)
                intents.append(intent)

    if args.json:
        print(json.dumps(intents, indent=2))
    elif not intents:
        print(f"no derived intents under: {', '.join(args.paths)}")
        print("the code asks for nothing it does not already have")
    else:
        print(f"intent backlog derived from {', '.join(args.paths)}: {len(intents)} entries")
        print(json.dumps(intents, indent=2))


if __name__ == "__main__":
    main()
