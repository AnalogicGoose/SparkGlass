use spark_glass::{Glass, GlassRenderer, MorphPart, MorphShape, glam::vec2, wgpu::*};
use std::sync::Arc;

fn main() {
    let instance = Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    eprintln!("{:?}", adapter.get_info().backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let (device, queue) = (Arc::new(device), Arc::new(queue));
    let format = TextureFormat::Rgba8Unorm;
    let depth = TextureFormat::Depth32Float;
    let mut renderer = GlassRenderer::new(device.clone(), queue.clone(), format, depth);
    let size = Extent3d {
        width: 512,
        height: 256,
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
    let mut pixels = Vec::new();
    for y in 0..256 {
        for x in 0..512 {
            pixels.extend_from_slice(&[
                (x / 2) as u8,
                y as u8,
                if x % 32 < 16 { 170 } else { 90 },
                255,
            ]);
        }
    }
    let layout = TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(2048),
        rows_per_image: None,
    };
    queue.write_texture(frame.as_image_copy(), &pixels, layout, size);
    let mut encoder = device.create_command_encoder(&Default::default());
    let morph_a = MorphPart::pill(vec2(390., 230.), vec2(90., 36.));
    let morph_b = MorphPart::circle(vec2(465., 230.), 18.).with_melt(32.);
    let morph = MorphShape::from_parts(&[morph_a, morph_b], 1.);
    let layers = [
        Glass::Sidebar.paint([0., 0., 150., 256.], 1., true, 0.5, [0.1; 3]),
        Glass::Card.paint([190., 30., 280., 160.], 1., true, 0.5, [0.1; 3]),
        Glass::PlayerPill.paint([90., 155., 340., 68.], 1., false, 0.75, [0.1; 3]),
        Glass::Control.paint_morph(&morph, [0., 0., 512., 256.], false, 0.5),
    ];
    renderer.begin_frame(size.width, size.height, layers.len());
    for (i, layer) in layers.iter().enumerate() {
        let prepared = renderer
            .prepare(&mut encoder, &frame, &[layer], layers[i + 1..].iter())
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
    let output = device.create_buffer(&BufferDescriptor {
        label: None,
        size: pixels.len() as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        frame.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &output,
            layout,
        },
        size,
    );
    queue.submit([encoder.finish()]);
    output.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    instance.poll_all(true);
    let data = output.slice(..).get_mapped_range().unwrap();
    let bridge = vec2(441., 230.);
    assert!(
        morph_a.distance(bridge) > 0.
            && morph_b.distance(bridge) > 0.
            && morph.distance(bridge) < -1.,
        "bridge point should lie strictly inside the smooth-union neck"
    );
    for (x, y) in [(70, 100), (280, 90), (260, 190), (441, 230)] {
        let i = (y * 512 + x) * 4;
        assert_ne!(&data[i..i + 3], &pixels[i..i + 3]);
    }
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n512 256\n255\n".to_vec();
        for p in data.chunks_exact(4) {
            ppm.extend_from_slice(&p[..3]);
        }
        std::fs::write(path, ppm).unwrap();
    }
}
