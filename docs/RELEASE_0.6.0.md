# SparkGlass 0.6.0

Matches Apple's glass in every setting of the Mac, reads the desktop behind a window
live on Windows, and adds springs for glass that moves.

## Apps look different after this update

The presets, the lens and the edge changed for every renderer, so an app's glass changes
as soon as it moves to 0.6.0, with no code of its own. That includes Glint, which draws
through `D3d11Glass`: edge and frost are half as wide, colour fringes are gone, and the
backdrop bends further near the edge. Look at your app before you ship it.

## Changed

- **Measured against `NSGlassEffectView`** on macOS 27.3.1, at each position of the Liquid
  Glass slider, in light and dark and with increased contrast. The mean difference over
  eleven backdrops and eight surfaces fell from between 5.7 and 10.9 levels of 255 to
  between 1.1 and 2.0.
- **Edge and frost were twice Apple's size**: values measured at 2x were taken as points.
- **One lens for every glass**, which bends detail as far as Apple's does.
- **Crisper edges.** The light line and the dark ring follow the shape: fainter on the
  curves of tall surfaces, and lit nearly all the way round a card's corners.
- **Panels keep softened detail**, and words behind a menu can no longer be read.
- **Clear glass follows the slider.** It used to ignore it.

## New

- `Look`, `Glass::paint_look` and `Glass::params`: the material for a size, a slider
  position and increased contrast. `Glass::paint` keeps its signature.
- `Tone` and `Sharpness`, in `spark_glass::tone`.
- `Spring` and `Sprung`, on every platform: motion that keeps its speed when the target
  changes.
- Feature `desktop`, Windows only: `DesktopFeed` follows the part of a screen behind a
  window and reports visible changes; `exclude_window` keeps the window from seeing itself.

## For hosts that fill `GlassParams` themselves

`GlassParams` gains `tone` and `softness`, and `detail` is now the share of the backdrop
itself. Take all three from `Glass::params`.

## Limits

- An app that uses `desktop` reads the screen while its feed is open. Say so to the people
  who use it.
- A window left out with `exclude_window` stays in ordinary screenshots, but recorders that
  use Desktop Duplication do not see it.
- The feed needs its region on one unrotated screen.
- The Mac's glass loses its rim light in an unfocused window. That is not modelled.

## Verified

- CI on Linux and Windows, including the Direct3D 11 renderer compared with the wgpu one,
  and macOS.
- `DesktopFeed` read the desktop of GitHub's Windows machine. HDR, several screens and
  processor use on a real PC are not checked yet.
