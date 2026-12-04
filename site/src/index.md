# RustManifest

A Rust review engine where no finding is a matter of taste.

RustManifest records facts about your code — call edges, reads and writes,
outside-world effects, value provenance — and derives every finding from
those facts. Each result carries a rule id, a severity, an exact location,
and a `rustmanifest://` rationale URI that resolves to the methodology
section behind it, plus the engine's own reasoning trace. Every claim is
verifiable, or you did not get it from this engine.

## What lives where

- **The engine** (`rustmanifest`) — a CLI that reviews code, prints the fact
  base, traces effects and value provenance, and explains every rule.
- **The MCP server** (`rustmanifest-mcp`) — the same understanding over
  JSON-RPC/stdio for AI agents, with thirteen tools.
- **The methodology** — the documents every rationale URI resolves to,
  collected in the [methodology section](methodology/INDEX.md) of this book.
- **The roadmap** — [what shipped and what is next](roadmap.md).

## Principles

- **Facts, not opinions.** Rules are executable checks over a recorded fact
  base (AST, module graph, type graph, behavioral and value facts), not
  regexes over source text.
- **No clippy duplication.** Where clippy is strictly better, the engine
  delegates (`check --delegate-clippy`) instead of reimplementing.
- **Every finding is traceable.** The `trace` field shows the fact/reason
  chain; `explain RM-SEC-001` prints severity, tier, and the methodology
  excerpt behind the rationale URI.
- **Built for agents.** Findings, facts, overviews and intents reach LLM
  clients through MCP and the bundled Claude Code skill with the same
  rationale URIs.

Start with the [Quickstart](quickstart.md), then keep
[the CLI reference](reference/cli.md) open.
