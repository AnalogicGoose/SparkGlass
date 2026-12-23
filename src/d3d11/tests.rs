//! Direct3D 11 renderer tests on Windows' software device (WARP).
//! Two tests compare the output with the wgpu renderer.

use glam::vec2;
use windows::Win32::Foundation::{HMODULE, POINT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

use super::*;
#[cfg(feature = "gpu")]
use crate::{GlassParams, GlassPreset, PaintGlass};

/// The canvas, and the backdrop image around it.
const W: u32 = 760;
const H: u32 = 460;
const B: u32 = 48;
const IW: u32 = W + 2 * B;
const IH: u32 = H + 2 * B;

const LIGHT: GlassTone = GlassTone {
    dark: false,
    tint: 1.0,
};
const DARK: GlassTone = GlassTone {
    dark: true,
    tint: 1.0,
};

type Pixels = Vec<[u8; 4]>;

fn warp() -> ID3D11Device {
    let mut device = None;
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
        .unwrap();
    }
    device.unwrap()
}

fn read_back(device: &ID3D11Device, out: &ID3D11Texture2D) -> Vec<[u8; 4]> {
    unsafe {
        let context = device.GetImmediateContext().unwrap();
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        out.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut staging = None;
        device
            .CreateTexture2D(&desc, None, Some(&mut staging))
            .unwrap();
        let staging = staging.unwrap();
        context.CopyResource(&staging, out);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))
            .unwrap();
        let mut pixels = Vec::with_capacity((W * H) as usize);
        for y in 0..H as usize {
            let row = (map.pData as *const u8).add(y * map.RowPitch as usize) as *const [u8; 4];
            pixels.extend_from_slice(std::slice::from_raw_parts(row, W as usize));
        }
        context.Unmap(&staging, 0);
        pixels
    }
}

fn plain(grey: u8) -> Pixels {
    vec![[grey, grey, grey, 255]; (IW * IH) as usize]
}

fn target(device: &ID3D11Device) -> ID3D11Texture2D {
    let mut texture = None;
    let desc = D3D11_TEXTURE2D_DESC {
        Width: W,
        Height: H,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
        ..Default::default()
    };
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture)) }.unwrap();
    texture.unwrap()
}

/// Glass ready to draw over `backdrop`.
fn glass(device: &ID3D11Device, backdrop: &[[u8; 4]], tone: GlassTone) -> D3d11Glass {
    let mut glass = D3d11Glass::new(device, tone).unwrap();
    let covered = [0.0, 0.0, IW as f32, IH as f32];
    glass.prepare(W, H, 1.0, covered).unwrap();
    unsafe {
        let context = device.GetImmediateContext().unwrap();
        let (to, from) = (glass.backdrop().unwrap(), backdrop.as_ptr() as _);
        context.UpdateSubresource(to, 0, None, from, IW * 4, 0);
    }
    glass.blur();
    glass
}

/// Renders `shape` over a backdrop; returns premultiplied BGRA.
fn render(shape: &MorphShape, backdrop: &[[u8; 4]], tone: GlassTone) -> Pixels {
    let device = warp();
    let out = target(&device);
    let glass = glass(&device, backdrop, tone);
    glass.draw(shape, &out, POINT::default()).unwrap();
    read_back(&device, &out)
}

fn bar() -> MorphShape {
    MorphShape::pill(vec2(255.0, 65.0), vec2(430.0, 50.0), 1.0)
}

fn panel() -> MorphShape {
    MorphShape::panel(vec2(376.0, 190.0), vec2(672.0, 300.0), 22.0, 1.0)
}

