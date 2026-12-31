//! Host-owned wgpu rendering with Vulkan GLSL shaders.
use crate::{GLASS_MARGIN, GlassParams, PaintGlass};
use std::collections::HashMap;
use std::sync::Arc;

const GLASS_FRAG: &str = include_str!("glass.frag");
const BLUR_FRAG: &str = include_str!("blur.frag");
const MASK_FRAG: &str = include_str!("glass_mask.frag");
const SIDEBAR_FRAG: &str = include_str!("sidebar.frag");

/// The sidebar's glow is a 60-point blur, drawn this many times smaller than the frame.
const GLOW_SHRINK: u32 = 8;
const GLOW_SIGMA: f32 = 60.;
/// The sidebar's own blur in points: what its `frost` is a multiple of, by the display's scale.
const SIDEBAR_BLUR: f32 = 14.5;

/// Uniform slots are this far apart, the alignment every backend accepts for a buffer offset.
const SLOT: u64 = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Float,
    Vec2,
    Vec4,
}

struct UniformLayout {
    fields: HashMap<String, (u32, Kind)>,
    size: u32,
}

impl UniformLayout {
    /// std140 offsets for the declarations, in order.
    fn new(decls: &[(Kind, String)]) -> Self {
        let mut offset = 0u32;
        let mut fields = HashMap::new();
        for (kind, name) in decls {
            let (align, size) = match kind {
                Kind::Float => (4, 4),
                Kind::Vec2 => (8, 8),
                Kind::Vec4 => (16, 16),
            };
            offset = offset.next_multiple_of(align);
            fields.insert(name.clone(), (offset, *kind));
            offset += size;
        }
        Self {
            fields,
            size: offset.next_multiple_of(16).max(16),
        }
    }
}

struct Uniforms<'a> {
    layout: &'a UniformLayout,
    bytes: Vec<u8>,
}

impl<'a> Uniforms<'a> {
    fn new(layout: &'a UniformLayout) -> Self {
        Self {
            layout,
            bytes: vec![0; layout.size as usize],
        }
    }

    fn set(&mut self, name: &str, values: &[f32]) -> &mut Self {
        if let Some((offset, kind)) = self.layout.fields.get(name) {
            let count = match kind {
                Kind::Float => 1,
                Kind::Vec2 => 2,
                Kind::Vec4 => 4,
            };
            debug_assert_eq!(values.len(), count, "uniform {name}");
            for (index, value) in values.iter().take(count).enumerate() {
                let at = *offset as usize + index * 4;
                self.bytes[at..at + 4].copy_from_slice(&value.to_ne_bytes());
            }
        }
        self
    }
}

/// One SparkGlass shader, restated for wgpu.
struct Translated {
    vertex: String,
    fragment: String,
    layout: UniformLayout,
    texture_count: usize,
}

/// Share the fragment's std140 block with the vertex stage and CPU uniform writer.
fn translate(source: &str) -> Translated {
    let fragment = source.replace("\r\n", "\n");
    let (header, _) = fragment.split_once("};").expect("Params block");
    let block = format!("{} }};\n", header.strip_prefix("#version 450\n").unwrap());
    let decls: Vec<_> = header
        .split_once("uniform Params {")
        .unwrap()
        .1
        .split_terminator(';')
        .filter_map(|line| {
            let (ty, name) = line.trim().split_once(' ')?;
            let kind = match ty {
                "float" => Kind::Float,
                "vec2" => Kind::Vec2,
                "vec4" => Kind::Vec4,
                _ => panic!("Unsupported uniform {ty}"),
            };
            Some((kind, name.to_owned()))
        })
        .collect();
    let layout = UniformLayout::new(&decls);
    let texture_count = source.matches("uniform texture2D ").count();
    let vertex = format!(
        "#version 450\n{block}\
         layout(location = 0) out vec2 v_px;\n\
         layout(location = 1) out vec2 v_uv;\n\
         void main() {{\n\
         \x20   vec2 a_uv = vec2(float(gl_VertexIndex & 1), float((gl_VertexIndex >> 1) & 1));\n\
         \x20   vec2 pos = u_rect.xy + a_uv * u_rect.zw;\n\
         \x20   v_px = pos;\n\
         \x20   v_uv = a_uv;\n\
         \x20   vec2 ndc = (pos / u_ndc_size) * 2.0 - 1.0;\n\
         \x20   ndc.y = -ndc.y;\n\
         \x20   gl_Position = vec4(ndc, 0.0, 1.0);\n\
         }}\n"
    );

    Translated {
        vertex,
        fragment,
        layout,
        texture_count,
    }
}

