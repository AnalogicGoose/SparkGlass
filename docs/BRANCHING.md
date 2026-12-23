# Branching

| Branch | Purpose |
| --- | --- |
| `main` | Holds released, shippable versions and remains the default branch. |
| `develop` | Production integration trunk for verified crate APIs, shaders, `wgpu`/`d3d11` renderers, and docs. |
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
(`v<version>`), updates the moving `latest` tag for stable releases, verifies the release tree
across Linux/Windows (including `d3d11` on Windows), builds the `.crate` package, and opens a
draft GitHub Release — see [RELEASING.md](RELEASING.md).

Pushes to `experimental` automatically update the moving `latest-experimental` tag via
[`.github/workflows/experimental-tag.yml`](../.github/workflows/experimental-tag.yml).

An urgent production fix can use a `hotfix/<slug>` branch cut from `main`. Merge the fix into
`main`, then merge `main` back into `develop` and `experimental` so the fix is not lost.

## CI, branch protection & automated pruning

- [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs on pull requests and pushes to
  `main`, `develop`, and `experimental`:
  - `lint` (`cargo fmt --all -- --check`, `cargo clippy --lib --no-default-features`,
    `cargo clippy --all-targets`)
  - `rust-matrix` on Linux/Windows (tests across feature tiers, Windows `d3d11` tests +
    clippy, dependency hygiene, and `offscreen` render checks on Linux/Windows)
  - `rust-macos` (`Rust (macos-latest)`) running alongside as a non-blocking check so hosted
    macOS runner queue variability never deadlocks protected PRs
  - `package` (`cargo package` plus verification that `LICENSE` and `LICENSE-COMMERCIAL.md` are
    bundled)
  - `CI Gate` aggregate status check requiring `lint`, `rust-matrix`, and `package` for branch
    protection.
- **Branch protection:**
  - `main`: PR required, required check `CI Gate` (up to date / strict), conversation resolution,
    no force-push, no deletion.
  - `develop`: PR required, required check `CI Gate`, no force-push, no deletion.
  - `experimental`: no force-push, no deletion (direct pushes allowed for R&D).
- [`.github/workflows/prune-branches.yml`](../.github/workflows/prune-branches.yml) runs weekly
  to prune merged work branches older than 7 days while protecting `main`, `develop`,
  `experimental`, and open PR branches.

## Verification gates

- **Before merging into `develop`:**
  - `cargo fmt --all -- --check` passes.
  - `cargo clippy` passes with `-D warnings` (`--no-default-features`, default `--all-targets`,
    and `--features d3d11` on Windows).
  - Unit tests pass across `--no-default-features`, default `--all-targets`, and Windows
    `--features d3d11`.
  - `CI Gate` passes on the pull request.
- **Before merging into `main`:**
  - `cargo package -p spark_glass` builds cleanly standalone and bundles `LICENSE` and
    `LICENSE-COMMERCIAL.md`.
  - Release version, `docs/RELEASE_<version>.md`, and status docs are current.
  - `CI Gate` passes on the pull request.

## Keeping the local clone tidy

```sh
git fetch --prune
git for-each-ref --format='%(refname:short) %(upstream:track)' refs/heads \
  | awk '$2 == "[gone]" { print $1 }' \
  | xargs -r git branch -d
```

Use `-d` (never `-D`) so unmerged local branches are never silently discarded.
