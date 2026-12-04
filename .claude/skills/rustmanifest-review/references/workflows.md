# Code-backed workflows

Each workflow pairs a bundled script in `scripts/` with the engine. Scripts
take paths relative to the working directory; all output is engine facts.
Read only the file for the script you are about to use:

- `workflows/blast-radius.md` — what breaks if a function changes
- `workflows/boundary-guard.md` — enforce an effect promise ("never does I/O")
- `workflows/intent-radar.md` — features the code already asks for
- `workflows/store-auditor.md` — audit why state is kept
- `workflows/onboarding-guide.md` — assemble a newcomer tour
- `workflows/archaeologist.md` — map structural rot
- `workflows/knowledge-base.md` — answer structural questions from facts

## Boundaries of the answer (all workflows)

- Unresolved call edges (`?::`) are skipped everywhere: a clean or empty
  result is a floor, not a ceiling. When a result will be trusted as a gate,
  drive planning, or justify deletions, pair it with
  `rustmanifest coverage <path> --unresolved` and state the coverage.
