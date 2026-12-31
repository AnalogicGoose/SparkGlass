# SparkGlass — Handoff Notes

## Current wgpu port

The standalone renderer follows GoosicReborn 41425ee. See the [integration guide](../README.md).
The former renderer, C interface and platform samples have been removed. The CPU API remains.
Shader validation and offscreen readback passed locally on Metal. Windows and Linux runtime
checks are configured in CI and still need native results and visual review.

## iOS 26 glass — checkpoint (branch `feature/ios-26-glass`)

`Generation` in `src/tone.rs` adds iOS 26's Clear and Tinted; the status doc says what backs each
number. Before touching it:

- In the Figma frame "LiquidGlass 26vs27" the layers named "Regular - Small/Medium/Large" and "Clear"
  are iOS **27**; "Small/Medium/Large" and "Clear/Light" are iOS **26**. The angle of the light tells
  them apart. The dark sheets on the page "GLASSS" are 27 too.
- Browser screenshots of Figma are tagged Display P3, so their raw values compare directly with the
  tone curves. Pixels read through a canvas are sRGB and must be converted first.
- `u_classic` has to stay 0 for iOS 27. A host that sets the uniforms itself and does not know it gets
  the 27 look with the 26 tones, so it must pass `GlassParams::classic` on.
- `Glass::Sidebar` and its kin have two paths. `GlassParams::sidebar_page` is set for iOS 27 only; in
  26 it is `None` and they go through `Glass::params`. A docked one is drawn smaller than its bounds,
  so a host reads `PaintGlass::shape` for where it is, or asks `Glass::placed` when it paints from
  `params`. `Glass::solid_radius` does not know the
  generation, so the solid stand-in for reduced transparency is still the flush one.
- In Figma the sidebar over the photo is the layer "Example" and the window is "Window", both 26.
  "Left Pane" and "Windows - Composed" are 27.
- A sheet and a control of 26 have the same frost and softness, so `groups` puts them together though
  only the control shows detail. `prepare` made the soft copy for the first of a group alone, which
  left the control over black. `soft_regions` asks every glass of the group.
- Goosic draws it on its branch `feature/ios-26-glass`, which needs this one released first.
- `lens.hlsl` sets `u_classic` to 0. The HLSL was not compiled here; CI's Windows job does that.

## Glint Glass (Direct3D 11) — checkpoint

`src/glint/` draws the same material with Direct3D 11 (feature `glint`, Windows only). What to
know before touching it, or `src/glass.frag`:

- `build.rs` translates `glass.frag` and `blur.frag` to HLSL by plain text replacement. New GLSL that
  HLSL spells differently (another `mat`, `mod`, `fract`, a matrix product...) needs a line there. The
  build fails loudly, but only on Windows with the feature on; CI's Windows job covers that.
- It also expects the `Params` block first, and every texture read spelled
  `textureLod(sampler2D(name, goosic_sampler), ...)`. A new parameter compiles to 0 until `ps_glass` in
  `lens.hlsl` sets it.
- After changing a shader, run `cargo test --lib --features glint` on Windows: it compares the two
  renderers pixel by pixel.
- A drop wholly inside the bar must have a melt of 0, or it swells the bar's edges.

## Historical notes through v0.3.0

> Written mid-session as a safety checkpoint (the operator has no way to
> detect their own usage-limit percentage, so this is kept current rather
> than written only at the very end). If you're reading this, either the
> prior session ended and you're continuing cold, or it's still running and
> this is just the latest checkpoint — check git log to see which.

## macOS 27.3 native parity — checkpoint (branch `feature/macos-liquid-glass-parity`, uncommitted)

Goal: match native SwiftUI `.glassEffect(.regular / .clear)` on macOS 27.3
pixel for pixel, for a 380×88 control pill and a 640×498 panel, in Regular
Light, Regular Dark and Clear. The work is in `src/glass.frag`; the
presets in `src/glass.rs` (and the demo profiles in `src/main.rs`) now use
the frosts the fits assume: Regular 28 px, Clear 4.5 px
(`CLEAR_FROST_FACTOR` = 4.5 / 28). Prominent (40) is not measured; it keeps
its earlier ratio to Regular. Library tests pass (18 / 22 / 22 for
no-default / default / `ffi`).

