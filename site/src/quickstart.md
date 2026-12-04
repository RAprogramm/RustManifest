# Quickstart

## Install

Not on crates.io yet; install from source:

```console
cargo install --git https://github.com/RAprogramm/RustManifest --bin rustmanifest --bin rustmanifest-mcp
```

## First review

```console
rustmanifest check src/ --format tty
rustmanifest overview src/
rustmanifest explain RM-SEC-001
```

Exit codes: `0` clean, `1` findings present, `2` operational error, `3`
question refused because facts are insufficient. In CI use `--format sarif`
for code scanning or `--format json` for pipelines.

## Ask the engine questions

```console
rustmanifest ask main net          # does main reach the network, and how
rustmanifest facts src/ --filter Server   # behavioral facts per function
rustmanifest graph src/ --kind modules    # module dependency graph
rustmanifest coverage src/         # how much the fact base resolved
```

Full command surface: [CLI reference](reference/cli.md).

## Connect an agent (MCP)

`rustmanifest-mcp` speaks JSON-RPC over stdio and reads paths inside its
workspace root. Add it to any MCP client:

```json
{
  "mcpServers": {
    "rustmanifest": { "command": "rustmanifest-mcp" }
  }
}
```

Tool surface: [MCP tools](reference/mcp-tools.md).

## Install the Claude Code skill

```console
/plugin marketplace add RAprogramm/RustManifest
/plugin install rustmanifest-review@rustmanifest
```

The skill drives the engine for reviews, effect tracing, blast-radius
analysis, boundary gates, intent backlogs, store audits, onboarding tours
and structural fact lookups.
