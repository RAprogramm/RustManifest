<img width="1198" height="798" alt="small_manifest_logo" src="https://github.com/user-attachments/assets/fefa6b97-3857-4e10-b9f2-1e416b3dc0c2" />

<p align="right">
  <strong>English</strong> | <a href="./README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml"><img src="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.version&label=version&logo=rust&color=blue" alt="Version"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.rust-version&label=MSRV&logo=rust&color=blue" alt="MSRV"></a>
  <a href="https://github.com/RAprogramm/RustManifest/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FRAprogramm%2FRustManifest%2Fmain%2FCargo.toml&query=workspace.package.license&label=license&color=blue" alt="License"></a>
  <a href="https://raprogramm.github.io/RustManifest/"><img src="https://img.shields.io/badge/docs-GitHub_Pages-blue" alt="Docs"></a>
</p>

**A Rust review engine where no finding is a matter of taste.**

RustManifest records facts about your code — call edges, reads and writes,
outside-world effects, value provenance — and derives every finding from
those facts. Each result carries a rule id, a severity, an exact location,
and a `rustmanifest://` rationale URI that resolves to the methodology
section behind it, plus the engine's own reasoning trace. You can verify
every claim, or you did not get it from this engine.

## Why it is different

- **Facts, not opinions.** Rules are executable checks over a recorded fact
  base (AST, module graph, type graph, behavioral and value facts), not
  regexes over source text.
- **No clippy duplication.** Where clippy is strictly better, the engine
  delegates (`check --delegate-clippy`) instead of reimplementing.
- **Every finding is traceable.** `trace` shows the fact/reason chain;
  `explain RM-SEC-001` prints the severity, tier, and methodology excerpt.
- **Built for agents.** A stdio MCP server and a Claude Code skill expose
  the same understanding to LLM clients — findings, facts, overviews,
  intents — with the same rationale URIs.

## Quick start

Not on crates.io yet; install from source:

```console
cargo install --git https://github.com/RAprogramm/RustManifest --bin rustmanifest --bin rustmanifest-mcp
rustmanifest check src/ --format tty
rustmanifest overview src/
rustmanifest explain RM-SEC-001
```

Exit codes: `0` clean, `1` findings present, `2` operational error, `3`
question refused because facts are insufficient — `check` is CI-shaped out of
the box (`--format sarif` for code scanning).

## What the CLI knows

| Command | Answers |
| --- | --- |
| `check` | run the rules pack over a path (`--fix`, `--format json/sarif/tty`) |
| `explain` | full derivation of a rule: severity, tier, rationale URI, excerpt |
| `overview` | everything the engine knows about a path in one report |
| `report` | everything the engine knows about the program in one pass |
| `meaning` | what the program does for an observer outside the process |
| `ask` | step-by-step effect inference: `ask main net`, `ask load fs` |
| `facts` | per-function behavioral facts as JSON (reads, writes, calls, effects) |
| `graph` | module or type dependency graph |
| `prescribe` | the canonical form the rule asks for, and what it buys |
| `coverage` | how much of the code the fact base actually resolved |
| `learn` | conventions learned from the codebase itself |
| `audit` | orchestrate tier-3 external verification tools (`pr` / `nightly` profiles) |
| `versions` | check version synchronisation across the workspace (`--fix` for `ra_ap` alignment) |
| `document` | emit the compiler documentation index for the workspace |
| `resolve` | produce a resolution overlay for type/call-aware analysis |

## MCP server

`rustmanifest-mcp` speaks JSON-RPC over stdio and reads paths inside its
workspace root. Add it to any MCP client:

```json
{
  "mcpServers": {
    "rustmanifest": { "command": "rustmanifest-mcp" }
  }
}
```

Thirteen tools: `review_file`, `review_path`, `check_rule`, `lint_structure`,
`explain_rule`, `project_overview`, `function_facts`, `suppressions`,
`deduce_trait`, `derived_intents`, `whence_value`, `why_kept`,
`learn_conventions`.

## Claude Code skill

Install the bundled review skill through the plugin marketplace:

```console
/plugin marketplace add RAprogramm/RustManifest
/plugin install rustmanifest-review@rustmanifest
```

The skill drives the engine for reviews, effect tracing, blast-radius
analysis, boundary gates, intent backlogs, store audits, onboarding tours
and structural fact lookups — every answer cites engine output you can
re-run.

## Editors

An LSP server (`rust-manifest`) is available in `crates/rustmanifest-lsp`;
integrations for VS Code and RustRover live in `editors/`. The LSP crate is
currently a skeleton, so editor support is still evolving.

## Documentation

- [Roadmap & status](./docs/ROADMAP.md) — canonical phase plan, what shipped, what is next
- [Code review methodology (EN)](./code-review-methodology/en/INDEX.md) · [методология (RU)](./code-review-methodology/ru/INDEX.md)
- [Contributor coding rules](./docs/CODING-RULES.md) · [Structure rules](./STRUCTURE.md)
- [Documentation site](https://raprogramm.github.io/RustManifest/)

## Quality

Hardened CI: MSRV gate, clippy at `deny` (all/pedantic/nursery/cargo),
`cargo-audit`/`cargo-deny`, miri, sanitizers, `cargo-careful`, fuzzing,
`cargo-geiger`, plus self-analysis of this repository by the engine itself.
MIT licensed, REUSE 3.x compliant.