What is now modelled, each one measured against native captures before
being kept:

> Since 2026-12-28 the lens, the frost bend and the adaptive term below are replaced by one lens and
> a lopsided share of detail; see "Every setting of the Mac's glass" in
> [`SparkGlass_IMPLEMENTATION_STATUS.md`](SparkGlass_IMPLEMENTATION_STATUS.md).

- **Tint in Display P3.** Native tints in P3-encoded space; the old sRGB
  tint mis-coloured saturated backdrops. `layer_tint_p3()` holds fitted
  per-surface curves (pill/panel, Light/Dark, Clear). The Regular curves
  were refitted together with the adaptive term below, against an
  untinted render, so flat greys now match within ~0.4 levels.
- **Adaptive tint (Regular).** Native Regular glass shifts its tint where
  the frost hides detail: lighter in Light, darker in Dark (a bright patch
  in a dark scene comes out up to ~14 levels darker in Regular Dark than a
  flat field of the same brightness). `busy = |luma(soft − blurred)|` at
  the pixel; the tinted colour moves by `busy·(x + y·tinted)`
  (`CONTROL_ADAPT_*`, `PANEL_ADAPT_*`). This is always on for Regular and
  is separate from the host's `adaptive_response` knob. It also restored
  most of the missing fine detail on photos (flower RegDark high-pass
  3.25 → 3.41, native 3.59).
- **Soft detail share.** A lightly softened copy of the backdrop is
  blended under the frost (`sample_soft`, `*_SOFT_*`).
- **Rim light** is additive in P3. Regular Light tints it by
  `1 + 1.8·chroma` of the glass colour. Regular Dark takes its colour from
  the frosted backdrop `RIM_REFLECT_REACH` (32 px) beyond the edge along
  the normal, `1 + 1.95·chroma` (a reflection; no sideways offset fits
  better). Clear uses `clear_rim_gain()`. The angular shape has a
  broad share that follows the turn of the edge and a narrow share
  (`facing^133`) that only lights straight runs (`RIM_*_BROAD`,
  `RIM_NARROW_FALLOFF`), fitted on the caps. Panel corners are still lit
  differently from native (native keeps some light on the panel's
  vertical sides; ours has none) — not fixed yet.
- **Frost bend (Regular controls).** Native displaces the fine detail and
  the frosted layer differently. Measured separately (high-passed vs
  low-passed lines), the detail matches our lens to ~1 px, but the frost
  bends far less: ~40% of the detail's displacement inside, folding
  outward at the very edge. `FROST_LENS_SCALE` 0.4, `FROST_LENS_EDGE`
  4 px, `FROST_LENS_FOLD` 0.5 scale the offset used for the blurred
  sample only. This explained a rim brightness that tracked the luma
  difference between the backdrop just outside and 32 px inside the edge
  (Regular Dark edge-row luma rms 10.2 → 5.9). Panels are not changed yet
  (not measured).
- **Capsule silhouette.** Native draws the capsule from a flattened path:
  over the 24 px before each cap the edge is a straight chord, up to
  0.67 px inside the eased curve. Separating coverage from light on five
  greys showed the fill follows half that chord (`JOIN_CHORD_DEPTH` 0.5)
  while the rim light and the outline ring fade with the whole chord
  (`g_light_scale` carries the ratio into `layer_glass`).
- **Clipping order.** Native composites the glass over the backdrop
  before clipping, so a rim light brighter than white still brightens a
  partly covered edge pixel (fits 5 greys × 3 modes to ~0.5 levels; the
  clip-first model leaves 4–5). `p3_to_srgb_ext()` converts inside the P3
  gamut, as native clips there, and carries each channel's overshoot past
  white; `main()` clamps last.
