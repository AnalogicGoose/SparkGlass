# SparkGlass 0.7.0

Glass in a window that is not the active one now looks as it does on the Mac.

## New

- **`Look::inactive`.** Set it when your window is not the active one, and draw with
  `Glass::paint_look` or take the material from `Glass::params`. The light, the shadow and the
  shading go, the detail behind the glass gets softer, and the edge becomes a thin dark outline.
  macOS switches at once, so there is nothing to animate.
- **Measured against `NSGlassEffectView`** in an unfocused window on macOS 27.3.1, at five
  positions of the Liquid Glass slider in light and dark, and with increased contrast. The mean
  difference is 0.3 to 1.3 levels of 255 on seven of the eight surfaces, and 1.5 to 2.2 on a
  round clear button.
- `Look` implements `Default`.

Glass in an active window does not change. An app that never sets `inactive` looks as it did with
0.6.0.

## For hosts that build these types field by field

`Look` and `GlassParams` each gain a public `inactive: bool`, which stops such code from
compiling. Add the field, or end the literal with `..Default::default()`. A host with its own copy
of `glass.frag` also needs the new `u_inactive` uniform, which follows `u_detail`.

## Limits

- `D3d11Glass` always draws the glass of an active window. That includes Glint.
- Sidebars have no inactive look yet, because Apple's has not been measured.
- A small round clear button takes in more of a bright backdrop next to it than Apple's does.
- The outline is up to about 7 levels off over broad black and white stripes.

## Verified

- CI on Linux, Windows and macOS.
- Not checked yet: an app on a real Windows or Linux PC with its window inactive.
