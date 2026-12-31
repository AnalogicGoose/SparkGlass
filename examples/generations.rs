//! The glass of iOS 27 beside the two settings of iOS 26, in light and dark, over the same backdrop.
//!
//! `cargo run --example generations -- out.ppm [backdrop.ppm]`. A backdrop of one's own is a binary
//! PPM of 2400 by 1040 pixels.
use spark_glass::{Generation, Glass, GlassRenderer, Look, PaintGlass, wgpu::*};
use std::sync::Arc;

const SCALE: f32 = 2.;
const CELL: [u32; 2] = [400, 260]; // points
const SIDEBAR: f32 = 160.;
const SIZE: [u32; 2] = [CELL[0] * 3 * 2, CELL[1] * 2 * 2]; // pixels

/// Coloured bands with hard edges, so the bend, the blur and the tone all show.
fn bands() -> Vec<u8> {
    let colours = [
        [18, 70, 160],
        [40, 170, 190],
        [240, 236, 224],
        [245, 150, 40],
        [180, 40, 70],
        [24, 26, 34],
    ];
    let cell = [CELL[0] as f32 * SCALE, CELL[1] as f32 * SCALE];
    let mut pixels = Vec::new();
    for y in 0..SIZE[1] {
        for x in 0..SIZE[0] {
            let (x, y) = (x as f32 % cell[0], y as f32 % cell[1]);
            let at = (x + 0.6 * y + 40. * (y / 60.).sin()) / 90.;
            pixels.extend(colours[at as usize % colours.len()]);
            pixels.push(255);
        }
    }
    pixels
}

fn read_ppm(path: &std::ffi::OsStr) -> Vec<u8> {
    let file = std::fs::read(path).unwrap();
    let header = format!("P6\n{} {}\n255\n", SIZE[0], SIZE[1]);
    let body = file
        .strip_prefix(header.as_bytes())
        .unwrap_or_else(|| panic!("a backdrop starts with {header:?}"));
    let rgba = |p: &[u8]| [p[0], p[1], p[2], 255];
    body.chunks_exact(3).flat_map(rgba).collect()
}

fn surfaces() -> Vec<PaintGlass> {
    let mut surfaces = Vec::new();
    for (row, dark) in [false, true].into_iter().enumerate() {
        for (column, generation) in Generation::ALL.into_iter().enumerate() {
            let look = Look {
                dark,
                slider: 0.5,
                generation,
                ..Default::default()
            };
            let left = column as f32 * CELL[0] as f32 + SIDEBAR;
            let top = row as f32 * CELL[1] as f32;
            for (glass, [x, y, w, h]) in [
                (Glass::Sidebar, [-SIDEBAR, 0., SIDEBAR, 260.]),
                (Glass::Card, [20., 20., 200., 120.]),
                (Glass::PlayerPill, [20., 156., 200., 40.]),
                (Glass::Control, [20., 208., 40., 40.]),
                (Glass::ClearCapsule, [72., 208., 148., 40.]),
            ] {
                surfaces.push(glass.paint_look([left + x, top + y, w, h], SCALE, &look, [0.1; 3]));
            }
        }
    }
    surfaces
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let (out, backdrop) = (args.next(), args.next());
    let pixels = backdrop.map_or_else(bands, |path| read_ppm(&path));

    let instance = Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let (format, depth) = (TextureFormat::Rgba8Unorm, TextureFormat::Depth32Float);
    let mut renderer = GlassRenderer::new(device.clone(), queue.clone(), format, depth);
    let size = Extent3d {
        width: SIZE[0],
        height: SIZE[1],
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
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let frame = texture(
        format,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::COPY_DST,
    );
    let view = frame.create_view(&Default::default());
    let z = texture(depth, TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
    let row = SIZE[0] * 4;
    let layout = |bytes_per_row| TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(bytes_per_row),
        rows_per_image: None,
    };
    queue.write_texture(frame.as_image_copy(), &pixels, layout(row), size);

    let layers = surfaces();
    let mut encoder = device.create_command_encoder(&Default::default());
    renderer.begin_frame(size.width, size.height, layers.len());
    for (at, layer) in layers.iter().enumerate() {
        let prepared = renderer
            .prepare(&mut encoder, &frame, &[layer], layers[at + 1..].iter())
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

    let padded = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let output = device.create_buffer(&BufferDescriptor {
        label: None,
        size: (padded * size.height) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        frame.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &output,
            layout: layout(padded),
        },
        size,
    );
    queue.submit([encoder.finish()]);
    output.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    instance.poll_all(true);
    let data = output.slice(..).get_mapped_range().unwrap();
    let luma = |x: f32, y: f32| {
        let at = (y * SCALE) as usize * padded as usize + (x * SCALE) as usize * 4;
        0.2126 * data[at] as f32 + 0.7152 * data[at + 1] as f32 + 0.0722 * data[at + 2] as f32
    };

    // Only the light of iOS 26 comes from a corner: it falls on the top left of a round control and
    // not on its top right, 45 degrees round.
    for column in 0..3 {
        let centre = [column as f32 * CELL[0] as f32 + SIDEBAR + 40., 228.];
        let brightest = |side: f32| {
            (170..=200)
                .map(|r| r as f32 * 0.1 * std::f32::consts::FRAC_1_SQRT_2)
                .map(|r| luma(centre[0] + side * r, centre[1] - r))
                .fold(0., f32::max)
        };
        let inside = |side: f32| luma(centre[0] + side * 9., centre[1] - 9.);
        let lit = |side| brightest(side) - inside(side);
        eprintln!("{:?}: {} {}", Generation::ALL[column], lit(-1.), lit(1.));
    }

    if let Some(path) = out {
        let mut ppm = format!("P6\n{} {}\n255\n", SIZE[0], SIZE[1]).into_bytes();
        for line in data.chunks_exact(padded as usize) {
            for pixel in line[..row as usize].chunks_exact(4) {
                ppm.extend(&pixel[..3]);
            }
        }
        std::fs::write(path, ppm).unwrap();
    }
}
