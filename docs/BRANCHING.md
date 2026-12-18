# Branching

| Branch | Purpose |
| --- | --- |
| `main` | Holds released, shippable versions and remains the default branch. |
| `develop` | Production integration trunk for verified crate APIs, shaders, GL backend, FFI, and docs. |
| `experimental` | R&D playground for unfinished material/motion work and prototype backends. |

```text
  feature/*, fix/* ──▶ develop ──▶ main (release PR + tag)
                          │             │
                          ▼             ▼
                     experimental ◀─────┘ (hotfix sync)
                          ▲
                          │
                       exp/*
```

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

Deploy to `main` through a release PR from `develop` once the verification gates below pass,
and tag the release (`vX.Y.Z`).

An urgent production fix can use a `hotfix/<slug>` branch cut from `main`. Merge the fix into
`main`, then merge `main` back into `develop` and `experimental` so the fix is not lost.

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
