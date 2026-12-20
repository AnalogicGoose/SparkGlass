# Branching

| Branch | Purpose |
| --- | --- |
| `main` | Holds released, shippable versions and remains the default branch. |
| `develop` | Production integration trunk for verified crate APIs, shaders, GL backend, FFI, and docs. |
| `experimental` | R&D playground for unfinished material/motion work and prototype backends. |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/diagrams/branch-flow-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/diagrams/branch-flow-light.svg" />
    <img src="assets/diagrams/branch-flow-light.svg" alt="Branch flow between feature/fix branches, develop, main, experimental and exp branches" width="100%" />
  </picture>
</p>

<details>
<summary>Text version</summary>

```text
  feature/*, fix/* ──▶ develop ──▶ main (release PR + tag)
                          │             │
                          ▼             ▼
                     experimental ◀─────┘ (hotfix sync)
                          ▲
                          │
                       exp/*
```

</details>

## Day-to-day flow

Start a short-lived `feature/<slug>` or `fix/<slug>` from `develop` and merge it back into
`develop` once verified. Never commit directly to `main`.

Start R&D work — unfinished Phase 9.3 seamless SDF merging, Phase 9.2 shared sampling regions,
Phase 9.4 morphing, uncalibrated shader experiments, or prototype backends like WinUI/ANGLE or
Vulkan — on an `exp/<slug>` branch cut from `experimental`, and merge it back into
`experimental`.

When an experiment matures into production-ready code, promote it via a clean, verified PR
from a branch cut off `develop` rather than wholesale-merging raw `experimental` history into
`develop`.

Merge `develop` down into `experimental` periodically so R&D work stays current with upstream
fixes. Never rebase long-lived branches (`main`, `develop`, `experimental`); they are shared,
and rewriting their history breaks every other clone.

## Deployment & hotfixes

Deploy to `main` through a pull request from `develop` once the verification gates below pass.
[`.github/workflows/release.yml`](../.github/workflows/release.yml) automatically tags the merge
(`v<version>`), verifies the release tree across Linux/macOS/Windows, builds the Linux C ABI
archive and `.crate` package, and opens a draft GitHub Release — see [RELEASING.md](RELEASING.md).

An urgent production fix can use a `hotfix/<slug>` branch cut from `main`. Merge the fix into
`main`, then merge `main` back into `develop` and `experimental` so the fix is not lost.

## CI & automated pruning

- [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs on pull requests and pushes to
  `main`, `develop`, and `experimental` (`rust-matrix` on Linux/macOS/Windows, `linux-c-abi`
  with `c_smoke` + `test-features`, and `package`).
- [`.github/workflows/prune-branches.yml`](../.github/workflows/prune-branches.yml) runs weekly
  to prune merged work branches older than 7 days while protecting `main`, `develop`,
  `experimental`, and open PR branches.

## Verification gates

- **Before merging into `develop`:**
  - Feature-matrix builds and tests pass with zero warnings (`--no-default-features`, default
    `gl`, `--features ffi`, `--all-features`).
  - `bash scripts/verify_backends.sh` passes all checks.
  - `bash scripts/visual_regression.sh` passes (or any intentional visual diff has explicit human
    sign-off before updating goldens with `--update`).
- **Before merging into `main`:**
  - `cargo package -p spark_glass` builds cleanly standalone.
  - Release version and status docs are current.

## Keeping the local clone tidy

```sh
git fetch --prune
git for-each-ref --format='%(refname:short) %(upstream:track)' refs/heads \
  | awk '$2 == "[gone]" { print $1 }' \
  | xargs -r git branch -d
```

Use `-d` (never `-D`) so unmerged local branches are never silently discarded.