struct Program {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    layout: UniformLayout,
    texture_count: usize,
}

impl Program {
    fn new(
        device: &wgpu::Device,
        name: &str,
        source: &str,
        format: wgpu::TextureFormat,
        blend: Option<wgpu::BlendState>,
        depth: Option<wgpu::TextureFormat>,
    ) -> Self {
        let translated = translate(source);
        let vertex = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::ShaderSource::Glsl {
                shader: translated.vertex.into(),
                stage: wgpu::naga::ShaderStage::Vertex,
                defines: &[],
            },
        });
        let fragment = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::ShaderSource::Glsl {
                shader: translated.fragment.into(),
                stage: wgpu::naga::ShaderStage::Fragment,
                defines: &[],
            },
        });
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        for index in 0..translated.texture_count {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: index as u32 + 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
        }
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: translated.texture_count as u32 + 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(name),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(name),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vertex,
                entry_point: Some("main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fragment,
                entry_point: Some("main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            // Drawn inside the main pass it must match that pass; it ignores the depth itself.
            depth_stencil: depth.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            bind_group_layout,
            layout: translated.layout,
            texture_count: translated.texture_count,
        }
    }
}

struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl Target {
    fn new(device: &wgpu::Device, name: &str, format: wgpu::TextureFormat, w: u32, h: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(name),
            size: wgpu::Extent3d {
                width: w.max(1),
                height: h.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        Self { texture, view }
    }

    fn size(&self) -> (f32, f32) {
        (self.texture.width() as f32, self.texture.height() as f32)
    }
}

/// Part of the frame, in its own pixels: x0, y0, x1, y1.
///
/// Every pass is limited to what its glass can show. Without that a small round button cost as
/// much as a glass the size of the window, and a page of shelves has a pair of them on each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Region([f32; 4]);

impl Region {
    fn around(shape: &[f32; 4]) -> Self {
        let (x, y) = (shape[0], shape[1]);
        Self([x, y, x + shape[2], y + shape[3]])
    }

    fn grown(self, by_x: f32, by_y: f32) -> Self {
        let [x0, y0, x1, y1] = self.0;
        Self([x0 - by_x, y0 - by_y, x1 + by_x, y1 + by_y])
    }

    fn within(self, width: f32, height: f32) -> Self {
        self.and(Self([0., 0., width, height]))
    }

    fn and(self, other: Self) -> Self {
        let ([a0, b0, a1, b1], [c0, d0, c1, d1]) = (self.0, other.0);
        Self([a0.max(c0), b0.max(d0), a1.min(c1), b1.min(d1)])
    }

    fn is_empty(self) -> bool {
        self.0[2] <= self.0[0] || self.0[3] <= self.0[1]
    }

    /// The whole pixels it touches on a target drawn `shrink` times smaller than the frame.
    fn scissor(self, shrink: f32, target: (f32, f32)) -> (u32, u32, u32, u32) {
        let [x0, y0, x1, y1] = self.0.map(|edge| edge / shrink);
        let x0 = x0.floor().clamp(0., target.0);
        let y0 = y0.floor().clamp(0., target.1);
        let x1 = x1.ceil().clamp(x0, target.0);
        let y1 = y1.ceil().clamp(y0, target.1);
        (x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32)
    }
}

/// How far outside its own shape a glass reads the frame: the lens, the rim's reflection and the
/// taps of its frost.
const READS_BEYOND: f32 = GLASS_MARGIN;

struct Targets {
    width: u32,
    height: u32,
    scene: Target,
    blur: Target,
    blur_tmp: Target,
    /// The backdrop as softly as a panel shows its detail.
    soft: Target,
    glow: Target,
    glow_tmp: Target,
    /// Stands for a stack mask with no glass in it.
    no_mask: Target,
    /// Made the first time one glass lies near another.
    mask: Option<MaskTargets>,
}

struct MaskTargets {
    mask: Target,
    blur: Target,
    blur_tmp: Target,
}

impl Targets {
    fn new(d: &wgpu::Device, f: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        let (hw, hh) = (width / 2, height / 2);
        let (gw, gh) = (width / GLOW_SHRINK, height / GLOW_SHRINK);
        Self {
            width,
            height,
            scene: Target::new(d, "glass_scene", f, width, height),
            blur: Target::new(d, "glass_blur", f, hw, hh),
            blur_tmp: Target::new(d, "glass_blur_tmp", f, hw, hh),
            soft: Target::new(d, "glass_soft", f, hw, hh),
            glow: Target::new(d, "glass_glow", f, gw, gh),
            glow_tmp: Target::new(d, "glass_glow_tmp", f, gw, gh),
            // A new texture is zeroed, which is an empty mask.
            no_mask: Target::new(d, "glass_no_mask", f, 1, 1),
            mask: None,
        }
    }

    fn mask(&mut self, d: &wgpu::Device, f: wgpu::TextureFormat) -> &MaskTargets {
        let (w, h) = (self.width, self.height);
        self.mask.get_or_insert_with(|| MaskTargets {
            mask: Target::new(d, "glass_mask", f, w, h),
            blur: Target::new(d, "glass_mask_blur", f, w / 2, h / 2),
            blur_tmp: Target::new(d, "glass_mask_blur_tmp", f, w / 2, h / 2),
        })
    }
}

type Scissor = (u32, u32, u32, u32);

/// One quad of a pass.
struct Draw {
    bind_group: wgpu::BindGroup,
    scissors: Vec<Scissor>,
}

/// Glasses whose backdrop is ready, for the main pass to draw as it resumes.
pub struct Prepared {
    sidebar: bool,
    draws: Vec<Draw>,
}

/// What a glass covers and reads of the frame.
#[derive(Clone, Copy)]
struct Reach {
    painted: Region,
    region: Region,
}

pub struct GlassRenderer {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    format: wgpu::TextureFormat,
    sampler: wgpu::Sampler,
    glass: Program,
    blur: Program,
    mask: Program,
    sidebar: Program,
    uniforms: wgpu::Buffer,
    slots: u64,
    /// This frame's uniforms, sent in one piece before the frame is submitted.
    staged: Vec<u8>,
    targets: Option<Targets>,
    /// Where this frame's glasses are in the stack mask so far, which is where it is not empty.
    drawn: Vec<Region>,
}

/// Every glass of one group goes through the blur together, so they must want the same one.
fn alike(a: &PaintGlass, b: &PaintGlass) -> bool {
    a.params.frost == b.params.frost
        && a.params.softness == b.params.softness
        && a.params.sidebar_page.is_some() == b.params.sidebar_page.is_some()
}

/// Whether a glass shows detail softer than the shader makes it by itself.
fn shows_soft(params: &GlassParams) -> bool {
    params.softness > 0. && params.detail > 0.
}

/// Where the glasses of a group, and what each reads, need the soft copy of the backdrop. Alike
/// glasses share their blurs, but a large one shows no detail while a small one beside it does.
fn soft_regions(shown: &[(&PaintGlass, Reach)]) -> Vec<Region> {
    shown
        .iter()
        .filter(|(glass, _)| shows_soft(&glass.params))
        .map(|(_, reach)| reach.region)
        .collect()
}

/// How far from a glass its blur takes in the frame.
fn blur_reach(frost: f32) -> f32 {
    (3. * frost * 0.5 + 4.) * 2.
}

impl GlassRenderer {
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        format: wgpu::TextureFormat,
        depth: wgpu::TextureFormat,
    ) -> Self {
        let over = Some(wgpu::BlendState::ALPHA_BLENDING);
        let depth = Some(depth);
        let glass = Program::new(&device, "spark_glass", GLASS_FRAG, format, over, depth);
        let blur = Program::new(&device, "spark_glass_blur", BLUR_FRAG, format, None, None);
        let mask = Program::new(&device, "spark_glass_mask", MASK_FRAG, format, None, None);
        let sidebar = Program::new(&device, "goosic_sidebar", SIDEBAR_FRAG, format, over, depth);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("spark_glass"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let slots = 64;
        let uniforms = Self::uniform_buffer(&device, slots);
        Self {
            device,
            queue,
            format,
            sampler,
            glass,
            blur,
            mask,
            sidebar,
            uniforms,
            slots,
            staged: Vec::new(),
            targets: None,
            drawn: Vec::new(),
        }
    }

    fn uniform_buffer(device: &wgpu::Device, slots: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spark_glass_uniforms"),
            size: slots * SLOT,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Prepares for a frame with `glass_count` surfaces.
    pub fn begin_frame(&mut self, width: u32, height: u32, glass_count: usize) {
        assert!(width > 0 && height > 0);
        // At most eleven a surface: three three-draw blurs (backdrop, its soft copy and mask, or
        // a sidebar's near and glow), the glass and its mask.
        let needed = (glass_count as u64 * 11).max(11);
        if needed > self.slots {
            self.slots = needed.next_power_of_two();
            self.uniforms = Self::uniform_buffer(&self.device, self.slots);
        }
        self.staged.clear();
        self.drawn.clear();
        if self
            .targets
            .as_ref()
            .is_none_or(|t| t.width != width || t.height != height)
        {
            self.targets = Some(Targets::new(&self.device, self.format, width, height));
        }
    }

    /// Sends the frame's uniforms. The commands recorded so far read them once submitted.
    pub fn end_frame(&mut self) {
        if !self.staged.is_empty() {
            self.queue.write_buffer(&self.uniforms, 0, &self.staged);
        }
    }

    fn write_slot(&mut self, bytes: &[u8]) -> u64 {
        let offset = self.staged.len() as u64;
        debug_assert!(offset + SLOT <= self.slots * SLOT);
        self.staged.extend_from_slice(bytes);
        self.staged
            .resize((offset + SLOT.max(bytes.len() as u64)) as usize, 0);
        offset
    }

    fn bind(
        &self,
        program: &Program,
        offset: u64,
        textures: &[&wgpu::TextureView],
    ) -> wgpu::BindGroup {
        debug_assert_eq!(textures.len(), program.texture_count);
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &self.uniforms,
                offset,
                size: wgpu::BufferSize::new(program.layout.size as u64),
            }),
        }];
        for (index, view) in textures.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: index as u32 + 1,
                resource: wgpu::BindingResource::TextureView(view),
            });
        }
        entries.push(wgpu::BindGroupEntry {
            binding: textures.len() as u32 + 1,
            resource: wgpu::BindingResource::Sampler(&self.sampler),
        });
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &program.bind_group_layout,
            entries: &entries,
        })
    }

    fn draw(pass: &mut wgpu::RenderPass<'_>, program: &Program, draws: &[Draw]) {
        pass.set_pipeline(&program.pipeline);
        for draw in draws {
            pass.set_bind_group(0, &draw.bind_group, &[]);
            for &(x, y, w, h) in &draw.scissors {
                if w > 0 && h > 0 {
                    pass.set_scissor_rect(x, y, w, h);
                    pass.draw(0..4, 0..1);
                }
            }
        }
    }

    /// A pass of its own, over `target`.
    fn run(
        encoder: &mut wgpu::CommandEncoder,
        program: &Program,
        target: &wgpu::TextureView,
        load: wgpu::LoadOp<wgpu::Color>,
        draws: &[Draw],
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("spark_glass_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            ..Default::default()
        });
        Self::draw(&mut pass, program, draws);
    }

    /// `blur_into` from SparkGlass: downsample `source` into `output`, then a horizontal and a
    /// vertical Gaussian pass through `scratch`. Only `regions` of the result are right: each
    /// pass covers those and what the next one reads around them. `shrink` is how much smaller
    /// than the frame the output is.
    #[allow(clippy::too_many_arguments)]
    fn blur_into(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::TextureView,
        output: &Target,
        scratch: &Target,
        sigma: f32,
        regions: &[Region],
        shrink: f32,
    ) {
        let (hw, hh) = output.size();
        // The shader's taps reach three sigma, and linear sampling one texel more.
        let reach = (3. * sigma + 2.) * shrink;
        let steps = [
            // Nothing outside this pass's own scissors is read before the next frame writes it.
            (source, &output.view, [1., 0.], 0., (reach, reach)),
            (&output.view, &scratch.view, [1., 0.], sigma, (0., reach)),
            (&scratch.view, &output.view, [0., 1.], sigma, (0., 0.)),
        ];
        for (from, to, direction, sigma, (x, y)) in steps {
            let mut uniforms = Uniforms::new(&self.blur.layout);
            uniforms
                .set("u_rect", &[0.0, 0.0, hw, hh])
                .set("u_ndc_size", &[hw, hh])
                .set("u_texel", &[1.0 / hw, 1.0 / hh])
                .set("u_direction", &direction)
                .set("u_sigma", &[sigma]);
            let bytes = uniforms.bytes;
            let at = self.write_slot(&bytes);
            let draw = Draw {
                bind_group: self.bind(&self.blur, at, &[from]),
                scissors: regions
                    .iter()
                    .map(|region| region.grown(x, y).scissor(shrink, (hw, hh)))
                    .collect(),
            };
            Self::run(encoder, &self.blur, to, wgpu::LoadOp::Load, &[draw]);
        }
    }

    /// Splits glasses that share a place in the drawing order into groups to [`Self::prepare`].
    pub fn groups(glasses: &[PaintGlass]) -> Vec<Vec<&PaintGlass>> {
        let mut groups: Vec<Vec<&PaintGlass>> = Vec::new();
        for glass in glasses {
            match groups.iter_mut().find(|group| alike(group[0], glass)) {
                Some(group) => group.push(glass),
                None => groups.push(vec![glass]),
            }
        }
        groups
    }

    /// Readies the backdrop of `glasses`, one of [`Self::groups`], from the frame so far. The
    /// main pass then resumes and hands the result to [`Self::paint`]. `later` is every glass the
    /// frame has still to draw.
    pub fn prepare<'a>(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        glasses: &[&PaintGlass],
        later: impl Iterator<Item = &'a PaintGlass>,
    ) -> Option<Prepared> {
        let mut targets = self.targets.take()?;
        let prepared = self.prepare_in(&mut targets, encoder, frame, glasses, later);
        self.targets = Some(targets);
        prepared
    }

    fn reach(glass: &PaintGlass, (width, height): (f32, f32)) -> Option<Reach> {
        let clip = Region::around(&glass.clip).within(width, height);
        let shape = Region::around(&glass.shape);
        let painted = shape.grown(GLASS_MARGIN, GLASS_MARGIN).and(clip);
        let region = shape
            .and(clip.grown(READS_BEYOND, READS_BEYOND))
            .grown(READS_BEYOND, READS_BEYOND)
            .within(width, height);
        (!painted.is_empty()).then_some(Reach { painted, region })
    }

    fn prepare_in<'a>(
        &mut self,
        targets: &mut Targets,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
        glasses: &[&PaintGlass],
        later: impl Iterator<Item = &'a PaintGlass>,
    ) -> Option<Prepared> {
        let size = (targets.width as f32, targets.height as f32);
        let shown: Vec<_> = glasses
            .iter()
            .filter_map(|glass| Some((*glass, Self::reach(glass, size)?)))
            .collect();
        let params = shown.first()?.0.params;
        let sidebar = params.sidebar_page.is_some();
        let sigma = params.frost * 0.5;
        let reads = blur_reach(params.frost.max(params.softness));
        // A sidebar's glow is a blur of this blur, and reaches much further.
        let glow = if sidebar {
            3. * GLOW_SIGMA * params.frost / SIDEBAR_BLUR + 4. * GLOW_SHRINK as f32
        } else {
            0.
        };
        let regions: Vec<_> = shown.iter().map(|(_, reach)| reach.region).collect();
        let near: Vec<_> = regions.iter().map(|r| r.grown(glow, glow)).collect();
        for region in &near {
            let (x, y, w, h) = region.grown(reads, reads).scissor(1., size);
            let part = |texture| wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            };
            encoder.copy_texture_to_texture(
                part(frame),
                part(&targets.scene.texture),
                wgpu::Extent3d {
                    width: w.min(frame.width().saturating_sub(x)),
                    height: h.min(frame.height().saturating_sub(y)),
                    depth_or_array_layers: 1,
                },
            );
        }
        self.blur_into(
            encoder,
            &targets.scene.view,
            &targets.blur,
            &targets.blur_tmp,
            sigma,
            &near,
            2.,
        );
        if sidebar {
            // The near blur is smooth enough to shrink without aliasing.
            self.blur_into(
                encoder,
                &targets.blur.view,
                &targets.glow,
                &targets.glow_tmp,
                GLOW_SIGMA * params.frost / SIDEBAR_BLUR / GLOW_SHRINK as f32,
                &regions,
                GLOW_SHRINK as f32,
            );
            let draws = shown
                .iter()
                .map(|(glass, reach)| self.sidebar_draw(targets, glass, reach.painted))
                .collect();
            return Some(Prepared { sidebar, draws });
        }
        let detailed = soft_regions(&shown);
        if !detailed.is_empty() {
            self.blur_into(
                encoder,
                &targets.scene.view,
                &targets.soft,
                &targets.blur_tmp,
                params.softness * 0.5,
                &detailed,
                2.,
            );
        }

        let stacked: Vec<_> = regions
            .iter()
            .map(|region| meets(region.grown(reads, reads), &self.drawn))
            .collect();
        let under: Vec<_> = regions
            .iter()
            .zip(&stacked)
            .filter_map(|(region, stacked)| stacked.then_some(*region))
            .collect();
        if let Some(mask) = targets.mask.as_ref().filter(|_| !under.is_empty()) {
            self.blur_into(
                encoder,
                &mask.mask.view,
                &mask.blur,
                &mask.blur_tmp,
                sigma,
                &under,
                2.,
            );
        }
        let draws = shown
            .iter()
            .zip(&stacked)
            .map(|((glass, reach), stacked)| {
                self.glass_draw(targets, glass, reach.painted, *stacked)
            })
            .collect();

        // The mask is kept only for the glasses still to come that lie near these.
        let later: Vec<_> = later
            .filter(|glass| glass.params.sidebar_page.is_none())
            .filter_map(|glass| {
                let reads = blur_reach(glass.params.frost);
                Some(Self::reach(glass, size)?.region.grown(reads, reads))
            })
            .collect();
        let kept: Vec<_> = shown
            .iter()
            .filter(|(_, reach)| meets(reach.painted, &later))
            .collect();
        if !kept.is_empty() {
            let load = if self.drawn.is_empty() {
                wgpu::LoadOp::Clear(wgpu::Color::BLACK)
            } else {
                wgpu::LoadOp::Load
            };
            let masks: Vec<_> = kept
                .iter()
                .map(|(glass, reach)| self.mask_draw(size, glass, reach.painted))
                .collect();
            let mask = targets.mask(&self.device, self.format);
            Self::run(encoder, &self.mask, &mask.mask.view, load, &masks);
            self.drawn
                .extend(kept.iter().map(|(_, reach)| reach.painted));
        }
        Some(Prepared { sidebar, draws })
    }

    /// Draws what [`Self::prepare`] made ready, in the main pass. It leaves its own pipeline,
    /// bind group and scissor behind.
    pub fn paint(&self, pass: &mut wgpu::RenderPass<'_>, prepared: &Prepared) {
        let program = if prepared.sidebar {
            &self.sidebar
        } else {
            &self.glass
        };
        Self::draw(pass, program, &prepared.draws);
    }

    /// The sidebar's own material, over a near blur and a glow that are already in `targets`.
    fn sidebar_draw(&mut self, targets: &Targets, glass: &PaintGlass, painted: Region) -> Draw {
        let params = glass.params;
        let page = params.sidebar_page.unwrap_or_default();
        let size = (targets.width as f32, targets.height as f32);
        let (rect, center, shape) = placement(glass);
        let mut uniforms = Uniforms::new(&self.sidebar.layout);
        uniforms
            .set("u_rect", &rect)
            .set("u_ndc_size", &[size.0, size.1])
            .set("u_center", &center)
            .set("u_size", &shape)
            .set("u_radius", &[glass.corner_radius])
            .set("u_scale", &[params.frost / SIDEBAR_BLUR])
            .set("u_shadow", &[params.shadow])
            .set("u_dark", &[if params.dark_tint { 1.0 } else { 0.0 }])
            .set("u_opacity", &[params.opacity])
            .set("u_page", &[page[0], page[1], page[2], 1.0]);
        let bytes = uniforms.bytes;
        let at = self.write_slot(&bytes);
        Draw {
            bind_group: self.bind(&self.sidebar, at, &[&targets.blur.view, &targets.glow.view]),
            scissors: vec![painted.scissor(1., size)],
        }
    }

    fn mask_draw(&mut self, size: (f32, f32), glass: &PaintGlass, painted: Region) -> Draw {
        let (rect, center, shape) = placement(glass);
        let mut uniforms = Uniforms::new(&self.mask.layout);
        uniforms
            .set("u_rect", &rect)
            .set("u_ndc_size", &[size.0, size.1])
            .set("u_center", &center)
            .set("u_size", &shape)
            .set("u_radius", &[glass.corner_radius])
            .set("u_smoothing", &[glass.params.smoothing]);
        let bytes = uniforms.bytes;
        let at = self.write_slot(&bytes);
        Draw {
            bind_group: self.bind(&self.mask, at, &[]),
            scissors: vec![painted.scissor(1., size)],
        }
    }

    fn glass_draw(
        &mut self,
        targets: &Targets,
        glass: &PaintGlass,
        painted: Region,
        stacked: bool,
    ) -> Draw {
        let params = glass.params;
        let (width, height) = (targets.width as f32, targets.height as f32);
        let (rect, center, shape) = placement(glass);
        let [control_tone, panel_tone, tone_ends] = params.tone.uniforms();
        let mut uniforms = Uniforms::new(&self.glass.layout);
        uniforms
            .set("u_rect", &rect)
            .set("u_ndc_size", &[width, height])
            .set("u_resolution", &[width, height])
            .set("u_center", &center)
            .set("u_size", &shape)
            .set("u_radius", &[glass.corner_radius])
            .set("u_smoothing", &[params.smoothing])
            .set("u_refraction", &[params.refraction])
            .set("u_depth", &[params.depth])
            .set("u_dispersion", &[params.dispersion])
            .set("u_frost", &[params.frost])
            .set("u_light_intensity", &[params.light_intensity])
            .set("u_light_angle", &[params.light_angle])
            .set("u_splay", &[params.splay])
            .set("u_tint_mode", &[if params.dark_tint { 1.0 } else { 0.0 }])
            .set("u_tint", &[params.tint])
            .set("u_shadow", &[params.shadow])
            .set("u_saturation", &[params.saturation])
            .set("u_brightness", &[params.brightness])
            .set("u_contrast", &[params.contrast])
            .set("u_clear_dimming", &[params.clear_dimming])
            .set("u_adaptive_response", &[params.adaptive_response])
            .set("u_ambient_reflection", &[params.ambient_reflection])
            .set("u_interaction", &[params.interaction])
            .set("u_detail", &[params.detail])
            .set("u_inactive", &[if params.inactive { 1.0 } else { 0.0 }])
            .set("u_classic", &[if params.classic { 1.0 } else { 0.0 }])
            .set("u_control_tone", &control_tone)
            .set("u_panel_tone", &panel_tone)
            .set("u_tone_ends", &tone_ends)
            .set("u_opacity", &[params.opacity])
            .set("u_merge", &[0.0]);
        let bytes = uniforms.bytes;
        let at = self.write_slot(&bytes);
        let mask = match &targets.mask {
            Some(mask) if stacked => &mask.blur,
            _ => &targets.no_mask,
        };
        let soft = if shows_soft(&params) {
            &targets.soft
        } else {
            &targets.scene
        };
        let textures = [
            &targets.scene.view,
            &targets.blur.view,
            &soft.view,
            &mask.view,
        ];
        Draw {
            bind_group: self.bind(&self.glass, at, &textures),
            scissors: vec![painted.scissor(1., (width, height))],
        }
    }
}

