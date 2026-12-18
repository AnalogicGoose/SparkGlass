#!/usr/bin/env bash
# Automates cross-backend verification:
# - checks the feature matrix (`--no-default-features`, default `gl`, `--features ffi`, `--features reference`)
# - verifies dependency hygiene (`--no-default-features` -> glam only; default -> glam + glow only)
# - renders the GoosicShell scene through sandbox, ffi_smoke, and gtk_glarea and confirms byte-identity
# - builds and runs the pure-C ABI smoke test (`c_smoke/main.c`)
# - runs all unit tests across the feature matrix
#
# Usage: scripts/verify_backends.sh

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

target_dir="$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')"
work_dir="$(mktemp -d)"
trap 'rm -rf "$work_dir"' EXIT

pass=0
fail=0

note() { printf '\n== %s ==\n' "$1"; }
ok() { printf '  OK: %s\n' "$1"; pass=$((pass + 1)); }
bad() { printf '  FAIL: %s\n' "$1"; fail=$((fail + 1)); }

note "Building feature matrix"
cargo build -p spark_glass --lib --no-default-features
cargo build -p spark_glass --lib
cargo build -p spark_glass --lib --features ffi
cargo build -p spark_glass --all-targets --features test-features

note "Dependency hygiene"
if cargo tree -p spark_glass --edges normal --no-default-features | grep -qE '^(├──|└──) (glow|macroquad|image|gtk4|winit|glutin) '; then
    bad "--no-default-features pulls unwanted crates"
else
    ok "--no-default-features depends only on glam"
fi

if cargo tree -p spark_glass --edges normal | grep -qE '^(├──|└──) (macroquad|image|gtk4|winit|glutin) '; then
    bad "default spark_glass dependency tree pulls unwanted crates"
else
    ok "default spark_glass depends only on glam + glow"
fi

note "Capturing each backend's output (GoosicShell, frame 5)"
SPARK_GLASS_CAPTURE="$work_dir/reference_macroquad.png" timeout 15 cargo run -p spark_glass --bin spark_glass --features test-features >/dev/null 2>&1 || true
SPARK_GLASS_SANDBOX_CAPTURE="$work_dir/sandbox.png" timeout 15 cargo run -p spark_glass --example sandbox --features test-features >/dev/null 2>&1 || true
SPARK_GLASS_SANDBOX_CAPTURE="$work_dir/ffi_smoke.png" timeout 15 cargo run -p spark_glass --example ffi_smoke --features test-features >/dev/null 2>&1 || true
if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    SPARK_GLASS_SANDBOX_CAPTURE="$work_dir/gtk_glarea.png" timeout 15 "$target_dir/debug/examples/gtk_glarea" >/dev/null 2>&1 || true
fi

note "Comparing captures (must be byte-identical — see docs/SparkGlass_IMPLEMENTATION_STATUS.md)"
baseline="$work_dir/sandbox.png"
if [ ! -f "$baseline" ]; then
    bad "sandbox.rs did not produce a capture — nothing to compare against"
else
    for name in ffi_smoke gtk_glarea; do
        candidate="$work_dir/$name.png"
        if [ ! -f "$candidate" ]; then
            [ "$name" = "gtk_glarea" ] && [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] && continue
            bad "$name: no capture produced"
            continue
        fi
        if cmp -s "$baseline" "$candidate"; then
            ok "$name matches sandbox byte-for-byte"
        else
            bad "$name DIFFERS from sandbox — this is exactly the class of regression this script exists to catch"
        fi
    done
fi

note "Pure-C ABI smoke test (no Rust in this build)"
if command -v gcc >/dev/null && [ -f /usr/include/EGL/egl.h ]; then
    c_bin="$work_dir/spark_glass_c_smoke"
    if gcc c_smoke/main.c -Iinclude -lEGL -lGLESv2 -L"$target_dir/debug" -lspark_glass -Wl,-rpath,"$target_dir/debug" -o "$c_bin" 2>"$work_dir/c_smoke_build.log"; then
        if "$c_bin" >"$work_dir/c_smoke_run.log" 2>&1 && grep -q "All checks passed" "$work_dir/c_smoke_run.log"; then
            ok "c_smoke: all checks passed"
        else
            bad "c_smoke: build succeeded but checks failed — see $work_dir/c_smoke_run.log"
            cat "$work_dir/c_smoke_run.log" >&2
        fi
    else
        bad "c_smoke: build failed — see $work_dir/c_smoke_build.log"
        cat "$work_dir/c_smoke_build.log" >&2
    fi
else
    printf '  SKIP: gcc or EGL headers not available\n'
fi

note "Unit tests"
if cargo test -p spark_glass --lib --no-default-features -q >"$work_dir/unit_tests.log" 2>&1 \
    && cargo test -p spark_glass --lib -q >>"$work_dir/unit_tests.log" 2>&1 \
    && cargo test -p spark_glass --lib --features ffi -q >>"$work_dir/unit_tests.log" 2>&1 \
    && cargo test -p spark_glass --lib --features test-features -q >>"$work_dir/unit_tests.log" 2>&1 \
    && cargo test -p spark_glass --lib --all-features -q >>"$work_dir/unit_tests.log" 2>&1; then
    ok "cargo test --lib (all feature combinations)"
else
    bad "cargo test --lib — see $work_dir/unit_tests.log"
    cat "$work_dir/unit_tests.log" >&2
fi

note "Result: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
