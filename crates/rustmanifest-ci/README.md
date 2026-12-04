<!--
SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
SPDX-License-Identifier: MIT
-->

# rustmanifest-ci

Generates CI configurations for several providers from one job catalog. Every
job lives in its own file; the main workflow contains only triggers and short
job references. Disabling a job means commenting out its reference in the main
file — the job file itself stays untouched.

## Usage

```sh
rustmanifest-ci init --platform github
rustmanifest-ci init --platform gitlab --jobs fmt,clippy,test
rustmanifest-ci disable --job coverage
rustmanifest-ci enable --job coverage
rustmanifest-ci list
```

`init` writes `.github/workflows/ci.yml` plus `.github/workflows/_<job>.yml` for
GitHub, or `.gitlab-ci.yml` plus `.gitlab-ci/jobs/<job>.yml` for GitLab. Existing
files are never overwritten without `--force`.

`enable`, `disable` and `list` detect the provider from the files present in the
repository unless `--platform` is given explicitly.
