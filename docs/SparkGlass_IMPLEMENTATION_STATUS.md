# SparkGlass — Implementation Status

## Current wgpu port

The standalone renderer follows GoosicReborn 41425ee. See the [integration guide](../README.md).
The former renderer, C interface and platform samples have been removed. The CPU API remains.
Shader validation and offscreen readback passed locally on Metal. Windows and Linux runtime
checks are configured in CI and still need native results and visual review.

## The glass of iOS 26 (2026-12-30)

`Look::generation` chooses between `Os27` (the default, unchanged on every pixel of the offscreen
example), `Os26Clear` and `Os26Tinted`. The owner asked for it as another option, after a comparison
of the two systems in Figma. **The owner has yet to judge the look.**

- **Reference:** pictures, not a device. Light comes from Apple's iOS 26 design kit in the owner's
  Figma file (page "Exports", frame "LiquidGlass 26vs27"), whose pieces lie over `assets/image1.jpg`.
  Tinted and dark come from two screenshots of iOS 26.1 published by Six Colors, for controls, and
  from four the owner found: System Settings of macOS 26 in dark Tinted, dark Clear and light Clear,
  and a dark tab bar over black.
  macOS 27.3 draws its new glass even for a program built against the SDK of 26, so it cannot stand
  in. The iOS 26.5 simulator (8.5 GB) would settle what is left open; it was not downloaded.
- **The light** is at -45 degrees: one crisp line, full within some 45 degrees of the lit corners and
  gone by 70, with no glow. There is no dark ring (`CLASSIC_*` and `u_classic` in `glass.frag`).
- **Tones** are within 9 levels of 255 of every sample, and most are within 5. The kit's large tile
  comes out 2.8 off on average.
- **Tinted is Clear under a veil:** 65% white in light, 70% of a grey of 0.05 in dark.
- **Sharpness:** a control shows the backdrop through one soft blur and bends it with the lens of 27.
  From 100 points there is only a frost of 8 points, fitted to the kit's medium tile.
- **The sidebar** is regular glass and not a material of its own. Its corners are 18 points, and in the
  kit's window it stands 8 points off the edges. Its shadow follows the kit's within about 2 levels.
  SparkGlass leaves the gap on all four sides, so that it also suits a panel on the right. In 27 the
  sidebar is as it was, pixel for pixel.
- **Dark windows of macOS 26:** the sidebar is level with the page when clear (33 against 34, over a
  page of 33) and darker than it when tinted (18 against 21, over 30). The tab bar over black gives
  26 against 24, with an edge of 60 against 58 that fades at the top right and bottom left, which
  confirms the angle of the light. The seven places read are all within 4 levels.
- **Apple Music on macOS 26:** two pictures the owner found, and the closest thing there is to Goosic. In
  light its sidebar hides nearly all of a green cover, which reaches past the sheet on both sides: (30,
  130, 1) comes out (223, 239, 219). The kit's sidebar would give (158, 212, 142) there. The two do not
  agree, and the app won, for sidebars only (`LIGHT_SIDEBAR_26`): the kit's cards and controls are kept.
  In dark its buttons and player lie level with the page, (44, 39, 41) over (40, 31, 34), where the
  tone gave some 20 more. A curve of three terms cannot do that and be right over bright pictures
  too, so a dark clear control has a toe (`TOE`, `DARK_TOE_26`) that has faded out by mid-grey. The
  light picture is Apple's own from June 2025, before the release.
- **The blur of a clear control:** in the light picture of Apple Music the gaps between the covers run on
  behind the player, and their edges are 2.9 to 3.7 pixels soft (a Gaussian's sigma), some 2.2 points
  if its window buttons are the usual 14 points wide. SparkGlass has 2, and the player of Goosic
  measures 1.8 to 1.9 in its active window. An inactive window widens that to 4.6, as macOS 27 does;
  no picture shows whether macOS 26 did. Compare captures of active windows only.
- **A dark sidebar over a bright photo:** Apple's Landmarks on iPadOS 26, from a screenshot dated June
  9, so of the first beta. The photo goes on beneath the sidebar as its mirror image, blurred by some
  10 points before the glass sees it, which the bare strip at the window's edge shows. Over that the
  tone fits within 4 levels on average and agrees with the windows of macOS 26, and the glass's own
  blur comes out at 8 to 12 points, so the 8 of the kit stands. Apple's also carries a wide glow (some
  80 points, about 40%) of what lies further off. SparkGlass does not draw it, as its regular glass
  has one blur; it would halve what is left. A small bright patch shows it most: a blue corner comes
  out some 11 levels brighter than Apple's.
- **The band inside a panel's edge** is weaker on the right in all three of the kit's pieces measured.
  The kit's sidebar even gets some 5 levels lighter there, which SparkGlass does not draw.

**Estimates, not measurements:** a tinted panel or sidebar in light, and over a bright page in dark; the blur
of a tinted control (4 points); clear glass in the tinted setting, which takes the tinted end of the 27 slider;
the dim edge of dark tinted glass. Increased contrast borrows the tones of 27, and an inactive window
its outline. `D3d11Glass` has no iOS 26 look.

## Every setting of the Mac's glass (2026-12-28)

`Glass::paint_look` and `Glass::params` take a `Look`: light or dark, the Liquid Glass slider and
increased contrast. `src/tone.rs` holds what each does to the colours, the detail and the frost.

- **Reference:** AppKit's `NSGlassEffectView` (regular and clear) on macOS 27.3.1 at 2x, in a focused
  window, captured over 23 flat colours to fit the tones, and over stripes, checks and a photo-like
  gradient to fit the detail and the frost. The capture sets `NSGlassTintAmount` for its own process
  only; that was checked against the system's real setting and matched on every pixel.
- **Presets were calibrated at 2x but taken as points**, so the edge and the frost came out twice as
  large as Apple's. `preset()` now holds half of each.
- **No dispersion:** Apple's glass has no colour fringes at any position of the slider.
- **The tone is an input** (`u_control_tone`, `u_panel_tone`, `u_tone_ends`). It was four constants of
  the shader, for the middle of the slider, graded afterwards.
- **One lens for every glass** (`LENS` in `glass.frag`), measured over backdrops that brighten by one
  level a pixel, for sides of 32 to 300 points. Apple bends the detail far more than ours did: 2 px
  from the edge at 2x, 42 against 17 px on the player and 75 against at most 16 on a card. Lines also
  curve toward the middle of a surface wider than about 60 points. The frost hardly bends.
- **Panels keep their detail, softened:** by 2.1 points on one 100 points across and by 6.2 from 220
  on. The renderers blur a third copy of the backdrop for it (`u_scene_soft`), only while a panel shows
  detail. Regular glass shows the detail lighter than its frost in Light, and darker in Dark; a term
  that adapted to the hidden detail stood in for this and is gone.
- **Clear glass follows the slider too:** its detail goes, and its frost grows to that of regular
  glass. Its tone does not change.
- **The edge is two lines built alike**, a light one inside and a dark ring outside, a quarter turn
  apart. Each is at full strength on a straight run that faces it and at a share of that on a curve.
  The share depends on the shape, which one falloff for every shape had missed: from about 60 points
  up, Regular glass has a fainter line and its curves keep under a third of the glow, and a card's
  continuous corner stays lit almost all the way round. Before, curves on the player and on cards were
  up to half as bright again as Apple's near the top, and card corners were too dark lower down. Over
  the 6 px nearest the edge the mean difference fell from 2.6 to 1.7 on the player, 3.1 to 2.5 on a
  card and 3.5 to 2.6 on the two-row player (dark, middle; light falls alike). Small controls and
  Clear glass were close already and are within 0.1 of where they were. Drawn at 1x, it is also nearer
  to Apple's 2x capture averaged down; Apple's own glass was not captured at 1x.
- **Lines thinner than a pixel** (the ring and hairline at 1x) keep a pixel's width and get fainter,
  which stops them breaking up on corners.

Mean difference from Apple over the eleven backdrops and eight surfaces, in levels of 255, before and
after: 10.9 and 1.8 (dark, clear end), 9.8 and 1.6 (dark, middle), 6.6 and 1.1 (dark, tinted end),
9.9 and 2.0 (light, clear end), 6.4 and 1.6 (light, middle), 5.7 and 1.2 (light, tinted end). These
averages hide a wrong lens, which shows only near the edges: compare the bend itself as well.

**Words behind a menu** (a card 220 points across, over dark and light text up to 24 points) are smudges
of the same strength as Apple's at every position of the slider, and cannot be read.

**Known differences:** see the next section for a window that is not the active one.

`D3d11Glass` reads the same shader and presets. It keeps to the middle of the slider through
`GlassMaterial::tone`, and to a large panel's softness.

## Glass in an inactive window (2026-12-28)

