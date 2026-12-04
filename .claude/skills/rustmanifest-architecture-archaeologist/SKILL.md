---
name: rustmanifest-architecture-archaeologist
description: >
  Map where a Rust codebase is structurally settling: module dependency
  cycles, central god-types, most contended state, and inferred layer
  boundaries, read from recorded facts. Use whenever the user asks where
  the architecture rot is, which types are too central, whether layers
  leaked, what creates cycles, or wants a structural health map of a Rust
  crate or workspace before a refactor — evidence over vibes.
---

# Architecture archaeologist

Architecture does not collapse; it settles. The engine ranks the sediment:
which modules cycle, which types everything connects through, which state
everyone contends for, and which layers the code actually formed. This skill
turns those rankings into a map of where to intervene.

## Workflow

1. Extract the structural sections:
   `python3 scripts/swamp_map.py <path> [--top N]` — module map with cycle
   warnings, central types by connection count, most contended state, and
   inferred layers, all from `rustmanifest overview`.
2. Read the map with the user:
   - module cycles: each cycle is a refactor candidate; `rustmanifest graph
     <path> --kind modules` shows the exact edges to cut.
   - central types with high connection counts: god-type candidates — check
     whether the centrality is real cohesion (many small reads) or sprawl
     (writes from everywhere).
   - most contended state: many writers on one field is where coordination
     bugs live; `rustmanifest facts <path> --filter <Type>` lists them.
   - inferred layers that contradict the intended ones: layer leakage —
     boundary-guard the intended boundary to keep it honest.
3. For each finding, cite the engine's own numbers (connections, edges,
   writers) — the map is reproducible, so the user can re-run and match.
4. Pair with `rustmanifest graph <path> --kind types` when the question is
   about type aggregation sprawl rather than module dependencies.

## Boundaries of the answer

- Rankings reflect resolved facts; low coverage (`rustmanifest coverage`)
  means the map is under-revealing — say so before calling a crate clean.