- **Continuous corners.** For smoothing 0.6 (the iOS squircle) native's
  panel corner is Apple's continuous-corner Bézier path, which runs up to
  0.43 px (0.013 r) outside our superellipse in two humps either side of
  the diagonal. `corner_fix()` normalises the superellipse distance (its
  gradient is 13% short on the diagonal, which widened the anti-aliased
  edge) and adds that gap as a 4-term cosine series; coverage and the
  ring use it, the light and refraction do not.
- **Outline ring** (`layer_ring`): a one-pixel stroke just outside the
  edge with a tent profile, fitted separately for controls and panels
  against a ring-free render (`RING_*_CONTROL`, `RING_*_PANEL`, light
  hairline on top/bottom edges in Regular Light).
- **Clear panel refraction.** Native Clear panels sample up to ~100 px
  inward at the edge, easing to nothing at the bezel depth with no
  outward fold; `clear_panel_lens` is fitted to that profile (0.75 px
  RMS). Regular panels keep the old lens.
- **Body shading** (Regular controls only, multiplicative): top band,
  end vignette and a lower-half lift (`BODY_*`).
- **Drop shadow**: shape offset 16 px down, blurred by σ 33.5 (panel) /
  5.3 (control); opacity 12.1% / 18.1% (panel Light / Dark), 1.26%
  (control); none for Clear.

Mean pill error vs native, per zone (levels, 8 backdrops × 3 modes), from
the start of the first parity session to now: shadow 2.60 → 0.52,
outline 5.60 → 1.15, rim 6.44 → 2.31, inner 3.29 → 1.54, lens 1.97 →
1.00, core 1.71 → 0.86, ends 2.96 → 1.31. On the three photos alone the
pill rim is 3.93 (it was 5.21 before the shoulder, frost-bend and
clipping-order work). Panel: shadow 2.15 → 0.49, outline 5.77 → 2.21,
rim 10.55 → 5.57, inner 7.21 → 3.53, lens 3.11 → 2.04, core 1.63 → 1.19.

Known limits:

- **Wide gamut.** On saturated photos native glass produces Display P3
  colours outside sRGB (25–30% of pill pixels on the flower capture in
  Light and Clear), from a backdrop that is itself inside sRGB. An 8-bit
  sRGB output cannot reach them; that alone costs ~3.8 levels there. A P3
  output path would be a product decision.
- The rim zone (0–2 px inside) on photos is still the largest pill error
  (flower RegDark ~7.5 levels, mostly chroma in the first pixel row).
- Regular Light on the saturated flower capture runs ~5 P3 levels short
  in red across the pill, even where native's colour is inside sRGB (so
  not the gamut limit). Other photos and modes are within ~1–2. No single
  chroma or busy term fixed it without hurting the others.
- Tried and rejected this round: a contrast-scaled rim gain (superseded by
  the frost bend), refitted rim angular falloffs for the caps (helped the
  cap model, worse on the full metric), lighting the edge from the smooth
  shape instead of the fill.

The calibration tooling (native captures, C bridge, numpy fit scripts) is
in session scratch space under `/private/tmp/`, which does not survive a
reboot. `scripts/visual_regression.sh` and `verify_backends.sh` cannot run
on this Mac (no EGL / GTK4). Goldens are untouched; visual approval of the
new look is still pending.

## Work in Progress — read this before claiming anything below is "done"

`docs/SparkGlass_IMPLEMENTATION_STATUS.md` has a "Work in Progress"
section right after its summary table — check it first. Short version as
of this writing: **Phase 9.3 (Shared/Merged SDF) is real and working, but
the team's own explicit read is that it's not 100% finished** — the merge
seam isn't perfectly invisible (only the topmost surface of a pair
actually merges; the bottom one's own edge highlights can still faintly
show through near the boundary). Phase 6 (Windows) is paused, not done.
Phase 8.5/8.8's knobs work but ship at `0` on every preset. Phase 9.2/9.4
haven't been started at all; Phase 7 (GoosicReborn Linux integration) is active in production.