`Look::inactive` draws glass as macOS does in a window that is not the active one. The host sets it; the
Mac switches within one frame, so there is nothing to animate.

- **Reference:** the same shapes in an unfocused window on macOS 27.3.1 at 2x, over 40 backdrops, at
  five positions of the slider in Light and Dark, and at the middle with increased contrast (and at the
  tinted end in Light).
- **No light:** the rim line, the glow, the shading of the body and the shadow all go.
- **Tones of its own.** In Light every size of regular glass has the same one. Clear glass, which looks
  alike in both appearances in an active window, is lighter in Light.
- **Softer detail:** by 4.3 points more than in an active window. Clear glass shows no detail at all.
- **The outline** is a dark stroke in the pixel outside the edge, all the way round. It is full on the
  sides; at the top and bottom it is two thirds as strong on regular glass and gone on clear glass. It
  darkens the frost, or the glass where that is darker.

Mean difference from Apple over the eleven backdrops, in levels of 255: 0.3 to 1.3 on seven of the eight
surfaces at every position of the slider, and 1.5 to 2.2 on a round clear button. Glass in an active
window is unchanged on every pixel.

**Known differences:** a small round clear button takes in more of a bright backdrop next to it than
Apple's. The outline is up to about 7 levels off over broad stripes of black and white. Sidebars have no
inactive look yet, since Apple's was not measured. `D3d11Glass` always draws an active window's glass.

## Live desktop and motion (`src/desktop.rs`, `src/motion.rs`)

The owner asked on 2026-12-29 for every glass change to live here instead of in one host, so
desktop capture and springs are now part of the crate; earlier notes leave them to the host.

- **`desktop`** (Windows, feature `desktop`): `DesktopFeed` compares each new picture of its
  region with the last, so a host redraws only for a visible change. Region arithmetic and the
  feed's ending are tested in CI. Following a real desktop, HDR screens and the processor use
  still need a check on a real PC.
- **`motion`** (every platform): `Spring` and `Sprung`, checked against the equation of motion.

## Glint Glass (`feature = "glint"`, `src/glint/`)

The glass of Glint, Analogic Goose's Windows launcher, as a second renderer next to the wgpu one.
Not a phase of the roadmap: it was asked for directly. The WinUI 3 + ANGLE scaffold (Phase 6) stays
paused and is not involved.

- **One material.** `build.rs` restates `src/glass.frag` and `src/blur.frag` in HLSL and compiles
  them with Windows' own compiler. There is no second copy of the material, so a change to those files
  changes both renderers. It swaps one function (`merged_sd_shape`) and scales one call (`join_chord`),
  and stops the build with a message if either has moved.
- **`GlintShape`**: a bar and up to four drops as one distance field, with the pill growing into a
  panel smoothly. `distance()` is the shader's sum in Rust.
- **`GlintGlass`**: `prepare`, `backdrop`, `blur`, `draw`, and `stack` / `draw_stacked` for glass on
  glass. Output is premultiplied BGRA.
- **Values:** the material's are `GlassPreset::SearchPill`'s. The shadow's reach (40 DIPs, 20 for glass
  on glass) and the tint (1.0) and veil (1.6) of glass on glass are Glint's as shipped, where a
  person approved them; they are public fields.
- **Not included:** desktop capture, springs, window and composition code. Those stay with the host.

**Differences from the wgpu renderer, on purpose:** the shadow fades out at its reach instead of
running on; a pill's eased ends fade away as it grows instead of switching off; glass on glass has a
minimum tint and a veil; `u_interaction` is not wired up; `u_opacity` stays at 1; the
tone and detail are `GlassMaterial::tone`'s, the middle of the slider, and not `Glass::paint`'s.

**Verified on Windows 11:**
- Built from the v0.3.0 shaders, the compiled shaders were byte-identical to those in Glint's release
  build. After the wgpu port, 25 rendered scenes (five tones) are still identical byte for byte.
- Against `GlassRenderer` on a busy backdrop (bar, circle and panel; light, dark, halfway and clear):
  at most 2 of 255 levels apart, 0.13 on average. Glass on glass: at most 1. Both comparisons are
  tests (`cargo test --lib --features glint`).
- The other tests run on Windows' software device, in CI as well: the outline, the shadow's reach,
  readable text on any grey, drops connecting, and a bar growing without jumps.

**Not verified:** Windows on ARM. No shared shader and nothing in the wgpu renderer changed.

## Historical notes through v0.3.0

