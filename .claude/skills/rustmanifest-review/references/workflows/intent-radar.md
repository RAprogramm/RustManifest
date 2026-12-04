# Intent radar

Code states intent before it writes TODOs: a call that only an uninstalled
ability could satisfy proves the author wanted that ability. The engine
derives these as facts with the citing function as evidence, turning "what
should we build next" from opinion into a readable record.

## Workflow

1. Run the bundled script over the scope (paths relative to the skill
   directory): `python3 scripts/intent_radar.py <path> [path...] [--json]`.
   It drives `rustmanifest-mcp` over stdio, calls `derived_intents` per
   path, and deduplicates the backlog.
2. Present each intent as: the asking function, the call that cannot be
   satisfied, and the engine's fact/reason pair — the backlog entry cites
   its own evidence, so the user can verify each line.
3. Triage with the user: an intent is either work to do (install the
   ability: impl the trait, add the feature) or dead code to delete.
   `rustmanifest explain` on related rules, or `rustmanifest ask` on the
   asking function, settles edge cases.
4. An empty radar is a real result: the code asks for nothing it does not
   already have — say exactly that.

## Boundaries of the answer

- The script needs the `rustmanifest-mcp` binary (same engine, stdio
  JSON-RPC); it does not require a configured MCP connection in Claude.