#[test]
fn the_shader_draws_the_outline_rust_computes() {
    let melting = (0..4).fold(bar(), |shape, i| {
        let gap = [-20.0, 8.0, 60.0, 120.0][i];
        shape.with_circle(vec2(495.0 + gap, 65.0), 25.0, 40.0)
    });
    let toolbar = MorphShape::pill(vec2(200.0, 120.0), vec2(180.0, 50.0), 1.0).with_pill(
        vec2(400.0, 120.0),
        vec2(180.0, 50.0),
        40.0,
    );
    let popover = MorphShape::circle(vec2(160.0, 120.0), 30.0, 1.0).with_panel(
        vec2(300.0, 200.0),
        vec2(240.0, 160.0),
        22.0,
        40.0,
    );
    let growing = MorphShape::growing(vec2(255.0, 72.0), vec2(430.0, 64.0), 50.0, 22.0, 1.0);
    for (name, shape) in [
        ("bar", bar()),
        ("melting", melting),
        ("toolbar", toolbar),
        ("popover", popover),
        ("growing", growing),
        ("panel", panel()),
    ] {
        let pixels = render(&shape, &plain(0), LIGHT);
        for y in 0..H {
            for x in 0..W {
                // Black outside, light grey inside. The material moves the edge
                // itself by up to a third of a pixel.
                let d = shape.distance(vec2(x as f32 + 0.5, y as f32 + 0.5));
                let got = pixels[(y * W + x) as usize][1];
                if d > 1.0 {
                    assert_eq!(got, 0, "{name} at {x},{y}: {d} px outside");
                } else if d < -1.0 {
                    assert!(got > 100, "{name} at {x},{y}: {got} {d} px inside");
                }
            }
        }
    }
}

#[test]
fn the_shadow_ends_within_its_reach() {
    let shape = bar();
    let pixels = render(&shape, &plain(255), LIGHT);
    let mut darkest = 0;
    for y in 0..H {
        for x in 0..W {
            let d = shape.distance(vec2(x as f32 + 0.5, y as f32 + 0.5));
            let alpha = pixels[(y * W + x) as usize][3];
            if d > 40.0 {
                assert_eq!(alpha, 0, "{d} px away at {x},{y}");
            } else if d > 5.0 {
                // Nearer lies the ring around the glass, which is opaque.
                darkest = darkest.max(alpha);
            }
        }
    }
    assert!((1..200).contains(&darkest), "{darkest}");
}

#[test]
fn text_stays_readable_on_any_backdrop() {
    let middle = (200 * W + 380) as usize;
    for grey in (0..=255).step_by(51) {
        let backdrop = plain(grey as u8);
        let light = render(&panel(), &backdrop, LIGHT)[middle][1];
        assert!(light >= 128, "light glass over {grey}: {light}");
        let dark = render(&panel(), &backdrop, DARK)[middle][1];
        assert!(dark <= 155, "dark glass over {grey}: {dark}");
    }
}

#[test]
fn nothing_is_drawn_after_release() {
    let device = warp();
    let mut glass = glass(&device, &plain(90), LIGHT);
    let out = target(&device);
    glass.release();
    assert!(glass.backdrop().is_none());
    assert!(glass.draw(&bar(), &out, POINT::default()).is_err());
    assert!(glass.stack(&panel(), |_, _| Ok(())).is_err());
}

/// Renders glass on the panel, as a canvas with nothing else on it.
#[cfg(feature = "gpu")]
fn render_stacked(popup: &MorphShape, backdrop: &[[u8; 4]], tone: GlassTone) -> Pixels {
    let device = warp();
    let out = target(&device);
    let mut glass = glass(&device, backdrop, tone);
    // Neither is in the wgpu renderer.
    (glass.stacked_tint, glass.stacked_veil) = (0.0, 0.0);
    glass.stack(&panel(), |_, _| Ok(())).unwrap();
    let whole = ([0.0; 2], [W as f32, H as f32]);
    glass
        .draw_stacked(popup, &out, POINT::default(), whole.0, whole.1)
        .unwrap();
    read_back(&device, &out)
}

/// Something to bend: colours, hard edges and fine lines.
#[cfg(feature = "gpu")]
fn busy() -> Pixels {
    let mut pixels = Vec::new();
    for y in 0..IH {
        for x in 0..IW {
            let (fx, fy) = (x as f32, y as f32);
            let wave = |a: f32, b: f32| 127.0 + 120.0 * (fx / a + fy / b).sin();
            let mut c = [wave(61.0, 90.0), wave(-83.0, 47.0), wave(150.0, -70.0)];
            if (x / 34 + y / 22) % 5 == 0 {
                c = [255.0 - c[0], 230.0, 20.0];
            }
            if x % 40 < 2 || y % 17 == 0 {
                c = [12.0; 3];
            }
            pixels.push([c[0] as u8, c[1] as u8, c[2] as u8, 255]);
        }
    }
    pixels
}

