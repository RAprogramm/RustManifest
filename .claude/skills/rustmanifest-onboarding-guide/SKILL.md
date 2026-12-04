---
name: rustmanifest-onboarding-guide
description: >
  Produce an evidence-backed onboarding tour of a Rust crate or workspace:
  what the program does from outside, how modules depend on each other,
  which types are central, where the outside-world boundaries are. Use
  whenever a user (or their new teammate) asks what a Rust project or crate
  does, how it is structured, where to start reading, or wants an
  architecture orientation report that goes deeper than a README.
---

# Onboarding guide

A newcomer's first hour should be spent on evidence, on archaeology. The
engine already knows what the program does for an outside observer, which
module calls which, and which types everything revolves around — the tour
assembles that into one readable document, each claim verifiable against
engine output.

## Workflow

1. Build the tour: `python3 scripts/tour.py <path> [--top N] > TOUR.md`.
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
