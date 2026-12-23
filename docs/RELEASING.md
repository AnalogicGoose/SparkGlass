# Releasing

A deployment in SparkGlass promotes `develop` into `main`, as described in
[BRANCHING.md](BRANCHING.md). Everything shipped on `main` is tagged `v<version>` and built by
[`.github/workflows/release.yml`](../.github/workflows/release.yml).

## Preparing a release

1. **Freeze the version on `develop`**: update `version` under `[package]` in `Cargo.toml` and
   ensure `README.md` and `docs/SparkGlass_IMPLEMENTATION_STATUS.md` reflect the release.
2. **Write `docs/RELEASE_<version>.md`**: document what changed, what was verified, and any
   remaining platform or feature limitations plainly.
3. **Verify locally**:
   - `cargo test -p spark_glass --lib --no-default-features`
   - `cargo test -p spark_glass --lib`
   - `cargo run --example offscreen -- frame.ppm`
   - `cargo package -p spark_glass`
4. **Open the deployment pull request**: `develop` → `main`. Wait for
   [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) (`rust-matrix`,
   `package`) to pass on the PR.

## What happens on merge into `main`

When the deployment PR merges into `main`:

1. `release.yml`'s `tag` job reads `version` from `Cargo.toml`. If `v<version>` does not exist
   yet, it tags the merge commit `v<version>` and pushes the tag.
2. `verify` runs the Rust feature matrix across `ubuntu-latest`, `macos-latest`, and
   `windows-latest`.
3. `build-crate` builds `target/package/spark_glass-<version>.crate`.
4. `draft-release` computes `SHA256SUMS.txt` and creates a **draft** GitHub Release using
   `docs/RELEASE_<version>.md`.

## After the draft is created

1. Inspect the draft release assets and `SHA256SUMS.txt`, then click **Publish release** on
   GitHub.
2. If publishing to crates.io, run `cargo publish -p spark_glass` from a clean checkout of the
   tagged commit.
3. Merge `main` back into `develop` and `experimental` so all three trunks share the release
   commit.