**Latest sync (GoosicReborn `platform/linux` -> SparkGlass crate):** The
production fixes from GoosicReborn (`layer_outline` non-stacking ring burn,
GLSL 1.50 desktop GL core translation, `GlGlassRenderer::destroy` + `sg_destroy`,
and `GlGlassRenderer::try_new` / `GlTarget::try_new`) and Goosic's 12
`GlassPreset`s are now upstreamed. `spark_glass` uses `default = ["gl"]`
(`glam` + `glow` only), with `ffi`, `reference`, and `test-features` opt-in
(all test windows/examples require `--features test-features`) and
`--no-default-features` pulling only `glam`. All test windows (`sandbox`,
`ffi_smoke`, `gtk_glarea`, `gtk_glarea_overlay`, `src/main.rs`) now showcase
Goosic presets (`ShowcaseScene::GoosicShell`) and Goosic's monochrome glass UI
(`examples/common/goosic_gtk.css`), `scripts/verify_backends.sh` passes 6/6,
`cargo package --allow-dirty` passes, and `scripts/visual_regression.sh` reports 8 golden diffs (`0.1017%`–`0.3281%`
RMSE) from the `layer_outline` change — run `scripts/visual_regression.sh --update`
once a human confirms the new outline look in `tests/visual_regression/diffs/`.
Branching follows `docs/BRANCHING.md` (`main`, `develop`, `experimental`).

## Where things actually stand

Read `docs/SparkGlass_IMPLEMENTATION_STATUS.md` first — it's the living
status doc and has the real detail. This file is only the context that
doesn't fit there: what happened, what surprised us, what to watch out for.

Short version, as of `221272e`: Phases 0–5 from
`docs/SparkGlass_MASTER_ARCHITECTURE.md` §54 are implemented and
independently verified (not just "compiles"). Four separate host
integrations — a `winit`+`glutin` sandbox, the `extern "C"` ABI called
from Rust, a real GTK4 `GtkGLArea` widget, and a plain C program linked
against the compiled `.so` — render byte-identical output. Phase 8 (Apple
Material Fidelity) is fully addressed — see
`SparkGlass_IMPLEMENTATION_STATUS.md`'s Phase 8.1–8.9 sections. Phase 9 is
**started**: 9.1 (containers, `GlassGroup` is no longer dead data) and 9.5
(interaction glow) are done; 9.3 (Shared/Merged SDF) is real and working
but explicitly **WIP, not finished** (see the section right above this
one); 9.2/9.4 haven't been started at all. Phase 6 (Windows) is
**paused, by explicit team decision** — Linux-only focus for now. The
GitHub Actions Windows CI that used to verify it has been removed; while
it existed it proved the C ABI and Rust build sound on real Windows but
never got the ANGLE-linked smoke test past a `STATUS_DLL_NOT_FOUND`
crash, and the WinUI 3 + `SwapChainPanel` product integration remains an
unverified scaffold in `platform/windows/` — see that directory's own
README for exactly what's uncertain. Phase 7 (GoosicReborn Linux integration) is
active in production — GoosicReborn's Linux GL fixes and 12 `GlassPreset`s
are upstreamed into `v0.1.0`.

`src/main.rs` (`cargo run`) also went through a full UI rework this
session, prompted directly by the team actually using it: unified demo
navigation (`DemoScene`, `[`/`]` to cycle, including an `AppleReference`
scene that renders our own glass on top of real macOS/Apple Music
screenshots from `docs/references/apple-liquid-glass/` for direct
comparison), a config panel that's real SparkGlass instead of a plain UI
box (`config_panel_glass()` + `build_glass_skin()`), and all 12 tunable
parameters exposed as sliders (not just the original 9 — Phase 8.5/8.8's
`clear_dimming`/`adaptive_response`/`ambient_reflection` are now
live-tunable). One real bug surfaced and got fixed along the way:
`ambient_reflection`'s first implementation only ever reached the
top/bottom edges and was too subtle to see — see
`SparkGlass_IMPLEMENTATION_STATUS.md`'s "Extension: ambient reflection"
section for the fix and how it was actually verified (cropped edge
comparisons, not just an overall diff number).

