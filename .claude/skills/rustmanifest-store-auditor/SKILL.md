---
name: rustmanifest-store-auditor
description: >
  Audit why a Rust program keeps each piece of state: which stores are
  justified by declarations, readers, and routes, and which are written
  but never earned their keep. Use whenever the user asks why state is
  kept, suspects dead or unjustified caches or stored fields, wants a
  state-justification audit, or asks who reads/writes a store and what
  announces its writes, in a rustmanifest-analyzable workspace.
---

# Store auditor

State accumulates and nobody re-asks why. The engine can answer, per store,
what declaration makes it a store, which verbs are proven at its own bytes,
which routes serve it, and which writes announce it — so an audit is a set
of evidence-backed verdicts, not a reading session.

## Workflow

1. Enumerate candidates:
   `python3 scripts/store_candidates.py <path> [--json]` lists every
   recorded `Owner.field` write target with its writers. Cross-check with
   the `Most contended state` section of `rustmanifest overview <path>` —
   contended stores are the ones worth auditing first.
2. For each candidate the user cares about, ask the engine why it is kept:
   call the MCP `why_kept` tool with `path` and `store` (the `Owner.field`
   key). A refusal ("no store named X is recorded") is itself a verdict:
   the write target is not a kept store at this scope — widen the path to
   the crate that declares the type and retry before concluding.
3. Report per store: kept-because (declaration, proven verbs, serving
   routes, announcing writes) or refused, each with the engine's own
   conclusion text. Do not paraphrase a refusal into "no such field" —
   it means "not a store here", which may point at a misplaced type.
4. A store with writers but no readers and no routes is a dead-weight
   candidate: present it as such and let the user decide deletion; verify
   with `rustmanifest facts <path> --filter <Type>` that reads are truly
   absent before recommending removal.

## Boundaries of the answer

- Store records are scope-bound: audit at the path that declares the type,
  not the path that merely writes it.
- Unresolved write targets (`?.field`) are excluded from candidates; note
  coverage gaps when the audit will drive deletions.
