---
name: rustmanifest-intent-radar
description: >
  Surface latent features a Rust codebase is already asking for: written
  calls that only an uninstalled ability (trait impl, constructor, feature)
  could satisfy are the author's stated intent recorded as fact. Use
  whenever the user asks what the code wants that it does not have yet,
  wants a fact-backed feature backlog from call sites, asks about missing
  trait impls or half-wired capabilities, or wants to find TODO-less
  intentions before planning work in a rustmanifest-analyzable workspace.
---

# Intent radar

Code states intent before it writes TODOs: a call that only an uninstalled
ability could satisfy proves the author wanted that ability. The engine
derives these as facts with the citing function as evidence, turning "what
should we build next" from opinion into a readable record.

## Workflow

1. Run the bundled script over the scope:
   `python3 scripts/intent_radar.py <path> [path...] [--json]`.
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

- Intents derive from resolved call sites only; a call hidden behind an
  unresolved edge is invisible, so pair a full-workspace sweep with
  `rustmanifest coverage --unresolved` when the backlog will drive planning.
- The script needs the `rustmanifest-mcp` binary (same engine, stdio
  JSON-RPC); it does not require a configured MCP connection in Claude.