## Things that will trip you up if you don't know them

### 1. This directory is nested in an outer Cargo workspace

This crate directory sits inside `~/Dev/PersonalProyects/RustProjects/Learning/`,
which has its own workspace `Cargo.toml` (`members = [...]` including several
unrelated learning-exercise crates). That means:

- `cargo build`/`check` run from inside this crate directory still resolve
  against the **workspace root's** `Cargo.lock` and build into the
  **workspace root's** `target/`, not a local one. The local `Cargo.lock`
  in git is essentially inert — it never actually changes when you add
  dependencies, because cargo isn't using it.
- Don't run `cargo build --workspace` unless you actually want to compile
  the unrelated sibling crates too (`hello_world`, `data_types`, etc.) — use
  `-p spark_glass` or just build from inside the crate directory without
  `--workspace`.
- Binaries end up at
  `~/Dev/PersonalProyects/RustProjects/Learning/target/debug/...`, not
  inside a local `target/debug/...`.

### 2. The GitHub repo was renamed mid-session

`origin` still points at `git@github-personal:AnalogicGoose/LiquidGlass.git`
(the repo's old name). GitHub redirects pushes/fetches to the real location,
`git@github-personal:AnalogicGoose/SparkGlass.git`, and prints a warning each
time — that warning is expected, not an error. Repointing the remote was
attempted once and denied by the auto-mode permission classifier (repo
repoint is treated as a risky action); it was left as-is since the redirect
works fine. If it becomes annoying, ask the user before changing it.

### 3. The `epoxy` crate is currently unusable

Needed for GL proc-address loading inside a `GtkGLArea` (the usual gtk-rs
pattern). Its `gl_generator` dependency requires `xml-rs ^0.7.0`, and both
0.7.0 and 0.7.1 are yanked with no replacement 0.7.x published — a fresh
`cargo` resolve simply cannot satisfy it. Worked around by dlopening
`libEGL.so.1` directly and calling `eglGetProcAddress` ourselves (see
`GlLoader` in `examples/gtk_glarea.rs`). If this surfaces again elsewhere,
don't re-attempt the `epoxy` crate — check crates.io first in case it's been
fixed, otherwise reuse the direct-dlopen pattern.

### 4. A same-process pixel readback does not prove a frame reached the screen

This is the single most important lesson from this session, and it cost a
lot of back-and-forth to find. `glReadPixels` reads whatever framebuffer is
*currently bound* — if your own code left the wrong framebuffer bound after
"finishing" a frame, the readback will still look perfect because it's
reading your own leftover target, not the host's real one. This exact bug
shipped and passed verification for a while (see
`SparkGlass_IMPLEMENTATION_STATUS.md` → "The render-target bug") before an
actual screenshot of a running window exposed it. If you add or change
anything in the render/present path, verify with a real external screenshot
of the actual window, not just an internal capture — see item 5.

### 5. Live-screenshot verification: what worked, and a caution about it

`spectacle -b -n -a -o <path>` (KDE, on this machine) takes a real
screenshot of the active window and was essential for finding the bug in
item 4. Substitute whatever's available on a different compositor (`grim`
on wlroots, `gnome-screenshot`, etc.).

**Caution, not a blocker:** partway through this session, a full-desktop
screenshot (`spectacle -f`, used once to sanity-check the tool itself)
revealed this machine's real, live desktop — the user was in an active
screen-shared voice call at the time. The user was asked and explicitly said
not to worry about it and to keep opening windows/taking screenshots freely
("no need to be careful whit the windows, do what you need to do"). That
permission stands for continuing this same kind of work, but a future
session picking this up cold should still default to a quick check-in before
resuming heavy GUI-window/screenshot activity, since a new session has no
way to know if that context still applies (a fresh session has no memory of
this exchange) or whether the user's situation has changed since.

