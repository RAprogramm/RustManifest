#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
# SPDX-License-Identifier: MIT

# Assemble the documentation site sources from the canonical documents kept
# elsewhere in the repository, so the site never drifts from them.
#
#   bash site/assemble.sh && mdbook build site

set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
src="$root/site/src"

rm -rf "$src/methodology" "$src/reference"
mkdir -p "$src/methodology" "$src/reference"

cp "$root/code-review-methodology/en/"*.md "$src/methodology/"
cp "$root/docs/ROADMAP.md" "$src/roadmap.md"

skill="$root/.claude/skills/rustmanifest-review/references"
cp "$skill/cli.md" "$src/reference/cli.md"
cp "$skill/mcp-tools.md" "$src/reference/mcp-tools.md"
cp "$skill/reporting.md" "$src/reference/reporting.md"

echo "assembled $(find "$src" -name '*.md' | wc -l) pages"
