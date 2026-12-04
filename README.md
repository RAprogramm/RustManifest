<img width="1198" height="798" alt="small_manifest_logo" src="https://github.com/user-attachments/assets/fefa6b97-3857-4e10-b9f2-1e416b3dc0c2" />

<p align="right">
  <strong>English</strong> | <a href="./README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml"><img src="https://github.com/RAprogramm/RustManifest/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/v/rustmanifest-cli.svg?logo=rust&color=blue" alt="Version"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/msrv/rustmanifest-cli?logo=rust&label=MSRV&color=blue" alt="MSRV"></a>
  <a href="https://crates.io/crates/rustmanifest-cli"><img src="https://img.shields.io/crates/l/rustmanifest-cli?color=blue" alt="License"></a>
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

## Workspace crates

<details>
<summary><code>rustmanifest-schema</code> — canonical JSON Schemas and Rust types</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-schema.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-schema)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-schema?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-schema)
[![License](https://img.shields.io/crates/l/rustmanifest-schema?color=blue)](https://crates.io/crates/rustmanifest-schema)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-schema)](https://docs.rs/rustmanifest-schema)

Rule, Finding, Config, MethodologyResource. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-rules-core</code> — default rules pack and fixtures</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-rules-core.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-rules-core?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![License](https://img.shields.io/crates/l/rustmanifest-rules-core?color=blue)](https://crates.io/crates/rustmanifest-rules-core)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-rules-core)](https://docs.rs/rustmanifest-rules-core)

Rules parsed from the methodology and bundled with fixtures. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-engine</code> — tiered analysis engine</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-engine.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-engine)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-engine?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-engine)
[![License](https://img.shields.io/crates/l/rustmanifest-engine?color=blue)](https://crates.io/crates/rustmanifest-engine)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-engine)](https://docs.rs/rustmanifest-engine)

Pattern, AST, and semantic analysis tiers. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-config</code> — rustmanifest.toml loader and resolver</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-config.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-config)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-config?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-config)
[![License](https://img.shields.io/crates/l/rustmanifest-config?color=blue)](https://crates.io/crates/rustmanifest-config)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-config)](https://docs.rs/rustmanifest-config)

Profiles, overrides, and pragmas. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-report</code> — output renderers</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-report.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-report)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-report?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-report)
[![License](https://img.shields.io/crates/l/rustmanifest-report?color=blue)](https://crates.io/crates/rustmanifest-report)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-report)](https://docs.rs/rustmanifest-report)

JSON, SARIF 2.1.0, and TTY renderers. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-mcp</code> — MCP server</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-mcp.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-mcp?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![License](https://img.shields.io/crates/l/rustmanifest-mcp?color=blue)](https://crates.io/crates/rustmanifest-mcp)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-mcp)](https://docs.rs/rustmanifest-mcp)

Exposes the engine as MCP tools, resources, and prompts. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-lsp</code> — LSP server (skeleton)</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-lsp.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-lsp?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![License](https://img.shields.io/crates/l/rustmanifest-lsp?color=blue)](https://crates.io/crates/rustmanifest-lsp)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-lsp)](https://docs.rs/rustmanifest-lsp)

Editor integration over LSP. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-cli</code> — command-line frontend</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-cli.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-cli)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-cli?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-cli)
[![License](https://img.shields.io/crates/l/rustmanifest-cli?color=blue)](https://crates.io/crates/rustmanifest-cli)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-cli)](https://docs.rs/rustmanifest-cli)

The `rustmanifest` binary. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-ci</code> — CI generator</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-ci.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-ci)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-ci?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-ci)
[![License](https://img.shields.io/crates/l/rustmanifest-ci?color=blue)](https://crates.io/crates/rustmanifest-ci)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-ci)](https://docs.rs/rustmanifest-ci)

Generates per-platform CI configuration. Not currently listed in `release-plz.toml`.
</details>

<details>
<summary><code>rustmanifest-eval</code> — evaluation harness (internal)</summary>

`publish = false`. Evaluation harness for corpus runs, baselines, and performance budgets.
</details>

<details>
<summary><code>rustmanifest-learn</code> — interpretable learning layer</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-learn.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-learn)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-learn?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-learn)
[![License](https://img.shields.io/crates/l/rustmanifest-learn?color=blue)](https://crates.io/crates/rustmanifest-learn)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-learn)](https://docs.rs/rustmanifest-learn)

Tsetlin clauses over the behavioral fact base. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-resolve</code> — resolution overlay</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-resolve.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-resolve?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![License](https://img.shields.io/crates/l/rustmanifest-resolve?color=blue)](https://crates.io/crates/rustmanifest-resolve)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-resolve)](https://docs.rs/rustmanifest-resolve)

Name and type resolution overlay from a loaded cargo workspace. Not currently listed in `release-plz.toml`.
</details>

<details>
<summary><code>rustmanifest-workspace</code> — workspace discovery and publish order</summary>

[![Version](https://img.shields.io/crates/v/rustmanifest-workspace.svg?logo=rust&color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![MSRV](https://img.shields.io/crates/msrv/rustmanifest-workspace?logo=rust&label=MSRV&color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![License](https://img.shields.io/crates/l/rustmanifest-workspace?color=blue)](https://crates.io/crates/rustmanifest-workspace)
[![docs.rs](https://img.shields.io/docsrs/rustmanifest-workspace)](https://docs.rs/rustmanifest-workspace)

Cargo workspace discovery, publishability, and dependency-first publish order. Release-plz: enabled.
</details>

<details>
<summary><code>rustmanifest-fixture</code> — test fixture support (internal)</summary>

`publish = false`. Compiler-settled test fixture support.
</details>

## Quality

Hardened CI: MSRV gate, clippy at `deny` (all/pedantic/nursery/cargo),
`cargo-audit`/`cargo-deny`, miri, sanitizers, `cargo-careful`, fuzzing,
`cargo-geiger`, plus self-analysis of this repository by the engine itself.
MIT licensed, REUSE 3.x compliant.
