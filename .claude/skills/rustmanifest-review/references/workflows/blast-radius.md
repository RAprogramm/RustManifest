# Blast radius

The engine records every resolved call edge as a fact, so the set of functions
transitively depending on something is derivable evidence, not a search
approximation. Use it to size a change before making it.

## Workflow

1. Run the bundled script (paths relative to the skill directory):
   `python3 scripts/blast_radius.py <function> [path] [--json]`.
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

- Trait dispatch through generic code may be unbound without a SCIP index;
  mention this when the workspace uses heavy generics.
- Report the target's own effects too — a change at the target propagates
  through calls and through side effects independently.