**Second caution, discovered later the same session:** after many rounds of
opening a test window and killing it with `pkill -9` (dozens, across
`sandbox`/`gtk_glarea`/`gtk_glarea_overlay`), *every* windowed example
started hanging indefinitely on startup — both `winit`+`glutin` and GTK4,
two completely unrelated windowing stacks, failing identically. Headless
tools (`examples/visual_regression.rs`, `c_smoke`, both using an EGL
pbuffer with no on-screen surface at all) kept working perfectly throughout
— proving this isn't a code regression, and confirming the render logic
itself was never in question. KWin was still alive with no errors in
`journalctl`. The strong suspicion: `SIGKILL` never gives the client a
chance to cleanly release its Wayland `xdg_toplevel`/surface, and enough
abrupt kills in a row left the compositor's Wayland state degraded for
*new* toplevel surfaces specifically, from this client. Never got to root
cause it further or confirm a fix (a session logout/re-login would very
likely clear it, but that's the user's call, not something to do
unilaterally). **Update: it cleared on its own** — after switching to only
using the auto-exiting capture path (`SPARK_GLASS_SANDBOX_CAPTURE=<path>`,
which calls `event_loop.exit()`/`std::process::exit(0)` itself once it's
captured a frame, needing no `pkill` at all) and just waiting, a retest of
`sandbox` worked normally again, byte-identical to golden, and the full
`scripts/verify_backends.sh` (all three windowed backends plus `c_smoke`)
passed clean afterward. So it was transient, not a lasting compositor
problem — but the lesson stands regardless: **prefer closing test windows
normally over `pkill -9`, and if `-9` is truly needed, don't lean on it
dozens of times in one session.** If a windowed example starts hanging for
no code-side reason, this is the first thing to suspect — try the headless
tools first to confirm the code itself is fine, then just wait a bit and
retry the windowed one before assuming something is actually broken.

## Who owns what, architecturally

**GPT is the project's architect/orchestrator** — it wrote
`SparkGlass_MASTER_ARCHITECTURE.md` originally, and it wrote
`SparkGlass_ROADMAP.md` (in a separate ChatGPT conversation the user ran
alongside this session, seeded with this session's Figma findings and a
question list — see git history around the `SparkGlass_ROADMAP.md` commit).
Claude's role here has been implementation/verification: building what the
architecture calls for, and pressure-testing it (the render-target bug, the
GL-state experiment, the Figma calibration pull) rather than designing it.
If a roadmap/architecture question comes up that's really a product/design
decision rather than an implementation one, the right move is routing it
back through the user to GPT, the same way this session did for Phase 8 —
not improvising an answer solo.

## Suggested next steps, roughly in priority order

1. **Nothing is currently broken** — the last commit (`539f4ee` as of this
   writing) left everything building clean and passing every regression
   check described in `SparkGlass_IMPLEMENTATION_STATUS.md`, including all
   three windowed backends. Safe to pick up from any angle below.
   `scripts/visual_regression.sh` and `scripts/verify_backends.sh` both
   pass; run them after any shader or renderer change before trusting it.
   Read the "Work in Progress" section at the top of both this file and
   `SparkGlass_IMPLEMENTATION_STATUS.md` before assuming anything below is
   fully finished — Phase 9.3 in particular renders correctly but is
   explicitly not done. Windows CI no longer exists (scrapped, see item 7)
   — if Phase 6 picks back up, the unresolved `c_smoke.exe`
   `STATUS_DLL_NOT_FOUND` crash and its next diagnostic step
   (`dumpbin /dependents` on `libEGL.dll`/`libGLESv2.dll` themselves,
   never done) are recorded in that item.
