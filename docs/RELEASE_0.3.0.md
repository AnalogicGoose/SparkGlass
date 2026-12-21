# SparkGlass 0.3.0

Glass menu release. The glass menu style that GoosicReborn's Linux shell drew in its own code
(GoosicReborn PR 370) now lives in SparkGlass, so any host can draw the same menus.

## New

- **`GlassPreset::Menu`** (`src/glass.rs`): a 12 px continuous corner with no SparkGlass shadow,
  for pop-up menus and their submenus. SparkGlass now ships 13 presets.
- **`spark_glass::menu`** (`src/menu.rs`): toolkit-agnostic tokens for a glass menu: row metrics,
  title, glyph and separator colours, the macOS blue selection highlight, the pop-up shadows and
  a flat fallback fill for reduced transparency, plus `css_rgba` for CSS hosts such as GTK.

Both are pure CPU and depend only on `glam`, so they are available with
`--no-default-features`.

## Unchanged

- No shader, renderer or C ABI change. The `v0.2.0` macOS calibration is carried over as is.
- Existing presets render exactly as in `v0.2.0`.

## Verified

- `cargo test --lib --no-default-features`, `cargo test --lib` and
  `cargo clippy --all-targets -- -D warnings` on Linux.
- CI's Rust matrix on Linux, macOS and Windows, the Linux C ABI build and `cargo package`.

## Known limitations

- The menu tokens describe the look. Each host still builds its own menu widgets and input
  handling.
