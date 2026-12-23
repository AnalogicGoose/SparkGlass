# SparkGlass 0.5.0

Promotes reusable morphing shapes and tone helpers into the pure-CPU core crate,
renames the optional Windows Direct3D 11 feature from `glint` to `d3d11`, adds
Apple-style feature-tier documentation, and introduces moving `latest` /
`latest-experimental` release channel tags.

## Breaking Changes

- Renamed Cargo feature **`glint`** → **`d3d11`** (`spark_glass::glint` →
  `spark_glass::d3d11`, `examples/glint_glass.rs` → `examples/d3d11_glass.rs`).
- Renamed public types:
  - `GlintGlass` → **`D3d11Glass`**
  - `GlintShape` → **`MorphShape`** (moved to core `spark_glass::morph`)
  - `GlintTone` → **`GlassTone`** (moved to core `spark_glass::morph`)
  - `DROPS` → **`MORPH_DROPS`** (moved to core `spark_glass::morph`)
  - `glint::border` → **`shadow_border`** (moved to core `spark_glass::morph`,
    paired with `SHADOW_BORDER`)

## New

- **Core `spark_glass::morph` module** (pure CPU, `glam` only, available with
  `--no-default-features`): `MorphShape`, `MORPH_DROPS`, `GlassTone`,
  `SHADOW_BORDER`, and `shadow_border`, plus unit tests running on every OS.
- **Moving release channel tags:**
  - `latest` — automatically updated by `.github/workflows/release.yml` on every
    stable `v*` release on `main`.
  - `latest-experimental` — automatically updated by
    `.github/workflows/experimental-tag.yml` on every push to `experimental`.
- **README & SVGs:** Added `docs/assets/features-{light,dark}.svg`, install
  channel snippets, feature tier table, and `MorphShape` CPU example.

## C ABI Note

The legacy C ABI (`src/ffi/`, `include/spark_glass.h`) was retired with the
OpenGL renderer in `v0.4.0` and remains archived at tags `v0.2.0` and `v0.3.0`.

## Verified

- `cargo fmt --all -- --check`, `cargo clippy` (`--no-default-features`,
  `--all-targets`, and Windows `--features d3d11`), unit tests across all tiers
  including `morph::tests::*`, and `cargo package`.
- Cross-platform CI (`CI Gate` green on Linux/Windows + `d3d11`).