2. **`docs/SparkGlass_ROADMAP.md`'s Phase 8 (Apple Material Fidelity) is
   now fully addressed** — see `SparkGlass_IMPLEMENTATION_STATUS.md`'s
   Phase 8.1–8.9 sections for the detail per sub-phase. Short version: 8.1
   (per-style material bucketing) and 8.2 (optical calibration) were done
   earlier and confirmed correct by the team directly, via `cargo run`'s
   interactive config mode rather than only the static sweep tool.
   8.3/8.4/8.6/8.7/8.9 turned out to already be satisfied by the existing
   shader architecture (documented, no code change). 8.5 (Adaptive
   Material Response) and 8.8 (Clear Material Dimming) are new:
   `GlassMaterial.adaptive_response`/`.clear_dimming`/`.ambient_reflection`,
   all `0.0` (a proven no-op — see the goldens) in every shipped preset,
   with real effects once turned on. **`ambient_reflection`'s first cut
   was actually broken** — reused Figma's top/bottom-only inner-shadow
   geometry, so a panel with colorful backdrop content to its *sides*
   showed nothing no matter the slider value, and the team caught it
   directly ("compare this with the reference... in our case it's not
   [happening]"). Fixed into a real omnidirectional rim band — see that
   section in the status doc for how it was actually re-verified (cropped
   left/right edges separately, not just one diff number). **Picking a
   non-zero shipped default for any of the three is still an open human
   decision** — don't guess at one; ask. `src/main.rs`'s config panel now
   exposes all three as live sliders, including over real Apple reference
   photos (`DemoScene::AppleReference`), specifically so that decision can
   be made by looking, not by reading sweep PNGs.
3. **Figma reference material exists** at `docs/references/`: the actual
   file the shader constants were almost certainly calibrated against
   (same source photo as `assets/image1.jpg`, components named/sized to
   match our demo scenes exactly), including one real *composited* render
   (`goosic_mockup_composited_dark_bar.jpg` — glass over real album art, not
   an isolated component preview) that's more informative than the isolated
   ones. Read `docs/references/figma-liquid-glass/README.md` before
   touching any shader constant. The Figma MCP server needs authentication
   each new session (`mcp__plugin_figma_figma__authenticate`) and
   `get_design_context` doesn't work here (needs Figma desktop, unavailable
   on this Linux/browser-only setup) — `get_metadata`/`get_screenshot`/
   `get_variable_defs` all work fine without it. Two lessons learned pulling
   it, documented in that README: composited (not isolated) screenshots need
   a shared parent frame in the Figma file, and `get_variable_defs` only
   returns locally-overridden values, never the full inherited set.
4. **Phase 1 (freeze semantics) audit — 2 rounds done, not finished.**
   Round 1: `GlassScene::new` was fabricating a hardcoded demo `GlassGroup`
   nothing ever read — fixed. Round 2 found `GlassMaterial::saturation`/
   `brightness`/`contrast`, `GlassOptics::surface_curvature`, and
   `GlassSurface::interaction` with zero corresponding shader uniform;
   `saturation`/`brightness`/`contrast` got wired for real during Phase 8
   (a neutral-by-default color-grade stage in `glass.frag`) — the other two
   are still genuinely dead and documented as such. `reduced_transparency`
   confirmed genuinely wired;
   `reduced_motion` confirmed not (no motion system exists yet for it to
   affect). Backdrop/TextureHandle-beyond-FFI/RenderTarget haven't had this
   treatment yet — same method: grep every field's write-sites against its
   read-sites before trusting what a doc comment claims.
5. ~~Automate the regression checks~~ — done, see `scripts/verify_backends.sh`
   and `scripts/visual_regression.sh` (the latter is a *different* check —
   catches unintended changes to the renderer's own output over time, not
   cross-backend divergence; see `SparkGlass_IMPLEMENTATION_STATUS.md`'s
   Phase 4 section for the distinction and why `-metric RMSE` is used
   instead of `-metric AE`, which is unreliable on this environment's
   ImageMagick build).
