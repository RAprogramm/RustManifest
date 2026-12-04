---
name: rustmanifest-review
description: >
  Fact-based Rust code review and codebase intelligence with the RustManifest
  engine (the `rustmanifest` CLI and its MCP server). Use whenever the user
  asks to review Rust code, audit a Rust crate for quality, security or
  performance problems, explain a review finding or an `RM-*` rule, summarize
  what a Rust project does or how it is structured, trace which functions
  touch the outside world (fs, net, db, process, env, console, unsafe), ask
  what breaks if something changes, declare an effect boundary ("this module
  never does I/O"), ask what the code wants that it does not have yet, audit
  why state is kept, onboard onto a crate, map architectural rot, look up
  structural facts ("who writes this field"), or generate per-job CI
  configuration for a Rust project — even if they do not name
  RustManifest. Prefer this skill over ad-hoc code reading for any Rust
  review, effect-tracing, impact, or architecture question in a workspace the
  engine can analyze.
---

# RustManifest review

The engine derives every finding from recorded facts about the code, so no
finding is a matter of taste: each carries a rule id (`RM-*`), a severity, an
exact location, and a rationale URI that resolves to the methodology document
behind it. Your job is to run the engine, interpret its output honestly, and
present it so the reader can verify every claim themselves.

## Ground rules

- The engine is the source of truth for findings. Report what it reports; never
  invent findings it did not produce and never silently drop findings it did.
  If you disagree with a finding, still report it and add your note — the
  `trace` field shows the engine's own reasoning, cite it.
- Two access routes exist; use whichever is live. MCP tools (`review_path`,
  `explain_rule`, …) when the `rustmanifest` MCP server is connected; otherwise
  the CLI binary. Check once per session:
  `command -v rustmanifest || ls ~/.cargo/bin/rustmanifest`.
- The MCP server only reads paths inside its workspace root (the directory it
  started in). For anything outside that root, use the CLI.
- A review is a report, not a change. Do not edit code "because the engine said
  so" unless the user asked for fixes.

## Core workflows

### Review a path

1. Run the engine over the requested scope:
   `rustmanifest check <paths> --format json` (or MCP `review_path` /
   `review_file`). Pipe JSON to a file when the scope is large — a whole
   workspace can produce hundreds of findings.
2. Aggregate before presenting: count by severity (`error` > `warning` > `info`
   > `hint`) and by rule category (`SEC`, `IO`, `MEM`, `STRUCT`, `QUAL`,
   `META`). Lead with errors, summarize the long tail.
3. For every finding you surface, quote rule id, `file:line`, message, and the
   rationale URI. See `references/reporting.md` for the report template.

### Explain a finding or rule

`rustmanifest explain <RULE-ID>` (or MCP `explain_rule`) prints severity,
tier, rationale URI, and the methodology excerpt the URI resolves to. Use it
whenever the user asks "why" about a finding; quote the excerpt rather than
paraphrasing it loosely.

### Understand a project

- `rustmanifest overview <paths>` — everything the engine knows in one report.
- `rustmanifest meaning <paths>` — what the program does for an observer
  outside the process (entry points and their outside-world effects).
- `rustmanifest graph <paths> --kind modules|types` — architecture diagram.
- MCP `project_overview` renders the same knowledge as one Markdown report.

### Trace effects and data flow

- `rustmanifest ask <function> <effect> [paths]` — step-by-step inference for
  effects `fs`, `net`, `process`, `env`, `console`, `db-read`, `db-write`,
  `db`, `unsafe`.
- `rustmanifest facts <paths>` — behavioral facts of every function as JSON;
  `--active` skips pure readers, `--filter <substr>` narrows by name.
- MCP `function_facts`, `whence_value` (where a return value comes from),
  `why_kept` (why a store is kept), `derived_intents`.

### Audit suppressions

`suppressions` (MCP) lists every inline suppression with whether it was
actually used and which silences went stale. Use it when the user suspects
findings are being hidden.

### Canonical forms

`rustmanifest prescribe <paths> [--why]` prints the code the canonical form
asks for and what it buys; `--why` adds the full derivation. Use it when the
user wants the fix, not just the finding.

### Generate CI configuration

`rustmanifest-ci init --platform github|gitlab [--jobs a,b] [--force]`
generates CI with one file per job (`fmt`, `clippy`, `test`, `coverage`,
`audit`, `deny`, `versions`, `docs`); the main workflow keeps only triggers
and job references, so `enable`/`disable --job <id>` toggle a job without
touching its file and `list` shows each job's state. Use it when the user
wants CI for a Rust project; full flag surface in `references/cli.md`.

## Reading the output

Findings are a JSON array; each element has `rule-id`, `severity`,
`location.file`, `location.range`, `message`, `rationale-uri`, and a `trace`
of `{fact, reason}` steps. Full field guide, severity ladder, rule-category
map, and the report template: `references/reporting.md`.

## Code-backed workflows

Bundled scripts wrap the engine for questions beyond review; each prints
fact-grounded output the reader can re-verify. Full instructions live in
one file per script under `references/workflows/` — read that script's
file (and the shared boundaries note in `references/workflows.md`) before
first use:

- `scripts/blast_radius.py FUNCTION [PATH]` — what breaks if it changes
  (reverse call graph, transitive effects).
- `scripts/check_boundaries.py PATH --forbid fs,net` — effect-boundary
  gate; exit 0/1 makes it CI-shaped.
- `scripts/intent_radar.py PATH...` — features the code already asks for
  (drives `rustmanifest-mcp` over stdio).
- `scripts/store_candidates.py PATH` — write-target enumeration to feed
  `why_kept` audits.
- `scripts/tour.py PATH` — onboarding tour (`meaning` + `graph` + `overview`).
- `scripts/swamp_map.py PATH` — cycles, god-types, contended state, layers.
- `scripts/kb_query.py who-writes FIELD PATH` — fact lookups
  (`who-writes`, `who-reads`, `who-calls`, `what-calls`, `effects`, `role`).

## Reference files

- `references/cli.md` — every subcommand, flag, and output format, with
  worked examples. Read before using any command not covered above
  (`coverage`, `learn`, `report`) or when a flag is unclear.
- `references/mcp-tools.md` — the MCP tool surface and when to prefer each
  tool over its CLI equivalent.
- `references/workflows.md` — index of the per-script workflow files plus
  the honesty boundaries shared by all of them; the per-script files under
  `references/workflows/` hold the detailed workflow and reporting.

## Deeper context

The methodology documents behind the rationale URIs live in
`code-review-methodology/en/` (Russian mirror in `ru/`): quick reference,
security, performance, code quality, Rust specifics, examples. Read them
directly when `explain` output is not enough for the question asked.