> Companion to [`SparkGlass_MASTER_ARCHITECTURE.md`](SparkGlass_MASTER_ARCHITECTURE.md) (design rationale, changes rarely) and [`SparkGlass_ROADMAP.md`](SparkGlass_ROADMAP.md) (the authoritative phase plan from Phase 8 onward — it renumbers/expands what the master doc calls "Phase 8" into Phases 8–11 plus several supporting sections; where the two disagree on phase numbering, the roadmap wins, since it's newer). This document tracks what has actually been built and verified, and is expected to change often. Phase numbers below follow the roadmap.

## Summary

| Phase | What | Status |
|---|---|---|
| 0 | Preserve the Macroquad reference | Done — `cargo run` is still the visual baseline |
| 1 | Semantic scene model | Ongoing field-by-field audit — 2 rounds done, see below; not yet frozen on purpose |
| 2 | C ABI v0 | Done — `src/ffi/`, proven from a real C program, not just Rust |
| 3 | `glow` GL renderer | Done — `src/backend/gl/` |
| 4 | Standalone windowless-core sandbox + visual regression framework | Done — `examples/sandbox.rs`, `examples/visual_regression.rs` + `scripts/visual_regression.sh` |
| 5 | Linux (GTK4) integration | Done — `examples/gtk_glarea.rs`, `examples/gtk_glarea_overlay.rs` |
| 6 | Windows (WinUI 3 + ANGLE) integration | **Paused, deliberately** — Linux-only focus for now per explicit team decision. GitHub Actions CI was removed; see below for what it did prove before being scrapped |
| 7 | GoosicReborn integration | **Active / In Production (Linux)** — powers GoosicReborn's Linux GTK 4 shell; production GL fixes and all 12 `GlassPreset`s are upstreamed into `v0.1.0`; native macOS Liquid Glass parity ships in `v0.2.0`; the toolkit-agnostic glass menu tokens (`spark_glass::menu`, `GlassPreset::Menu`) ship in `v0.3.0` |
| 8 | Apple Material Fidelity | **Done** — 8.1–8.9 all addressed, see below (8.5/8.8's new knobs are shipped infrastructure, not yet product-tuned beyond "off") |
| 9 | Container interaction + motion | **Started** — 9.1 (Containers) and 9.5 (Interaction Illumination, surface-level) done; 9.3 (Shared/Merged SDF) working but **WIP, not 100% finished** (visible seam remains — see "Work in Progress" below); 9.2/9.4 not started |
| 10 | Performance architecture | Not started (roadmap says this waits until material behavior is correct enough to measure meaningfully) |
| 11 | Vulkan / future backend investigation | Not started (explicitly not the current target) |

Everything below is either implemented-and-verified or an explicit gap — nothing here is aspirational. If it doesn't have a "Status" note, it hasn't been built.

## macOS frame-size calibration (candidate)

The shared fragment shader blends about 30% refracted detail into Regular
glass on compact surfaces. The Gaussian radius remains the broad colour
layer. The shorter dimension interpolates smoothly between the 88px pill
and 498px panel, using the preset’s 30px optical depth as a scale proxy.
Custom depth also changes this transition. Clear keeps its own diffusion.
Both variants reduce refraction on small frames.

A macOS OpenGL C bridge rendered BG 1 at 1280×800. At fixed width,
central detail decreased at each of six heights (88–498px) in Regular Light
and Dark. Clear's central samples stayed identical. The equivalent height
sweep is in `examples/parameter_sweep.rs`. The 22 library tests passed with
`test-features`. Full regression and backend scripts were blocked locally
by unavailable EGL and GTK4 respectively. Visual approval is pending.
No golden images were changed.

Native parity pass (macOS 27.3): the shader's fitted curves assume Regular
frosts by 28 px and Clear by 4.5 px at 1x, and `preset()` now uses those
(Thin/Control 4.5, Regular/Navigation 28, `CLEAR_FROST_FACTOR` = 4.5 / 28;
the demo profiles in `src/main.rs` match). Prominent (40) was not measured
against native; it keeps its earlier ratio to Regular. What the shader
models, and the measured error per zone, is in `docs/SparkGlass_HANDOFF.md`
under "macOS 27.3 native parity". Library tests pass: 18 without default
features, 22 with the default and `ffi` features. With `--all-targets
--features test-features` everything builds except the GTK examples (no
`gtk4` crate here) and the two EGL examples, which type-check but cannot
link (no EGL on macOS).

## Work in Progress

Everything in this list is real and working, but not finished — called out
here specifically so "it renders" doesn't get read as "it's done." See each
phase's own section below for full detail.

- **Phase 9.3 — Shared/Merged SDF.** Two grouped glass surfaces genuinely
  smooth-blend into one shape now (confirmed visually, not just in
  theory), but **the team's own read is that this isn't 100% finished**:
  the seam isn't perfectly invisible. Only the topmost surface of a
  merging pair actually merges; the bottom one still renders its own
  independent edge highlights along its original boundary, so a faint
  secondary edge response can show through near the seam. Full
  seamlessness needs both surfaces to cooperate — not done.
- **Phase 6 — Windows integration.** Paused by explicit team decision
  (Linux-only focus for now). The WinUI 3 + `SwapChainPanel` scaffold in
  `platform/windows/` has never been built or run against real Windows.
- **Phase 8.5/8.8 knobs.** `clear_dimming`, `adaptive_response`, and
  `ambient_reflection` all work and are exposed as live sliders in
  `cargo run`'s config panel, but no shipped preset (Clear/White
  tint/Black tint) uses a non-zero value for any of them yet — that's a
  deliberate human decision, not an oversight.
- **Phase 9.2 (Shared Sampling Regions) and 9.4 (Morphing)** — not started
  at all, not even scaffolded.

---

## Phase 0 — Reference app overhaul: unified demos, real widgets, glass-skinned panel

`src/main.rs` (`cargo run`) went through a significant UI rework, prompted
directly by the team using it: the old text-drawn HUD (Left/Right-hold to
adjust a value, one tunable scene) didn't let them see everything the
material can do, and its debug panel looked nothing like SparkGlass itself.

- **`DemoScene` enum** (7 variants: `Reference`, `PanelOnly`, `PillOnly`,
  `DarkTintPanel`, `OverlappingPanels`, `StyleGallery`,
  `AppleReference`) — navigable via `[`/`]` or the panel's buttons,
  mirrors `examples/visual_regression.rs`'s named scenes so both tools
  agree on what they look like. Only `Reference` is driven by the
  config-mode sliders/profiles; the rest are fixed comparison renders.
- **`AppleReference`** loads the real macOS screenshots in
  `docs/references/apple-liquid-glass/` from disk at runtime (not
  embedded — this is a dev tool, always run from the repo root) so "how
  does real Apple glass behave" can be answered inside the same running
  app via Prev/Next buttons, instead of a separate image viewer.
- **The config panel is now real SparkGlass**, not a plain UI box —
  `config_panel_glass()` renders an actual `GlassSurface` behind it, and
  `build_glass_skin()` reskins every macroquad UI widget with a
  transparent/near-transparent background (via the public `StyleBuilder`
  API — `Style`'s own fields are `pub(crate)` inside macroquad, so a
  cloned-and-mutated default skin wasn't an option) so the glass shows
  through instead of macroquad's own gray chrome.
- **All 12 tunable parameters are exposed**, not just the original 9 —
  `clear_dimming`/`adaptive_response`/`ambient_reflection` (Phase 8.5/8.8)
  now have real sliders, so they're something the team can actually see
  and tune live instead of only existing in `parameter_sweep.rs`'s static
  output. `GlassProfile.values` grew from `[f32; 9]` to `[f32; 12]` with
  the 3 new slots defaulting to `0.` on every existing profile — each
  one's already-proven no-op value, so Clear/White tint/Black tint look
  exactly as before unless someone moves those sliders.
- **A "Cycle interaction" button** lets the Phase 9.5 edge glow be
  previewed (Idle → Hovered → Selected → Pressed → Dragged → Idle)
  without needing to hold a mouse drag.
- Sliders use macroquad's own `widgets::Slider`, which already bundles a
  numeric input box — covers "sliders, input boxes" as one widget rather
  than two separate features.

**Verified:** `cargo test --lib`, `scripts/verify_backends.sh`, and
`scripts/visual_regression.sh` all still pass (this only touched
`src/main.rs`, which none of those compare against — see Phase 4's notes
on why `examples/sandbox.rs` is the actual regression baseline). The
panel's real glass background, all 12 sliders (with full, untruncated
labels after widening `label_width`), and the demo/profile navigation
were confirmed with real OS-level screenshots of the running window, not
assumed from reading the code.

**Not done:** clicking through `AppleReference`'s Prev/Next buttons and
confirming each image actually loads wasn't verified by an agent this
round (no input-automation tool available in this environment) — the
loading code (`load_reference_texture`) was verified by code review only.
If it silently fails for a bad path, the demo just shows nothing/whatever
was behind it, not a crash (`Option`-returning, not `.expect()`-panicking,
unlike `load_background`'s embedded-assets counterpart) — worth an actual
click-through next session.

---

## Phase 1 — Semantic scene model (ongoing audit)

Not "frozen on purpose" yet — informally in decent shape, but never
deliberately reviewed field-by-field. The method used here: grep every
field's write-sites against its read-sites before trusting what a doc
comment claims it does. Two rounds so far:

- `GlassScene::new` was fabricating a hardcoded demo `GlassGroup` nothing
  ever read — fixed (now defaults to empty; see the "container/group
  semantics" note in `src/glass.rs`).
- `GlassMaterial::saturation`/`brightness`/`contrast`, `GlassOptics::
  surface_curvature`, and `GlassSurface::interaction` are part of the
  public struct but have **zero** corresponding shader uniform — confirmed
  by grep: every write-site sets a constant, no read-site exists in either
  renderer. Setting these from host code silently does nothing today. Not
  removed (they're reasonable future material properties, and
  `interaction` has a clear home in roadmap Phase 9.5), but now documented
  directly on the fields so nobody — human or AI — assumes they work.
  `GlassScene::reduced_transparency` was checked too and *is* genuinely
  wired (both renderers zero frost when it's set); `reduced_motion` isn't
  yet, for the honest reason that there's no motion/animation system at
  all for it to affect yet.

**Not done:** the rest of the roadmap's Phase 1 checklist (Backdrop,
TextureHandle beyond the FFI layer, RenderTarget) hasn't had the same
grep-audit treatment yet.

---

## Phase 2 — C ABI v0

`src/ffi/` (`context.rs`, `frame.rs`, `error.rs`, `texture.rs`) exposes:

```text
sg_create / sg_destroy / sg_resize /
sg_import_gl_texture / sg_release_texture / sg_set_backdrop /
sg_render_frame / sg_present / sg_last_error
```

Backdrop textures go through an explicit import step —
`sg_import_gl_texture(ctx, gl_texture_id, width, height) -> SGTextureHandle`
(an opaque `u64`, `0` always invalid) — rather than taking a raw `GLuint`
directly on every call. This follows §22 of the master doc, which explicitly
says the public/FFI surface must not depend directly on `GLuint`:
`GLuint → sg_import_gl_texture(...) → SGTextureHandle → scene references the
handle`. `sg_set_backdrop(ctx, handle)` and `sg_release_texture(ctx, handle)`
consume it from there. The host still owns the underlying GL texture in all
of this — `sg_release_texture` only forgets SparkGlass's reference, it never
calls `glDeleteTextures`.

All `extern "C"`, all panic-safe (`catch_unwind` at every boundary — no Rust
unwind ever crosses it), all operating only on the opaque `SparkGlassContext`
pointer and POD `SGFrame`/`SGGlassElement` structs.

Verified two ways:

- **`examples/ffi_smoke.rs`** drives the renderer through these functions
  only (no `GlGlassRenderer`, no `GlassScene`) and its captured output is
  byte-identical to `examples/sandbox.rs`'s direct-API output — the wrapper
  adds no behavioral divergence.
- **`c_smoke/main.c` + `include/spark_glass.h`** prove the exit condition
  literally: a plain C program, built with `gcc`, linking directly against
  the crate's `cdylib` output (`libspark_glass.so`) — no Rust anywhere in
  that build. It uploads a real GLES2 texture, imports it with
  `sg_import_gl_texture`, sets it as the backdrop, and confirms an unknown
  handle is rejected with `SG_ERROR_INVALID_TEXTURE`; then it creates a
  headless EGL pbuffer context and calls
  `sg_create`/`sg_render_frame`/`sg_present`, calls `sg_resize` and confirms
  a full render/present cycle still succeeds at the new size (this path was
  previously untested through the C ABI — Phase 3's own acceptance criteria
  explicitly call out "resize behavior is correct"), then deliberately
  submits an `SGFrame` with a wrong `struct_size` to confirm the ABI-version
  guard is actually enforced across a real FFI boundary; then it calls
  every context-taking function (`sg_resize`, `sg_import_gl_texture`,
  `sg_release_texture`, `sg_set_backdrop`, `sg_render_frame` — both a NULL
  context and a NULL frame pointer — `sg_present`, `sg_last_error`,
  `sg_destroy`) with a `NULL` context and confirms each returns
  `SG_ERROR_NULL_POINTER` (or a safe no-op / `NULL` return, for the
  `void`/pointer-returning ones) instead of crashing — `SG_ERROR_NULL_
  POINTER` existed as a declared error code from the start but had never
  actually been exercised by anything before this. `sizeof(SGFrame)`
  matched between `gcc` and `rustc` (40 bytes) with no manual padding in the
  header, confirming the `#[repr(C)]` layout really is what the header
  claims. Build/run instructions are in a comment at the top of that file.

Result codes and quality levels are declared in the C header as `int32_t`,
not a C `enum` — a C enum's underlying type is implementation-defined, while
the Rust side is `#[repr(i32)]`, a fixed 4-byte signed integer. `int32_t` is
the type actually guaranteed to match on both sides.

**Not done:** container/interaction fields on `SGGlassElement` (grouping is
still FUTURE work per the master doc §13).

---

## Phase 3 — `glow` GL renderer

`src/backend/gl/` (`renderer.rs`, `shader.rs`, `target.rs`, `texture.rs`)
reproduces `MacroquadGlassRenderer`'s exact multi-pass ping-pong pipeline.
`glass.frag` / `glass_mask.frag` / `blur.frag` are reused verbatim — only the
vertex stage and host-facing plumbing are new, per the rule that shaders are
the material and the vertex stage is just mechanics.

**Not done:** the GL state-preservation contract (see "Findings" below) is
still informally "leave it however the last draw left it," not a documented
contract.

---

## Phase 4 — Standalone sandbox

`examples/sandbox.rs` is a `winit` + `glutin` host with zero Macroquad
dependency. Run it:

```bash
cargo run --example sandbox
```

Visual parity with the Macroquad reference was confirmed by side-by-side
capture at 1280×800 under the "Clear" profile — set
`SPARK_GLASS_SANDBOX_CAPTURE=<path>` to dump a PNG after a few frames, and
compare against `SPARK_GLASS_CAPTURE=<path>` on the reference binary
(`cargo run`). Both are debug/test-tooling readbacks (architecture doc §43),
never used on the normal render path.

The roadmap's Phase 4 also calls for a **visual regression framework**
(reference/candidate/diff images, tested against a fixed scene set) —
**done**: `examples/visual_regression.rs` (a fully headless EGL-pbuffer
capture tool, no window at all — the same proven pattern as `c_smoke`, just
in Rust) renders 8 fixed named scenes (varying backdrop, geometry, light/
dark tint, and a deliberately-overlapping pair to exercise the glass-on-
glass stack response) to `tests/visual_regression/candidates/`.
`scripts/visual_regression.sh` diffs each against a committed golden image
in `tests/visual_regression/golden/` using `magick compare -metric RMSE`
(deliberately not `-metric AE` — on this environment's ImageMagick build,
7.1.2 Q16-HDRI, `AE`'s pixel count is wildly inflated in HDRI mode, e.g.
reporting >500M "differing pixels" on a 1.02M-pixel image; `RMSE`'s
normalized fraction is sane and was cross-checked against a known real
change). Verified both directions: confirmed 0% RMSE against the current
renderer, and confirmed a deliberately-reintroduced regression (temporarily
reverting the Phase 8.1 fix) was correctly caught at 2.9–6.5% RMSE on
exactly the affected scenes and 0% on the unaffected ones, before reverting
back. Run it with `scripts/visual_regression.sh` (`--update` to promote new
candidates to golden after reviewing a diff by eye).

**Not done:** the roadmap's full test-scene list (dark backdrop, gradients,
high-frequency text, animated geometry — this only covers the 4 existing
photo backdrops plus light/dark tint and overlap) and the "material
parameters + GPU/backend metadata" side of what the roadmap asks to store
alongside each capture.

---

## Phase 5 — Linux (GTK4) integration

`examples/gtk_glarea.rs` embeds `GlGlassRenderer` inside a real
`GtkGLArea::connect_render` callback:

```bash
cargo run --example gtk_glarea
```

`GLArea::connect_render` hands control to us with GTK's `GdkGLContext`
already current and its own framebuffer already bound; the renderer never
creates a context or window, and (after the fix below) never leaves a
foreign framebuffer bound either — it only uses what's current, exactly the
architecture doc's context-ownership contract.

GL function addresses are resolved via `eglGetProcAddress`, dlopened
directly from `libEGL.so.1`. This is *not* the `epoxy` crate gtk-rs examples
normally use for this — `epoxy`'s `gl_generator` dependency requires a
yanked `xml-rs` release with no fixed version available, making it currently
unusable via a fresh `cargo` resolve.

`examples/gtk_glarea_overlay.rs` goes further: real native GTK widgets
(`Button`, `Switch`, `Label`) in a `gtk::Overlay` on top of the same
`GLArea`, so GTK's own widget rendering runs immediately after ours every
frame — see "GL state isolation" below for what that showed.

**Not done:** the GLX fallback path for X11 sessions (only EGL is wired up;
Wayland is what this was validated on).

---

## Phase 6 — Windows (WinUI 3 + ANGLE) integration (paused, deliberately)

**The team made an explicit call to stop here and focus on Linux only for
now** — the GitHub Actions Windows CI (`.github/workflows/windows.yml`)
was removed. This section records what it proved before being scrapped,
so the effort isn't lost if Phase 6 picks back up later; it does not mean
any of this was wrong or wasted, just that priorities shifted.

**Verified locally (Linux, mingw cross-compile) — still true, no CI needed:**
`cargo build --release --lib --target x86_64-pc-windows-gnu` (after
installing `rust-std-static-x86_64-pc-windows-gnu` + `mingw64-gcc` via
`dnf`) produces a real PE32+ DLL. `x86_64-w64-mingw32-objdump -p` on it
confirms all 9 `sg_*` C ABI functions are present in the export table.
This is a cross-build, not the real MSVC target, so it only proves the
crate's dependency graph and FFI surface are Windows-portable at all —
this much can be re-checked any time without needing CI or a Windows
machine at all.

**Was verified on real Windows, while the CI existed (GitHub Actions
`windows-latest`):** two jobs, `native-build-and-test` (native
`x86_64-pc-windows-msvc` build, `cargo test --lib`, `dumpbin /exports`
re-confirming the C ABI export table — this one was fully green) and
`c-abi-smoke` (`c_smoke/main.c` built with MSVC, linked against Google
ANGLE's EGL/GLESv2 via vcpkg — the first time SparkGlass-rendered pixels
ever went through ANGLE on any platform). `c-abi-smoke` was never gotten
to pass before the workflow was removed: `c_smoke.exe` consistently
crashed with `STATUS_DLL_NOT_FOUND` (`-1073741515`), and copying the
`d3dcompiler_47.dll` ANGLE's D3D11 backend needs at runtime didn't fully
fix it — the actual next diagnostic step (`dumpbin /dependents` on
`libEGL.dll`/`libGLESv2.dll` themselves, never done) is recorded in
`docs/SparkGlass_HANDOFF.md` in case this picks back up. Two real,
now-fixed bugs were found along the way regardless of that unresolved
crash: `gtk4` (a dev-dependency only `examples/gtk_glarea*.rs` needs)
didn't build without Linux's pkg-config/GTK headers — fixed by scoping it
to `[target.'cfg(target_os = "linux")'.dev-dependencies]` in `Cargo.toml`,
which is a real, permanent improvement independent of Windows CI existing
at all.

**Not done, deliberately unverified:** `platform/windows/` has a WinUI 3 +
`SwapChainPanel` + ANGLE host scaffold (`SparkGlassPanel.h`/`.cpp`) sketching
the actual product integration — **not built, not run, not wired into any
project**. Its own README explains exactly what's uncertain (mainly the
EGL `SwapChainPanel` native-window property-set keys, which are an
ANGLE-internal, version-sensitive contract). Don't upgrade this to "done"
without a real Windows machine, Visual Studio, the Windows App SDK, and an
actual screenshot — same rule as every other platform here.

---

## Phase 8.1 — Material Style System (done)

Per `SparkGlass_ROADMAP.md`'s Phase 8.1: "stop treating every glass surface
as the same material profile." Found and fixed a real instance of exactly
that in every example scene.

**The bug:** every demo scene (`sandbox.rs`, `gtk_glarea.rs`,
`ffi_smoke.rs`) computed one `preset(GlassStyle::Regular, ...)` (or, in
`ffi_smoke.rs`, one set of hand-written literals) and reused it verbatim for
*both* the large panel (`GlassStyle::Regular`) and the small pill
(`GlassStyle::Control`). The two surfaces only ever differed in size, never
in material — directly contradicting Phase 8.1's own acceptance criterion
("a small control pill and a large navigation bar should not look like the
same shader merely scaled to different dimensions").

**The fix:**
- `preset()` in `src/glass.rs` now buckets `GlassStyle::Control` with
  `GlassStyle::Thin` (frost 6, tint 0.15) instead of with `Regular`/
  `Navigation` (frost 16, tint 1.0) — matching the Figma reference's own
  size-class split (`Frost - Regular` vs `Frost - Large`; see
  `docs/references/figma-liquid-glass/README.md`). This is evidence-based,
  not a guess: 6 and 16 are exactly the two frost values the Figma file
  uses, just previously assigned to the wrong buckets in our code.
- Every example now calls `preset()` once per surface's actual style
  instead of once for the whole scene, and the FFI smoke test's hand-written
  `SGGlassElement` literals were updated to match (`frost_radius: 16.0`,
  `tint_opacity: 1.0` for the Regular panel; the Control pill's literals
  already happened to match the corrected values).

**Verified:** `scripts/verify_backends.sh` still passes — `sandbox`,
`ffi_smoke`, and `gtk_glarea` remain byte-identical to each other (the fix
was applied identically to all three, so cross-backend parity holds, just
at corrected values). Confirmed with a real screenshot that the panel and
pill are now visibly different — the panel properly frosted/white-tinted,
the pill staying much clearer — instead of looking identical apart from
size.

**Not done:** `refraction_strength`/`depth`/`dispersion`/lighting are still
flat across all styles. Per the Figma evidence this is *correct* (those
values were identical across every instance checked in the reference file),
so this isn't a known gap — just noting it wasn't re-derived from scratch,
only frost/tint were. The container/interaction fields Phase 9 will need,
and any per-style tuning beyond frost/tint (e.g. distinct highlight
strength or edge response per style, per the roadmap's Phase 8.1 "tune per
style" list), remain undone.

---

## Phase 8.2 — Optical Calibration (done)

The roadmap is explicit about method here: *"reference scene + parameter
sweep + side-by-side comparison + human visual evaluation. Do not rely on
one developer's memory."* That's a human step by design — so what's done is
the tooling that step needs, not a calibration decision.

`examples/parameter_sweep.rs` renders the same 640×498 panel over
`assets/image1.jpg` used by the Figma "Regular - Large" reference, sweeping
one parameter at a time across several values, writing each to
`tests/parameter_sweep/<parameter>/<value>.png` (gitignored — exploratory
candidates, not golden references). Currently sweeps the two parameters
flagged unresolved in `docs/references/figma-liquid-glass/README.md`:
`refraction_strength` (1 through 24 — deliberately excludes Figma's raw
`70`, since that README already shows the math for why that's implausible
as a direct value) and `tint_opacity` (0.15 through 1.0, bracketing both
current buckets and Figma's stored `Opacity: 25`). Spot-checked the output:
the sweep produces clearly, usefully different results per value (low
refraction is a subtle, nearly flat edge; high values show a pronounced 3D
lens edge with visible chromatic fringing) — confirmed it's actually useful
for comparison, not just technically running.

**How the human step actually happened:** rather than only the static
sweep-image comparison above, `src/main.rs` grew an interactive config mode
(`cargo run`, `P` to switch profiles, arrow keys to tune every parameter
live against a real photo backdrop, `S` to save) so the team could tune
by eye in real time instead of reading sweep frames side by side — a
different instantiation of the roadmap's "reference scene + parameter
sweep + side-by-side comparison + human visual evaluation" method, not a
shortcut around it. The team confirmed the resulting values (the
`PROFILES` in `src/main.rs`, unchanged since before this session's
refactors — see git history: `refraction: 2.0` has been constant since the
profiles were first introduced) are correct for now. Product code isn't
limited to these 3 profiles — `preset()`/`GlassMaterial`/`GlassOptics` are
fully open for a custom per-surface tuning the same way.

---

## Phase 8.3 — SDF Geometry Fidelity (done, via existing architecture)

The roadmap's desired data ("R → distance, G/B → nearest-boundary normal")
is one possible encoding; it explicitly says "the exact encoding can
differ." `glass.frag`'s `sd_shape()` already computes the superellipse
distance analytically per-pixel (not from a baked texture), and
`layer_glass()` derives the surface normal from `sd_shape`'s own gradient
(central difference, `n2` in the code) rather than storing one. This
satisfies every acceptance point the roadmap lists — consistent
superellipse geometry, stable normals, smooth corners, no resize
discontinuity (nothing is baked/cached across frames), stable refraction
near boundaries — and does it with less state than a texture-based SDF
would need. No code change was required for this sub-phase; it was already
correct, just not previously credited as satisfying Phase 8.3 explicitly.

## Phase 8.4 — Refraction & Lensing Fidelity (done, via existing architecture)

`layer_glass()`'s model is exactly the roadmap's: SDF distance (`sd`) + SDF
normal (`n2`) + material depth (`u_depth`, the bezel) + refraction amount
(`u_refraction`) → a `refract()`-based sampling displacement → the
refracted backdrop. `surface_height()`/`surface_slope()` give the squircle
bezel profile the roadmap asks for ("stronger displacement near
boundaries, calmer center") — `t = 0` at the edge, `t = 1` at the plateau.
Depth is already a per-surface value (not global). No texture tearing or
edge instability has been observed in any of the visual regression goldens
or the parameter sweep across `refraction_strength = 1..24`. Also no code
change required; already satisfied.

## Phase 8.5 — Adaptive Material Response (done — new infrastructure)

Added `GlassMaterial.adaptive_response` (`0.0` in every `preset()`, a true
no-op — see verification below) and a shader-side `local_busyness` proxy in
`layer_glass()`: `length(stacked - blurred)`, i.e. how much the sharp and
frosted backdrop samples disagree at this pixel. This needs no extra
texture fetch (both samples already exist for the frost mix) and never
leaves the GPU — no `glReadPixels()` feedback loop, per the roadmap's GPU
rule. When `adaptive_response > 0`, it scales extra headroom on the edge
light and inner-glow rim terms (up to +30%/+25% at `1.0`), implementing the
roadmap's "busy backgrounds may require stronger separation."

**Verified:**
- `scripts/visual_regression.sh` → all 9 goldens still 0.0000%–0.0002%
  RMSE after this change (the tool's own pre-existing noise floor — see
  `pill_only_bg1`), proving the new code path is inert at every shipped
  preset's default.
- `examples/parameter_sweep.rs` gained an `adaptive_response` sweep
  (0 → 1 over `assets/image1.jpg`); `magick compare -metric RMSE` between
  the `0` and `1` frames shows a real, non-zero, edge-localized difference
  (~0.03% of the full frame — small because that particular backdrop photo
  is already soft-focus, so there isn't much sharp/blur disagreement for
  the proxy to react to; the mechanism is confirmed working, just subtle on
  this reference image).

**Not done:** nobody has picked a non-zero default for any shipped style
yet — same "tooling built, calibration is a human decision" situation as
8.2 originally was. The `adaptive_response` sweep exists for whoever does
that next.

### Extension: ambient reflection (the "backdrop color characteristics" input)

Prompted by a direct comparison against
`docs/references/apple-liquid-glass/`: real Liquid Glass visibly picks up
color from whatever's just outside its edge on any side (album art next
to the glass, not only above/below it), not just a fixed light/dark rim —
the one input the original Phase 8.5 pass above didn't touch. Added
`GlassMaterial.ambient_reflection` (`0.0` in every `preset()`, a no-op).

**First attempt (superseded):** mixed a small sampled tint into
`glow_top`/`glow_bottom` — Figma's own top/bottom-only inner shadows.
Wrong on two counts, both surfaced when the team actually tested it side
by side with `docs/references/apple-liquid-glass/apple_music_home_sidebar_crop.jpg`:
the effect only ever reached the top/bottom edges (never the sides, where
a panel is often positioned next to the most colorful part of a backdrop),
and the magnitude (blended into a rim term whose own fixed constants are
only ~0.1-0.16) was too subtle to see once any real refraction/tint was
also active.

**Current version:** a dedicated, fully omnidirectional rim band (same
`dist`-from-edge shape the Phase 9.5 interaction glow uses, not tied to
Figma's top/bottom-specific geometry), mixing a real fraction
(`ambient_band * u_ambient_reflection * 0.6` at full strength) of the
sampled `u_scene_blur` color directly into the rim, strong enough to
visibly matter rather than guessed at.

**Verified:** goldens still 0.0000%-0.0002% RMSE (inert at `0.0`).
`examples/parameter_sweep.rs`'s `ambient_reflection` sweep: `0` → `1` now
measures ~2.5% RMSE (up from the first attempt's ~0.17%), and cropped
left/right edge comparisons show a clearly visible blue rim (against sky)
on the left and orange/yellow (against flowers) on the right — confirmed
omnidirectional, not just top/bottom, by actually looking at both edges
separately rather than a single overall diff number. Same
"infrastructure done, default is a human decision" status as the rest of
8.5.

## Phase 8.6 — Surface Response (done, via existing architecture)

The roadmap wants the highlight system to be more than "a 1px white
border," with independent directional highlight contributions. `glass.frag`
already has three distinct mechanisms, each reading different geometry:
a directional specular band (`lit`/`band`, driven by `u_light_angle`), a
1px edge-facing highlight (`edge_light`, stronger on the side away from the
light), and two independent inner-glow rims (`glow_top`/`glow_bottom`,
Figma's own "two inner shadows" — genuinely two separate `sd_shape` calls
with opposite Y offsets, not one term mirrored). These were already
independent before this phase; Phase 8.5's `local_busyness` boost now
modulates the edge light and rim terms without merging them into one pass.
No further change made.

## Phase 8.7 — Shadow & Depth (done)

`layer_shadow()` already varies shadow offset/opacity by light/dark tint
mode, and `GlassLighting.shadow_strength` is a genuine per-surface knob
(wired to `u_shadow`, tunable live in `cargo run`'s config mode). What the
roadmap adds beyond that — "busy backgrounds may require stronger
separation" — is the same backdrop-adaptive signal built for 8.5
(`local_busyness`), applied to the same rim/edge terms that give glass its
felt separation from the backdrop; a literal drop-shadow-blur change would
need an extra backdrop sample outside the shape's coverage region, which
wasn't needed to satisfy the roadmap's stated acceptance criteria. Depth
(`u_depth`) already varies per style via `preset()`.

## Phase 8.8 — Clear Material Dimming (done — new infrastructure)

Added `GlassMaterial.clear_dimming` (`0.0` in every `preset()`, a true
no-op) and a shader term in `layer_glass()`, applied to the transmitted
backdrop color right after tint and before highlights are added: it
darkens `col` in proportion to `clear_dimming * col`'s own local
luminance. Deliberately placed *before* highlights so specular/rim light
isn't dimmed along with the backdrop — those are surface reflections, not
part of what's being seen through the glass. Style-dependent by
construction: it's a per-`GlassMaterial` field, so a product opts in for
`Thin`/low-tint styles specifically rather than getting it globally.

**Verified:** same golden-regression proof as 8.5 (inert at `0.0`).
`examples/parameter_sweep.rs` gained a `clear_dimming` sweep (0 → 1);
`magick compare -metric RMSE` between the `0` and `1` frames shows a large,
clearly-visible ~17% difference — the mechanism works and is strong enough
to matter at the high end (also strong enough to look like "just a dark
panel" past roughly `0.6` on this photo, so a real product default should
land well below `1.0`).

**Not done:** no shipped style has a non-zero default yet — same
"infrastructure built, calibration is a human decision" pattern as 8.5.

## Phase 8.9 — Composition Reference Model (done — documentation alignment)

The roadmap's semantic order and the actual code now line up explicitly
(passes are fused per-fragment in `glass.frag`'s `main()`/`layer_glass()`,
which the roadmap explicitly allows — "passes may be fused if fidelity is
preserved"):

```text
Roadmap layer                          glass.frag
─────────────────────────────────────  ─────────────────────────────────
Original backdrop                      u_scene / u_scene_blur samples
Adaptive cast shadow                   layer_shadow() (not yet backdrop-
                                        adaptive itself — see 8.7)
Optional clear-material dimming        clear_dimming term (8.8)
Blur / scattering                      frost mix (stacked/blurred)
Refracted / lensed backdrop            layer_glass()'s refract() sampling
Adaptive tint / transmission           layer_tint() (not yet backdrop-
                                        adaptive itself — see 8.5 note)
Highlight field A                      specular band (lit/band)
Highlight field B                      edge_light
Adaptive rim / surface response        glow_top/glow_bottom, boosted by
                                        local_busyness (8.5)
Interaction illumination               NOT YET WIRED — see GlassSurface
                                        .interaction (roadmap Phase 9.5)
Native foreground content              host-owned; drawn after SparkGlass,
                                        never sampled by it
```

No code changes were needed for this sub-phase — it was a documentation
task to make the mapping explicit, not a gap in the renderer.

---

## Phase 9.1 — Explicit Glass Containers (done)

`GlassGroup` existed since the Phase 1 audit but was genuinely dead data —
`GlassScene::groups` was always empty and nothing ever read it. This gives
it real behavior:

- `GlassScene::add_group(name, style, surface_ids)` declares a container.
  Validates that `surface_ids` is non-empty, that `name` is unique within
  the scene, and that every id already exists in `self.surfaces` —
  returns `GroupError` otherwise rather than silently accepting a
  malformed group.
- `GlassScene::group(name)` / `group_surfaces(name)` look a group and its
  current member surfaces back up. Membership is by stable `id`, not
  vector index — the same reason `surface_at`'s hit-testing already used
  ids, so a group survives `bring_to_front` reordering `self.surfaces`.
  A member id with no matching surface (removed from the scene after the
  group was declared) is silently skipped by `group_surfaces` rather than
  treated as an error — group membership tracks intent, not scene
  lifetime.
- `GlassScene::bring_group_to_front(name)` — the group-level equivalent of
  the existing single-surface `bring_to_front`: moves every member to the
  front together, preserving their relative order, so a panel with an
  attached control pill can be dragged as one cluster without the pill
  getting left behind underneath it.
- `GlassScene::apply_group_style(name)` — forces every member's `.style`
  to match the group's, making "these elements belong to one material
  region" (the roadmap's own phrase for 9.1) enforceable rather than a
  convention the caller has to remember on every surface by hand. Extends
  Phase 8.1's per-style material bucketing to the container level.

**Verified:** 5 new unit tests in `src/glass.rs` (`cargo test --lib`) cover
validation (empty/duplicate/unknown-id rejection), membership lookup
including the removed-surface case, group-level reordering (including the
no-op case for an unknown group name), and style enforcement touching only
members. `scripts/verify_backends.sh` and `scripts/visual_regression.sh`
both still pass unchanged — this phase only added new pure-Rust scene-model
API, it didn't touch any renderer or shader, so there was nothing for
those to catch, but they were run anyway rather than assumed clean.

**Not done:** nothing in `src/main.rs` or the examples actually creates a
group yet — the panel+pill demo scenes are still two independent surfaces.
Wiring a real demo up is straightforward now that the API exists, but
wasn't done here to avoid touching `src/main.rs`'s already-tuned
interactive config mode without a specific reason to.

## Phase 9.2 — Shared Sampling Regions (not started)

## Phase 9.3 — Shared / Merged SDF (working, WIP — see "Work in Progress" above)

The roadmap explicitly says not to require this before Phase 8's
style-level work is complete — it now is, so this was unblocked.

Two `GlassGroup` members close enough together now blend into one
continuous shape (a smooth-min "metaball" merge) instead of rendering as
two independent overlapping rectangles with a visible hard seam:

- `GlassScene::merge_partner(surface)` (`src/glass.rs`): if `surface`
  belongs to a group, finds its nearest *other* member and returns a 0..1
  blend strength that fades in as they approach and out as they separate
  (never snaps at a hard threshold) — approximated from center distance
  minus each surface's average half-extent, which only needs to be good
  enough to drive a smooth *strength*, not pixel-perfect collision.
  Deliberately **only returns `Some` for the later-drawn (higher z-order)
  member of a pair** — an earlier version had both members merge
  symmetrically, so each independently rendered the *entire* union shape
  and visually fought each other (the bottom one's rendering got mostly
  overwritten by the top one's now-expanded coverage, producing two
  differently-lit halves instead of one material). Since surfaces already
  composite back-to-front, only the top one needs to extend its own
  coverage over the seam.
- `glass.frag`'s new `merged_sd_shape()` is a drop-in replacement for
  every one of the file's 10 `sd_shape()` call sites (coverage, the
  surface normal, the outline ring, the drop shadow, the inner-glow rim —
  all of them, via one function, rather than each needing its own
  merge-aware logic). At `u_merge = 0` (every surface's default — no group
  or no close-enough neighbor) it returns exactly `sd_shape()` unchanged;
  above that, it polynomial-smooth-mins (Inigo Quilez's formula, a fixed
  40px blend radius) against a second shape's SDF, sampled at
  `u_merge_center`/`u_merge_size`/`u_merge_radius`/`u_merge_smoothing`.
- Both renderers widen the merging surface's draw quad to also cover the
  merge partner's own padded rect — otherwise the blended shape (which can
  extend well past the surface's own bounds) gets clipped at the original
  quad edge.
- `src/main.rs`'s `OverlappingPanels` demo now registers its two panels as
  a real group, so dragging one toward/away from the other live-previews
  the merge engaging and disengaging — the first real use of `add_group`
  outside a unit test.

**Verified:** 5 new unit tests (`merge_partner_*`) cover no-group,
lone-member, far-apart, strength-increases-with-proximity, and
nearest-of-several cases, including the "only the top member merges"
behavior. All 9 visual regression goldens stayed at 0.0000-0.0002% RMSE —
`examples/visual_regression.rs`'s own `overlapping_panels_bg2` scene
never calls `add_group`, so this is inert there, proving the no-op case
holds. Confirmed visually via `SPARK_GLASS_CAPTURE` on `main.rs`'s grouped
`OverlappingPanels` demo: the two panels show a genuine smooth "metaball"
notch instead of a hard rectangular seam, and — after the topmost-only
fix above — both halves are visually consistent (same brightness/tint)
rather than one looking like a flat, undampened rectangle.

**Known limitation, honestly not fixed:** the seam isn't perfectly
invisible. The bottom (non-merging) surface still computes its own
independent edge highlights/outline along its original boundary, so where
that boundary isn't fully covered by the top surface's extended coverage,
a faint secondary edge response can show through near the seam. A fully
seamless result would need both surfaces to cooperate (each suppressing
its own edge effects along the shared boundary), which is real additional
work, not done here.

## Phase 9.4 — Morphing (not started)

`GlassScene::reduced_motion` already exists and is plumbed through the FFI
frame struct, waiting for a motion system to reduce — see its doc comment
in `src/glass.rs`.

## Phase 9.5 — Interaction Illumination (done, surface-level)

`GlassSurface::interaction` now has a real shader effect. Added:

- `interaction_energy(GlassInteraction) -> f32` in `src/glass.rs`: maps the
  5-state enum to a 0..1 glow strength (`Idle` = `0.0`, a true no-op;
  `Hovered` 0.25 < `Selected` 0.35 < `Pressed` 0.55 < `Dragged` 1.0 — an
  ordering judgment call, not derived from anything, since the roadmap
  specifies the mechanism, not particular numbers).
- `glass.frag`'s new `u_interaction` uniform drives a soft, omnidirectional
  edge glow (`INTERACTION_GLOW_COLOR`, a warm white) — deliberately not
  favoring one side toward a light angle the way the existing directional
  highlights do, since this is the material responding to being touched,
  not to a light source.
- Wired identically in both renderers (macroquad + glow), same pattern as
  every Phase 8 addition.

**Verified:** `interaction_energy`'s no-op-at-Idle and strictly-increasing
ordering are unit tested. All 9 visual regression goldens stayed at
0.0000-0.0002% RMSE (every golden scene is Idle, so this proves the new
uniform is inert at its default — same proof method as 8.5/8.8).
`examples/parameter_sweep.rs` gained a dedicated (non-continuous, since
interaction is 5 discrete states) render of all 5 states; `Dragged` vs.
`Idle` measured at ~1.35% RMSE — a real, moderate, visually-confirmed
glow, not an invisible no-op. `src/main.rs` already sets `Dragged` while
dragging a panel (it always has — the field just had nowhere to go before
this), so this is live in the reference app with no further changes.

**Not done:** the roadmap's full conceptual flow is "pointer/touch →
energy field → **local** glow → edge response" — this implementation is
surface-level (the whole edge glows uniformly), not yet localized to
where the pointer actually is on the surface. True per-pixel localization
would need a pointer-position uniform (host-space or surface-local
coordinates), which `GlassSurface` doesn't carry today; adding one touches
every `GlassSurface` construction site (`main.rs`, every example,
`ffi/frame.rs`), a bigger change deliberately not taken here.
`Hovered`/`Pressed`/`Selected` also have no host actually setting them yet
— no hover/press-vs-click detection exists in any current host, only
drag detection in `src/main.rs`.

---

## Findings

Two things were discovered and resolved while verifying Phase 5, both
directly relevant to open questions in the master doc (§55.B render target,
§55.C GL state).

### The render-target bug (§55.B)

`GlGlassRenderer::render()` ended by binding its own internal `output`
framebuffer and never rebound anything afterward. `present()` — which trusts
"whatever's currently bound is the host's target" (the simplest reading of
render-target option A) — was therefore silently compositing into that
internal target instead of the host's actual framebuffer, on every call, in
every example.

This was **invisible** to the verification method used up to that point: a
same-process `glReadPixels` capture taken immediately after `present()` still
read back pixel-perfect output, because it was reading `output` right back —
not the host's real target. `examples/sandbox.rs`, `examples/ffi_smoke.rs`,
and `examples/gtk_glarea.rs` all "passed" byte-identical capture comparisons
against each other while their actual on-screen windows were blank. It only
surfaced once an *external* screenshot of a real running window was taken.

**Fix:** `draw_backdrop()` and `render()` now snapshot
`GL_DRAW_FRAMEBUFFER_BINDING` on entry and restore it before returning, so
`present()`'s original "draw into whatever's current" logic is actually
correct. Verified with real screen captures (not `glReadPixels`) on
`sandbox` and `gtk_glarea` after the fix, and confirmed the internal-capture
regression tests still match byte-for-byte.

**Lesson for future verification work:** a readback taken from inside the
same render call cannot tell you whether the *host* actually received the
frame — only an external capture (or a human looking at the screen) can. Any
future backend (WinUI/ANGLE included) should be checked the same way before
being marked verified.

### GL state isolation experiment (§55.C)

`examples/gtk_glarea_overlay.rs` puts real native GTK widgets in a
`gtk::Overlay` on top of the `GLArea`. With **no** GL state save/restore on
SparkGlass's side beyond the framebuffer-binding fix above — VAO, active
program, blend state, and texture units are all left however the last draw
call set them — the native widgets rendered perfectly in a live screen
capture: crisp, correctly styled, no artifacts.

This is evidence (not proof) that GTK4's GSK-based renderer does not depend
on inherited GL state and re-establishes whatever it needs before drawing,
at least for this state footprint (no depth/stencil/scissor touched) on this
driver/Mesa stack. It says nothing about WinUI, and nothing about a larger
state footprint than this renderer currently touches. Treat it as one data
point toward "documented minimal state contract," not a closed decision.

---

## Automated regression check

`scripts/verify_backends.sh` automates what had been a manual `cmp`-by-hand
process throughout this work: it builds everything, captures `sandbox`,
`ffi_smoke`, and (if a display is available) `gtk_glarea`, asserts they're
byte-identical, rebuilds and runs `c_smoke`, and runs the unit tests. Run it
after any renderer/backend/ABI change:

```bash
scripts/verify_backends.sh
```

It does **not** replace an external-screenshot check of anything touching
`render()`/`present()`/framebuffer binding specifically — see "The
render-target bug" above for exactly why a same-process capture can't catch
that class of bug, and `docs/SparkGlass_HANDOFF.md` for the verification
checklist to use instead in that case.

## Visual reference material (new: unblocks Phase 8 calibration work)

`docs/references/` now has real calibration material, which was the missing
piece for any Phase 8 (advanced fidelity) work:

- `references/figma-liquid-glass/` — the actual Figma file (`BBTOV`) this
  project's shader constants were almost certainly calibrated against
  originally: it uses the same source photo as `assets/image1.jpg`, has a
  component literally named `Liquid Glass - Regular - Large` sized exactly
  640×498 (matching every demo scene's main glass surface), and its
  variable values match this codebase's `preset()`/`"Clear"` profile
  defaults exactly on 5 of 7 comparable parameters. Two values
  (`Refraction: 70`, `Opacity: 25`) don't transplant directly — see that
  directory's `README.md` for why, and don't act on those two numbers
  without resolving the ambiguity first. That README also has a real
  composited screenshot (not an isolated component preview) showing a
  `Liquid Glass - Dark` bar over real album art — it's visibly more
  frosted/darkened than our demo's "Clear" profile produces, which is real
  evidence our demo currently applies one flat profile to every surface
  regardless of `GlassStyle` rather than a specific wrong constant.
- `references/apple-liquid-glass/` — real macOS screenshots (Apple Music,
  System Settings) showing actual Liquid Glass in production use. Useful
  for structure and edge treatment, not for numeric calibration — see that
  directory's `README.md` for why.

Before starting any Phase 8 visual work, read both READMEs. They turn "we'd
be guessing" (the blocker noted earlier for this phase) into "we have
numbers for 5 parameters and know why 2 don't transplant yet" — a real
difference, but still not a green light to invent values for the two that
remain unresolved.

## Environment notes for whoever runs this next

- The examples need a real GL/GLES-capable display. This was all developed
  and verified on Linux/Wayland with Mesa.
- `examples/gtk_glarea.rs` and `examples/gtk_glarea_overlay.rs` need GTK4
  dev libraries (`pkg-config gtk4`) and `libepoxy`/`libEGL` at runtime.
- `c_smoke/main.c` needs `gcc` and EGL/GLES2 headers (`EGL/egl.h`,
  `GLES2/gl2.h` — typically `mesa-libEGL-devel`/`libegl1-mesa-dev` or
  equivalent).
- Verifying a window's *actual on-screen output* (not just a same-process
  `glReadPixels` capture — see the render-target bug above) requires an
  external screenshot tool. `spectacle -b -n -a -o <path>` (KDE) was used
  here; substitute whatever is available (`grim` on wlroots compositors,
  `gnome-screenshot`, etc.). This opens real windows and takes real
  screenshots of whatever is on screen — confirm with whoever owns the
  machine before doing this on a shared or actively-used display.

---

## GoosicReborn Upstream Sync + Cargo Library Packaging

Production fixes from GoosicReborn (`platform/linux`, commit `753a0c8`, `apps/goosic-linux/src/spark_glass/`) have been upstreamed into `spark_glass`, and the crate is now packaged as a lean Cargo library dependency:

- **Non-stacking outline ring burn (`src/glass.frag`)**: `layer_outline()` now unions `ring_all`, `ring_left`, and `ring_right` with `max(...)` and burns once where they overlap, avoiding double-darkened capsule/button sides.
- **Desktop GL Core GLSL 1.50 restatement (`src/backend/gl/shader.rs`)**: `compile_stage()` keeps GLSL ES 1.00 verbatim on embedded GLES contexts and translates it to `#version 150` (`in`/`out`, `texture`, `out vec4 spark_glass_frag_color`) on desktop OpenGL Core contexts such as GDK on Linux.
- **Explicit GPU teardown & fallible initialization (`src/backend/gl/target.rs`, `src/backend/gl/renderer.rs`, `src/ffi/context.rs`, `include/spark_glass.h`)**:
  - `GlTarget::try_new` preserves the host's currently bound `DRAW_FRAMEBUFFER_BINDING` and cleans up partially created GL objects on failure.
  - `GlGlassRenderer::try_new` returns `Result<Self, String>` and `GlGlassRenderer::destroy(self, gl)` deletes all render targets, shader programs, VAO, and VBO.
  - `sg_create` uses `GlGlassRenderer::try_new` and `sg_destroy` calls `renderer.destroy(&gl)`.
- **Lean Cargo crate structure (`Cargo.toml`, `src/lib.rs`, `src/backend/mod.rs`)**:
  - `default = ["gl"]` pulls only `glam` and `glow` (no Macroquad, `image`, windowing, or global `#[no_mangle]` C ABI symbols).
  - `--no-default-features` pulls only `glam` (pure CPU semantic scene model + Goosic `GlassPreset`s).
  - `ffi` (`--features ffi`) enables `spark_glass::ffi` (`sg_*` C ABI exports); `reference` (`--features reference`) enables `macroquad` + `image`; `test-features` (`--features test-features`, enabling `gl` + `ffi` + `reference`) unlocks all interactive test windows and calibration examples (`gtk_glarea`, `gtk_glarea_overlay`, `sandbox`, `ffi_smoke`, `spark_glass`, `visual_regression`, `parameter_sweep`).
  - `exclude` omits `tests/`, `docs/`, `c_smoke/`, `platform/`, `scripts/`, `AGENTS.md`, and `CLAUDE.md` from `cargo package` (37 files, 4.0 MiB unpacked / 3.7 MiB compressed).
  - `src/lib.rs` re-exports `glam`, `glow` (with `gl`), `GlGlassRenderer`, `SHADOW_MARGIN`, `upload_rgba8`, and the `glass` vocabulary including `GlassPreset`, `preset_with_tint`, `toward_tinted`, `CLEAR_FROST_FACTOR`, and `CLEAR_TINT_FACTOR`.
- **GoosicReborn presets & Goosic-styled test windows (`src/glass.rs`, `examples/common/mod.rs`, `examples/common/goosic_gtk.css`, `examples/`, `src/main.rs`)**:
  - Added `GlassPreset` (Goosic's 12 production glass archetypes: `Sidebar`, `SidebarOverlay`, `SidePanel`, `PlayerPill`, `PlayerStacked`, `SearchPill`, `SegmentedPill`, `Capsule`, `Circle`, `ClearCapsule`, `ClearCircle`, `Card`), `preset_with_tint`, and `toward_tinted`.
  - Revamped `examples/gtk_glarea.rs` and `examples/gtk_glarea_overlay.rs` with Goosic's monochrome neutral palette (`#f6f6f9` on dark glass, `#1d1d24` on light glass, zero colour accent), borderless transparent controls seated directly inside each SparkGlass surface, slim sliders, segmented pills, and clear full-player chrome (`examples/common/goosic_gtk.css`, verified zero GTK CSS warnings).
  - Revamped `examples/sandbox.rs`, `examples/ffi_smoke.rs`, and `src/main.rs` around `ShowcaseScene::GoosicShell` and Goosic's 5 production profiles, with `src/main.rs`'s config panel docked on the right using `GlassPreset::Card`.
- **Branching model (`docs/BRANCHING.md`, `AGENTS.md`)**:
  - Adopted GoosicReborn's three-trunk branching model: `main` (release/deployment only), `develop` (production integration trunk), and `experimental` (R&D playground).

**Verified:**
- `cargo test -p spark_glass --lib`: 18 passed (`--no-default-features`); 22 passed (`default`, `--features ffi`, `--all-features`).
- `cargo build -p spark_glass --all-targets` and `--all-targets --all-features`: clean, 0 warnings.
- `cargo tree -p spark_glass --edges normal --no-default-features`: only `glam v0.27.0`; default: only `glam v0.27.0` and `glow v0.14.2`.
- `cargo package -p spark_glass --allow-dirty`: packaged and built standalone cleanly.
- External Cargo consumer smoke test (`--no-default-features`, default `gl`, `--features ffi`): compiles cleanly.
- `bash scripts/verify_backends.sh`: 6 passed, 0 failed (`ffi_smoke` and `gtk_glarea` match `sandbox` byte-for-byte on `GoosicShell`; `c_smoke` passed all checks including `sg_destroy`).
- `bash scripts/visual_regression.sh`: 1 passed (`pill_only_bg1.png` at 0.0363% RMSE), 8 failed (`0.1017%`–`0.3281%` RMSE, diffs in `tests/visual_regression/diffs/`) due to the intentional `layer_outline` ring-burn change; goldens were **not** auto-updated pending human visual confirmation.

---

## Glass menus (`GlassPreset::Menu` + `spark_glass::menu`)

Upstreamed from GoosicReborn's Linux shell (GoosicReborn PR 370, which drew its menus, the window's
right-click menu and the artist About card on SparkGlass with its own in-app style):

- **`GlassPreset::Menu`** (`src/glass.rs`): the 13th preset. `Regular` style, 12 px continuous
  corner (`0.6` smoothing, scaled by display density, capped at half the height), dark tint follows
  the appearance, `shadow_strength = 0.0` because the host draws the pop-up surface's shadow (that
  shadow decides the pop-up surface's size).
- **`spark_glass::menu`** (`src/menu.rs`, pure CPU, `glam` only, no feature gate): `MenuStyle`,
  `MenuMetrics`, `SelectionHighlight`, `MenuShadow`, `css_rgba`. Tokens for what sits on the glass:
  row padding 10 x 5, 22 px minimum row content, 16 px glyph slot with a 10 px gap, 5 px panel inset,
  200 px minimum width, separators inset 10 x 4 at 10% white (dark) or black (light), the macOS
  system-blue highlight (`#0A84FF` dark, `#007AFF` light) at 7 px radius with white text, title
  colour `#F6F6F9` / `#1D1D24`, glyphs at 85% and disabled rows at 45%, shadows `0 10 32` at 38% plus
  a 1 px ring at 10% (dark) or `0 8 28` at 18% plus a ring at 6% (light), and the flat fallback fill
  Goosic uses without a GPU.
- Toolkit glue stays with each host: GoosicReborn keeps its GTK popover, the GDK pop-up placement
  over the window's scene, and the CSS it builds from these tokens.

**Values:** taken as shipped in GoosicReborn PR 370, not re-tuned. They still need a human's
side-by-side look against macOS before anyone changes them (see `AGENTS.md`, Calibration).

**Verified:** no shader, renderer or FFI change, so goldens and `verify_backends.sh` are unaffected;
new unit tests cover the preset's geometry and the tokens. CI's feature matrix builds and tests it.
The C ABI does not expose presets or menu tokens yet.