fn meets(region: Region, others: &[Region]) -> bool {
    others.iter().any(|other| !other.and(region).is_empty())
}

/// A surface's quad with the margin its shadow needs, its centre and its size.
fn placement(glass: &PaintGlass) -> ([f32; 4], [f32; 2], [f32; 2]) {
    let (x, y) = (glass.shape[0], glass.shape[1]);
    let (w, h) = (glass.shape[2], glass.shape[3]);
    (
        [
            x - GLASS_MARGIN,
            y - GLASS_MARGIN,
            w + 2.0 * GLASS_MARGIN,
            h + 2.0 * GLASS_MARGIN,
        ],
        [x + w * 0.5, y + h * 0.5],
        [w, h],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_line_endings_preserve_shader_sources() {
        let unix = GLASS_FRAG.replace("\r\n", "\n");
        let windows = unix.replace('\n', "\r\n");
        let expected = translate(&unix);
        let actual = translate(&windows);
        assert_eq!(actual.vertex, expected.vertex);
        assert_eq!(actual.fragment, expected.fragment);
    }

    #[test]
    fn a_glass_that_shows_detail_has_it_beside_one_that_shows_none() {
        // A large sheet and a small control of iOS 26 blur alike, so they are drawn together.
        let make = |x: f32, detail: f32| PaintGlass {
            shape: [x, 0., 100., 40.],
            clip: [0., 0., 800., 600.],
            corner_radius: 12.,
            params: GlassParams {
                frost: 16.,
                softness: 4.,
                detail,
                ..Default::default()
            },
        };
        let (sheet, control) = (make(0., 0.), make(400., 1.));
        for glasses in [[sheet, control], [control, sheet]] {
            let groups = GlassRenderer::groups(&glasses);
            assert_eq!(groups.len(), 1);
            let shown: Vec<_> = groups[0]
                .iter()
                .map(|glass| (*glass, GlassRenderer::reach(glass, (800., 600.)).unwrap()))
                .collect();
            let wanted = GlassRenderer::reach(&control, (800., 600.)).unwrap().region;
            assert_eq!(soft_regions(&shown), [wanted]);
        }
    }

    #[test]
    fn translates_every_spark_glass_shader() {
        for source in [GLASS_FRAG, BLUR_FRAG, MASK_FRAG, SIDEBAR_FRAG] {
            let translated = translate(source);
            for (source, stage) in [
                (&translated.vertex, wgpu::naga::ShaderStage::Vertex),
                (&translated.fragment, wgpu::naga::ShaderStage::Fragment),
            ] {
                let module = wgpu::naga::front::glsl::Frontend::default()
                    .parse(&wgpu::naga::front::glsl::Options::from(stage), source)
                    .unwrap_or_else(|error| panic!("{}\n{source}", error.emit_to_string(source)));
                wgpu::naga::valid::Validator::new(
                    wgpu::naga::valid::ValidationFlags::all(),
                    wgpu::naga::valid::Capabilities::default(),
                )
                .validate(&module)
                .unwrap_or_else(|error| panic!("{error:?}"));
            }
        }
    }

    #[test]
    fn a_region_covers_whole_pixels_and_stays_on_its_target() {
        let button = Region([101., 41., 157., 97.]);
        assert_eq!(button.scissor(1., (800., 600.)), (101, 41, 56, 56));
        // Half-size targets round outwards, so nothing the glass shows is left stale.
        assert_eq!(button.scissor(2., (400., 300.)), (50, 20, 29, 29));
        assert_eq!(
            button.grown(200., 0.).scissor(1., (300., 600.)),
            (0, 41, 300, 56)
        );
        assert!(button.and(Region([0., 200., 800., 600.])).is_empty());
        let gone = Region([900., 700., 950., 750.]).scissor(1., (800., 600.));
        assert_eq!((gone.2, gone.3), (0, 0));
    }

    #[test]
    fn std140_offsets() {
        let layout = UniformLayout::new(&[
            (Kind::Vec4, "a".into()),
            (Kind::Vec2, "b".into()),
            (Kind::Float, "c".into()),
            (Kind::Vec2, "d".into()),
        ]);
        assert_eq!(layout.fields["a"].0, 0);
        assert_eq!(layout.fields["b"].0, 16);
        assert_eq!(layout.fields["c"].0, 24);
        assert_eq!(layout.fields["d"].0, 32);
        assert_eq!(layout.size, 48);
    }
}
