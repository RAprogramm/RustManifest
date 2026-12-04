---
name: rustmanifest-boundary-guard
description: >
  Enforce architectural effect boundaries in Rust code: "this module/crate
  must never touch the filesystem, network, database, processes, env, or
  console". Use whenever the user declares or implies a purity rule (pure
  core, no-io layer, domain layer must stay side-effect-free, "prove this
  code doesn't do X"), wants to catch silent effect leaks through
  abstractions, or wants a CI-style gate on Rust code boundaries in
  conversation. Verdicts come from recorded effect facts, with per-function
  evidence.
---

# Boundary guard

Architectural promises ("the domain layer never does I/O") rot silently: a
helper two layers down starts reading a file and nothing complains. The engine
records effects per function — direct and transitive — so a boundary promise
is a checkable claim.

## Workflow

1. Establish the rule with the user if unstated: which path, which forbidden
   effects (`fs`, `net`, `process`, `env`, `console`, `db-read`, `db-write`,
   `db`, `unsafe`).
2. Run the bundled script:
   `python3 scripts/check_boundaries.py <path> --forbid <effects> [--transitive] [--json]`.
   Exit code 0 = boundary holds, 1 = violated; every violation names the
   function, its file, its role, and whether the effect is direct or reached
   transitively through calls.
3. Add `--transitive` to catch leaks through abstractions — the case plain
   grep never sees. Report direct violations first; transitive ones show the
   call chain that smuggled the effect.
4. For each violation, decide with the user: genuine leak (fix by moving the
   effect to the boundary layer) or the rule's scope was drawn wrong.
   `rustmanifest ask <function> <effect>` prints the engine's step-by-step
   inference to settle disputes.
5. Re-run after fixes until exit 0; the clean re-run is the proof to report.

## Boundaries of the answer

- Unresolved call edges are skipped, so a held boundary is a floor: pair with
  `rustmanifest coverage <path> --unresolved` when the result will be trusted
  as a gate.
- The script is the gate; wire the same command into CI if the user wants the
  promise enforced beyond conversation.
