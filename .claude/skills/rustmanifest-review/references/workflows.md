# Code-backed workflows

Each workflow pairs a bundled script in `scripts/` with the engine. Scripts take paths relative to the working directory; all output is engine facts.

---

# Blast radius

The engine records every resolved call edge as a fact, so the set of functions
transitively depending on something is derivable evidence, not a search
approximation. Use it to size a change before making it.

## Workflow

1. Run the bundled script:
   `python3 ../scripts/blast_radius.py <function> [path] [--json]`.
   It runs `rustmanifest facts`, builds the reverse call graph from workspace-
   resolved edges only (`crate::` free functions and `Type::method` on
   workspace types), and walks callers transitively.
2. Report affected functions grouped by depth: depth 1 breaks immediately,
   deeper levels break through the chain shown. Each line carries the
   function's behavioral role and its transitive outside-world effects —
   a caller with `fs` or `net` in its effects means the change can leak
   past a boundary.
3. For a specific consequence question ("will this change touch the
   database?"), filter the affected set by `transitive_effects` instead of
   eyeballing the list.
4. Cross-check a surprising result with `rustmanifest ask <caller> <effect>`
   or the MCP `whence_value` before claiming it.

## Boundaries of the answer

- Unresolved edges (`?::`) are skipped: the radius is a floor, not a ceiling.
  If coverage is low (`rustmanifest coverage <path> --unresolved`), say so.
- Trait dispatch through generic code may be unbound without a SCIP index;
  mention this when the workspace uses heavy generics.
- Report the target's own effects too — a change at the target propagates
  through calls and through side effects independently.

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
   `python3 ../scripts/check_boundaries.py <path> --forbid <effects> [--transitive] [--json]`.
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

---

# Intent radar

Code states intent before it writes TODOs: a call that only an uninstalled
ability could satisfy proves the author wanted that ability. The engine
derives these as facts with the citing function as evidence, turning "what
should we build next" from opinion into a readable record.

## Workflow

1. Run the bundled script over the scope:
   `python3 ../scripts/intent_radar.py <path> [path...] [--json]`.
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

---

# Store auditor

State accumulates and nobody re-asks why. The engine can answer, per store,
what declaration makes it a store, which verbs are proven at its own bytes,
which routes serve it, and which writes announce it — so an audit is a set
of evidence-backed verdicts, not a reading session.

## Workflow

1. Enumerate candidates:
   `python3 ../scripts/store_candidates.py <path> [--json]` lists every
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

---

# Onboarding guide

A newcomer's first hour should be spent on evidence, on archaeology. The
engine already knows what the program does for an outside observer, which
module calls which, and which types everything revolves around — the tour
assembles that into one readable document, each claim verifiable against
engine output.

## Workflow

1. Build the tour: `python3 ../scripts/tour.py <path> [--top N] > TOUR.md`.
   It runs `meaning` (entry points and their outside-world effects),
   `graph --kind modules` (dependency diagram), and `overview` (central
   types, roles, boundaries, contended state) and stitches them.
2. Lead the reader with the outside view first: what the program does at
   all, which entry points exist, what each touches in the world. A
   "no process entry point found" line means it is a library — say so and
   point at its main types from the overview instead.
3. Then the module map: name the 2-3 modules everything flows through
   (most incoming/outgoing edges) and suggest them as the reading start.
4. Close with the engine's ranked facts: central types, most contended
   state, learned conventions — these are the places a newcomer will
   actually have to understand.
5. For follow-up questions during onboarding ("who calls X?", "does this
   touch the DB?"), answer with the engine (`facts --filter`, `ask`)
   rather than free-reading; keep the tour as the shared ground truth.

## Boundaries of the answer

- The tour reflects resolved facts: run `rustmanifest coverage <path>`
  first for a big crate and mention unresolved spots so the newcomer
  knows where the map has blank areas.

---

# Architecture archaeologist

Architecture does not collapse; it settles. The engine ranks the sediment:
which modules cycle, which types everything connects through, which state
everyone contends for, and which layers the code actually formed. This skill
turns those rankings into a map of where to intervene.

## Workflow

1. Extract the structural sections:
   `python3 ../scripts/swamp_map.py <path> [--top N]` — module map with cycle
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

---

# Project knowledge base

The engine keeps a per-function fact record — reads, writes, calls, effects,
roles — which is a queryable knowledge base about the project's structure.
Answering from it beats re-reading: answers are byte-grounded facts, and the
same question always gets the same answer until the code changes.

## Workflow

1. Translate the question into a query and run it:
   `python3 ../scripts/kb_query.py <query> <target> <path>` with queries
   `who-writes`, `who-reads`, `who-calls`, `what-calls`, `effects`, `role`.
   The script runs `rustmanifest facts` once and answers from the record.
2. Quote the fact list as the answer; each entry is a function name the
   user can jump to. For "why" follow-ups (not "who/what"), hand off to
   `rustmanifest ask <function> <effect>` which prints the inference chain.
3. For value-provenance questions ("where does this return value come
   from?"), use the MCP `whence_value` tool — it cites written positions
   with byte ranges.
4. Keep answers honest: an empty result means no recorded fact, not
   "impossible". If the question involves macro-generated code, rerun
   with `rustmanifest facts --expand` and say the expanded universe
   excludes `#[cfg(test)]` modules.

## Boundaries of the answer

- Facts cover resolved workspace code; unresolved edges and external crates
  are outside the record — state that when an answer's completeness matters.
- The record is per analysis run: after large edits, rerun rather than
  reusing yesterday's output.