/// The wgpu renderer: draws surfaces over a backdrop and returns BGRA.
#[cfg(feature = "gpu")]
fn wgpu_glass(surfaces: &[PaintGlass], backdrop: &[[u8; 4]]) -> Pixels {
    use crate::{GlassRenderer, wgpu::*};
    use std::sync::Arc;

    let instance = Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let (format, depth) = (TextureFormat::Bgra8Unorm, TextureFormat::Depth32Float);
    let mut renderer = GlassRenderer::new(device.clone(), queue.clone(), format, depth);
    let size = Extent3d {
        width: IW,
        height: IH,
        depth_or_array_layers: 1,
    };
    let texture = |format, usage| {
        device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage: usage | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let layout = |bytes_per_row| TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(bytes_per_row),
        rows_per_image: None,
    };
    let frame = texture(format, TextureUsages::COPY_SRC | TextureUsages::COPY_DST);
    let view = frame.create_view(&Default::default());
    let z = texture(depth, TextureUsages::empty()).create_view(&Default::default());
    let pixels = backdrop.as_flattened();
    queue.write_texture(frame.as_image_copy(), pixels, layout(IW * 4), size);

    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.begin_frame(IW, IH, surfaces.len());
    for (i, surface) in surfaces.iter().enumerate() {
        let prepared = renderer
            .prepare(&mut encoder, &frame, &[surface], surfaces[i + 1..].iter())
            .unwrap();
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &z,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.),
                    store: StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        renderer.paint(&mut pass, &prepared);
    }
    renderer.end_frame();

    let row = (IW * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let output = device.create_buffer(&BufferDescriptor {
        label: None,
        size: (row * IH) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let to = TexelCopyBufferInfo {
        buffer: &output,
        layout: layout(row),
    };
    encoder.copy_texture_to_buffer(frame.as_image_copy(), to, size);
    queue.submit([encoder.finish()]);
    output.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    instance.poll_all(true);
    let data = output.slice(..).get_mapped_range().unwrap();
    data.chunks_exact(row as usize)
        .flat_map(|row| row[..IW as usize * 4].chunks_exact(4))
        .map(|pixel| pixel.try_into().unwrap())
        .collect()
}

#[cfg(feature = "gpu")]
const TONES: [(bool, f32); 4] = [(false, 1.0), (true, 1.0), (false, 0.0), (false, 0.5)];

/// The surface the wgpu renderer draws for the same outline and glass. Its own
/// `Glass::paint` also grades the glass by its slider, which `D3d11Glass` has no
/// part in.
#[cfg(feature = "gpu")]
fn surface(preset: GlassPreset, shape: &MorphShape, tone: GlassTone) -> PaintGlass {
    let bounds = shape.bounds();
    let size = vec2(bounds[2].max(1.0), bounds[3].max(1.0));
    let built = preset.build_surface(0, size / 2.0, size, tone.dark, tone.tint, 1.0);
    let mut shifted = *shape;
    for part in shifted.parts_mut() {
        part.center += vec2(B as f32, B as f32);
    }
    PaintGlass::from_morph(
        &shifted,
        [0.0, 0.0, IW as f32, IH as f32],
        GlassParams {
            smoothing: built.geometry.smoothing(),
            refraction: built.optics.refraction_strength,
            depth: built.optics.depth,
            dispersion: built.optics.dispersion,
            frost: built.material.frost_radius,
            light_intensity: built.lighting.intensity,
            light_angle: built.lighting.angle_degrees,
            splay: built.lighting.splay,
            dark_tint: built.material.dark_tint,
            tint: built.material.tint_opacity,
            shadow: built.lighting.shadow_strength,
            saturation: built.material.saturation,
            brightness: built.material.brightness,
            contrast: built.material.contrast,
            clear_dimming: built.material.clear_dimming,
            adaptive_response: built.material.adaptive_response,
            ambient_reflection: built.material.ambient_reflection,
            interaction: 0.0,
            detail: 1.0,
            sidebar_page: None,
            opacity: 1.0,
        },
    )
}

/// The largest difference in any channel, and the mean, over `ours` where
/// `counts` says so. What is not opaque is laid over the backdrop first.
#[cfg(feature = "gpu")]
fn difference(
    ours: &[[u8; 4]],
    theirs: &[[u8; 4]],
    backdrop: &[[u8; 4]],
    counts: impl Fn(u32, u32, u8) -> bool,
) -> (i32, f64) {
    let (mut worst, mut sum, mut n) = (0, 0.0, 0.0);
    for y in 0..H {
        for x in 0..W {
            let o = ours[(y * W + x) as usize];
            let i = ((y + B) * IW + x + B) as usize;
            if !counts(x, y, o[3]) {
                continue;
            }
            for channel in 0..3 {
                let under = backdrop[i][channel] as f32 * (255 - o[3]) as f32 / 255.0;
                let mine = (o[channel] as f32 + under).round() as i32;
                let off = (mine - theirs[i][channel] as i32).abs();
                worst = worst.max(off);
                sum += off as f64;
                n += 1.0;
            }
        }
    }
    assert!(n > 5000.0, "compared only {n} values");
    (worst, sum / n)
}

#[cfg(feature = "gpu")]
#[test]
fn it_is_the_same_glass_as_the_wgpu_renderers() {
    let backdrop = busy();
    let circle = MorphShape::pill(vec2(505.0, 65.0), vec2(50.0, 50.0), 1.0);
    let melting = bar().with_circle(vec2(503.0, 65.0), 25.0, 40.0);
    let toolbar = MorphShape::pill(vec2(200.0, 120.0), vec2(180.0, 50.0), 1.0).with_pill(
        vec2(400.0, 120.0),
        vec2(180.0, 50.0),
        40.0,
    );
    for (name, shape, preset) in [
        ("bar", bar(), GlassPreset::SearchPill),
        ("circle", circle, GlassPreset::Circle),
        ("panel", panel(), GlassPreset::Card),
        ("melting", melting, GlassPreset::SearchPill),
        ("toolbar", toolbar, GlassPreset::SearchPill),
    ] {
        for (dark, tint) in TONES {
            let tone = GlassTone { dark, tint };
            let theirs = wgpu_glass(&[surface(preset, &shape, tone)], &backdrop);
            let ours = render(&shape, &backdrop, tone);
            // Further out the shadows differ: D3D11's ends at its reach.
            let near = |x: u32, y: u32, _| shape.distance(vec2(x as f32, y as f32)) < 5.0;
            let (worst, mean) = difference(&ours, &theirs, &backdrop, near);
            println!("{name}, {tone:?}: at most {worst}, {mean:.3} on average");
            assert!(
                worst <= 3 && mean < 0.3,
                "{name}, {tone:?}: {worst}, {mean}"
            );
        }
    }
}

#[cfg(feature = "gpu")]
#[test]
fn glass_on_glass_is_the_same_as_the_wgpu_renderers() {
    let backdrop = busy();
    let popup = MorphShape::pill(vec2(351.0, 197.0), vec2(102.0, 34.0), 1.0);
    for (dark, tint) in TONES {
        let tone = GlassTone { dark, tint };
        let below = surface(GlassPreset::Card, &panel(), tone);
        let above = surface(GlassPreset::SearchPill, &popup, tone);
        let theirs = wgpu_glass(&[below, above], &backdrop);
        let ours = render_stacked(&popup, &backdrop, tone);
        let inside = |x, y, alpha| {
            alpha == 255 && popup.distance(vec2(x as f32 + 0.5, y as f32 + 0.5)) < -1.0
        };
        let (worst, mean) = difference(&ours, &theirs, &backdrop, inside);
        println!("{tone:?}: at most {worst}, {mean:.3} on average");
        assert!(worst <= 4 && mean < 0.6, "{tone:?}: {worst}, {mean}");
    }
}