6. **§37 GL state contract / roadmap §13** — the overlay experiment
   (`examples/gtk_glarea_overlay.rs`) is one data point on GTK4/Mesa/Wayland.
   Worth checking whether a heavier native-widget scene (more widgets,
   popups, scrolling) still composites cleanly, and eventually whether
   anything on the WinUI side has a similar concern once that platform is
   reachable. The roadmap is explicit: don't freeze this from one GTK test.
7. **Phase 6 (Windows) — paused, what's left if it picks back up.** The
   now-removed CI covered: native MSVC build + unit tests + C-ABI export
   check (`native-build-and-test` — this one was green), and
   building/linking/running `c_smoke.exe` against the cdylib through real
   ANGLE (`c-abi-smoke` — never got past `c_smoke.exe` crashing with
   `STATUS_DLL_NOT_FOUND`; copying `d3dcompiler_47.dll` didn't fully fix
   it, and `dumpbin /dependents` on `libEGL.dll`/`libGLESv2.dll`
   themselves — the likely place ANGLE's real missing transitive
   dependency would show up — was never actually done before the workflow
   was scrapped). Separately, and regardless of that CI question:
   everything in `platform/windows/` (the WinUI 3 `SwapChainPanel` + ANGLE
   host scaffold) has never been compiled, only reviewed. That directory's
   own README lists exactly what's uncertain (mainly the EGL
   `SwapChainPanel` native-window property-set keys, an ANGLE-internal,
   version-sensitive contract). Don't mark Phase 6 "done" until that
   scaffold actually builds and produces a real screenshot on an actual
   Windows machine.
8. **Phase 9 — what's left specifically.** 9.1 (Explicit Glass Containers:
   `GlassScene::add_group`/`group_surfaces`/`bring_group_to_front`/
   `apply_group_style`) and 9.5 (Interaction Illumination: `u_interaction`
   in `glass.frag`, driven by `interaction_energy()`) are done and tested.
   9.3 (Shared/Merged SDF: `merge_partner()` + `glass.frag`'s
   `merged_sd_shape()` — two close `GlassGroup` members smooth-blend into
   one shape, live-previewable by dragging the panels in `main.rs`'s
   `OverlappingPanels` demo) is **working but explicitly WIP, not
   done** — see the "Work in Progress" section above. Known limitation:
   only the topmost surface of a merging pair actually merges
   (both merging symmetrically was tried first and looked wrong — see
   `SparkGlass_IMPLEMENTATION_STATUS.md`'s Phase 9.3 section), so the seam
   isn't perfectly invisible — the bottom surface's own edge highlights can
   still faintly show through near the boundary. 9.2 (Shared Sampling
   Regions) and 9.4 (Morphing) are real, substantial architecture work,
   not started at all.
9. **Phase 7 — GoosicReborn integration.** Active in production on Linux:
   GoosicReborn's GTK 4 shell consumes SparkGlass, and its GL fixes and 12
   `GlassPreset`s are upstreamed into `v0.1.0`.
10. **Phase 10 (performance)** — not started. The roadmap says wait until
    material behavior is settled enough to measure meaningfully, which,
    with Phase 8 done, is arguably now.

## How to verify a change is real, not just "it compiled"

The pattern used throughout this session, worth repeating for any future
change to the renderer or its host integrations:

1. `cargo build -p spark_glass --bins --examples --lib` (no
   `--workspace`) — clean, no warnings.
2. `cargo test -p spark_glass --lib` — passes.
3. Run the affected example(s) with `SPARK_GLASS_SANDBOX_CAPTURE=<path>` set,
   `cmp` the PNG against a known-good prior capture (or against another
   backend's capture, since they're all supposed to match byte-for-byte).
4. If the change touches `render()`/`present()`/framebuffer binding
   specifically: also take a **real external screenshot** of the actual
   running window (see item 4/5 above) — the internal capture alone is not
   sufficient proof, as this session found out the hard way.
5. For ABI (`src/ffi/`) changes: rebuild `c_smoke/` against the new header
   and rerun it — a Rust-side caller isn't sufficient proof the layout is
   really C-compatible.
