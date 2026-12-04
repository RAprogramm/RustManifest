---
name: rustmanifest-project-knowledge-base
description: >
  Answer structural questions about a Rust project from its recorded fact
  base: who writes or reads a field, who calls a function, what a function
  calls, its effects and behavioral role. Use whenever the user asks
  fact-lookup questions about Rust code ("what writes this field", "who
  calls this", "what does this function touch", "what kind of function is
  this") and wants verified answers from an engine-maintained knowledge
  base instead of grep.
---

# Project knowledge base

The engine keeps a per-function fact record — reads, writes, calls, effects,
roles — which is a queryable knowledge base about the project's structure.
Answering from it beats re-reading: answers are byte-grounded facts, and the
same question always gets the same answer until the code changes.

## Workflow

1. Translate the question into a query and run it:
   `python3 scripts/kb_query.py <query> <target> <path>` with queries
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
