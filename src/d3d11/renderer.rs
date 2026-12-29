//! Draws the glass with Direct3D 11: blurs the backdrop, then refracts it
//! through the frame's shape (see `lens.hlsl`).

use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::core::{Error, Result};

use crate::glass::{GlassPreset, GlassSurface};
use crate::morph::{GlassTone, MORPH_DROPS, MorphShape, shadow_border};
use crate::tone::PANEL_SOFTNESS;
use glam::vec2;

const VS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/vs.cso"));
const PS_BLUR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ps_blur.cso"));
const PS_GLASS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ps_glass.cso"));

/// `lens.hlsl`'s constant buffer.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Constants {
    size: [f32; 2],
    canvas: [f32; 2],
    origin: [f32; 2],
    reach: f32,
    dark: f32,
    valid: [f32; 4],
    bar: [f32; 4],
    drops: [[f32; 4]; MORPH_DROPS],
    radius: f32,
    smoothing: f32,
    tint: f32,
    refraction: f32,
    depth: f32,
    dispersion: f32,
    frost: f32,
    light_intensity: f32,
    light_angle: f32,
    splay: f32,
    shadow: f32,
    saturation: f32,
    brightness: f32,
    contrast: f32,
    clear_dimming: f32,
    adaptive_response: f32,
    ambient_reflection: f32,
    capsule: f32,
    stacked: f32,
    veil: f32,
    control_tone: [f32; 4],
    panel_tone: [f32; 4],
    /// Its last component is the share of detail that shows through.
    tone_ends: [f32; 4],
}

/// `blur.hlsl`'s constant buffer.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Blur {
    texel: [f32; 2],
    direction: [f32; 2],
    sigma: f32,
    unused: [f32; 3],
    valid: [f32; 4],
}

/// `GlassPreset::SearchPill`'s glass at `scale` pixels per DIP. Circles and
/// cards are made of the same; only their outlines differ.
fn material(tone: GlassTone, scale: f32) -> GlassSurface {
    let size = vec2(400.0, 50.0) * scale; // only the outline, not used here
    GlassPreset::SearchPill.build_surface(0, size / 2.0, size, tone.dark, tone.tint, scale)
}

struct Image {
    tex: ID3D11Texture2D,
    srv: ID3D11ShaderResourceView,
    rtv: Option<ID3D11RenderTargetView>,
}

/// The textures, a little larger than the canvas: from `prepare` to `release`.
struct Images {
    backdrop: Image,
    blur: Blurred,
    /// The glass below as glass on it sees it, and that frosted. Only while there is some.
    under: Option<(Image, Blurred)>,
}

/// What the glass shows of an image, at half its size.
struct Blurred {
    frost: Image,
    /// As softly as a panel shows its detail.
    soft: Image,
    /// A blur's first pass.
    first: Image,
}

impl Blurred {
    /// For an image of `w` by `h` pixels.
    fn new(device: &ID3D11Device, w: u32, h: u32) -> Result<Self> {
        let half = || image(device, w.div_ceil(2), h.div_ceil(2), true);
        Ok(Self {
            frost: half()?,
            soft: half()?,
            first: half()?,
        })
    }
}

/// Where a pass draws: the part of the canvas (corner and size in pixels), and
/// how far from the shape its shadow may reach.
struct Region {
    corner: [f32; 2],
    size: [f32; 2],
    reach: f32,
    stacked: bool,
}

/// The Direct3D 11 renderer. The host owns the device, the window and the
/// backdrop's pixels; this draws one frame when asked and keeps no clock.
///
/// Sizes are in pixels of the canvas (the part of the window the glass and its
/// shadow may cover), except where they say DIPs.
pub struct D3d11Glass {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps_blur: ID3D11PixelShader,
    ps_glass: ID3D11PixelShader,
    constants: ID3D11Buffer,
    blur_constants: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    /// Lays premultiplied colours over what is there.
    over: ID3D11BlendState,
    images: Option<Images>,
    /// The image's size and its border around the canvas, in pixels.
    size: (u32, u32),
    border: u32,
    /// Pixels per DIP.
    scale: f32,
    pub tone: GlassTone,
    /// How far from the glass its shadow has faded out, in DIPs.
    pub shadow_reach: f32,
    /// The same for glass on glass.
    pub stacked_reach: f32,
    /// Glass on glass is at least this tinted, so a label on it stays readable
    /// over whatever lies below.
    pub stacked_tint: f32,
    /// How much dark glass on glass dims what is bright below it (0 = not).
    pub stacked_veil: f32,
    /// The part of the image the backdrop covers, as clamped uv.
    valid: [f32; 4],
}

fn made<T>(object: Option<T>) -> Result<T> {
    object.ok_or_else(Error::empty)
}

fn image(device: &ID3D11Device, w: u32, h: u32, target: bool) -> Result<Image> {
    let bind = if target {
        D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0
    } else {
        D3D11_BIND_SHADER_RESOURCE.0
    };
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w,
        Height: h,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bind as u32,
        ..Default::default()
    };
    unsafe {
        let (mut tex, mut srv, mut rtv) = (None, None, None);
        device.CreateTexture2D(&desc, None, Some(&mut tex))?;
        let tex = made(tex)?;
        device.CreateShaderResourceView(&tex, None, Some(&mut srv))?;
        if target {
            device.CreateRenderTargetView(&tex, None, Some(&mut rtv))?;
        }
        Ok(Image {
            tex,
            srv: made(srv)?,
            rtv,
        })
    }
}

unsafe fn buffer(device: &ID3D11Device, size: usize) -> Result<ID3D11Buffer> {
    let mut buffer = None;
    unsafe {
        device.CreateBuffer(
            &D3D11_BUFFER_DESC {
                ByteWidth: size as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            },
            None,
            Some(&mut buffer),
        )?;
    }
    made(buffer)
}

impl D3d11Glass {
    pub fn new(device: &ID3D11Device, tone: GlassTone) -> Result<Self> {
        unsafe {
            let context = device.GetImmediateContext()?;
            let (mut vs, mut ps_blur, mut ps_glass) = (None, None, None);
            device.CreateVertexShader(VS, None, Some(&mut vs))?;
            device.CreatePixelShader(PS_BLUR, None, Some(&mut ps_blur))?;
            device.CreatePixelShader(PS_GLASS, None, Some(&mut ps_glass))?;
            let constants = buffer(device, size_of::<Constants>())?;
            let blur_constants = buffer(device, size_of::<Blur>())?;
            let mut sampler = None;
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                    AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                    ComparisonFunc: D3D11_COMPARISON_NEVER,
                    MaxLOD: f32::MAX,
                    ..Default::default()
                },
                Some(&mut sampler),
            )?;
            let mut blend = D3D11_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut over = None;
            device.CreateBlendState(&blend, Some(&mut over))?;
            Ok(Self {
                over: made(over)?,
                device: device.clone(),
                context,
                vs: made(vs)?,
                ps_blur: made(ps_blur)?,
                ps_glass: made(ps_glass)?,
                constants,
                blur_constants,
                sampler: made(sampler)?,
                images: None,
                size: (0, 0),
                border: 0,
                scale: 1.0,
                tone,
                shadow_reach: 40.0,
                stacked_reach: 20.0,
                stacked_tint: 1.0,
                stacked_veil: 1.6,
                valid: [0.0, 0.0, 1.0, 1.0],
            })
        }
    }

    /// Gets ready for a canvas of `w` by `h` pixels. The backdrop covers
    /// `covered` (left, top, right, bottom in pixels) of the image, which
    /// reaches `shadow_border(scale)` past the canvas on every side.
    pub fn prepare(&mut self, w: u32, h: u32, scale: f32, covered: [f32; 4]) -> Result<()> {
        let border = shadow_border(scale);
        let (w, h) = (w + 2 * border, h + 2 * border);
        if self.images.is_none() || self.size != (w, h) {
            self.images = Some(Images {
                backdrop: image(&self.device, w, h, false)?,
                blur: Blurred::new(&self.device, w, h)?,
                under: None,
            });
        }
        self.size = (w, h);
        self.border = border;
        self.scale = scale;
        // Half a blur texel in, so filtering never mixes in what is outside.
        let (w, h) = (w as f32, h as f32);
        let [l, t, r, b] = covered;
        self.valid = [(l + 1.0) / w, (t + 1.0) / h, (r - 1.0) / w, (b - 1.0) / h];
        Ok(())
    }

    /// The texture (BGRA8) the host copies its backdrop into; None while
    /// released. Call `blur` after.
    pub fn backdrop(&self) -> Option<&ID3D11Texture2D> {
        self.images.as_ref().map(|i| &i.backdrop.tex)
    }

    /// Lets go of the textures.
    pub fn release(&mut self) {
        self.images = None;
        unsafe {
            self.context.ClearState();
            // Freed resources are only really let go on a flush.
            self.context.Flush();
        }
    }

    /// Sets every state the passes use: the host may draw on this device too.
    fn begin(&self) {
        let c = &self.context;
        unsafe {
            c.IASetInputLayout(None);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vs, None);
            c.HSSetShader(None, None);
            c.DSSetShader(None, None);
            c.GSSetShader(None, None);
            c.RSSetState(None);
            c.OMSetBlendState(None, None, u32::MAX);
            c.OMSetDepthStencilState(None, 0);
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
        }
    }

    fn pass<T>(
        &self,
        (buffer, constants): (&ID3D11Buffer, &T),
        shader: &ID3D11PixelShader,
        target: &Option<ID3D11RenderTargetView>,
        viewport: [f32; 4],
        inputs: [Option<ID3D11ShaderResourceView>; 3],
    ) {
        let c = &self.context;
        unsafe {
            c.UpdateSubresource(buffer, 0, None, constants as *const T as _, 0, 0);
            c.PSSetConstantBuffers(0, Some(&[Some(buffer.clone())]));
            // Unbound first: one pass's target is the next one's input.
            c.PSSetShaderResources(0, Some(&[None, None, None]));
            c.OMSetRenderTargets(Some(std::slice::from_ref(target)), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: viewport[0],
                TopLeftY: viewport[1],
                Width: viewport[2],
                Height: viewport[3],
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            c.PSSetShader(shader, None);
            c.PSSetShaderResources(0, Some(&inputs));
            c.Draw(3, 0);
        }
    }

    /// Softens and frosts the backdrop as the wgpu renderer does: halved, then
    /// blurred across and down. Needed after the image changes, not on every frame.
    pub fn blur(&self) {
        if let Some(images) = &self.images {
            self.frost(&images.backdrop, &images.blur);
        }
    }

    fn frost(&self, source: &Image, blurred: &Blurred) {
        let (w, h) = (
            self.size.0.div_ceil(2) as f32,
            self.size.1.div_ceil(2) as f32,
        );
        let halve = Blur {
            texel: [1.0 / w, 1.0 / h],
            valid: self.valid,
            ..Default::default()
        };
        let frost = material(self.tone, self.scale).material.frost_radius;
        // The shape may still grow into a panel, so its detail is always at hand.
        let soft = PANEL_SOFTNESS * self.scale;
        let first = &blurred.first;
        self.begin();
        for (radius, blurred) in [(frost, &blurred.frost), (soft, &blurred.soft)] {
            let across = Blur {
                direction: [1.0, 0.0],
                sigma: radius * 0.5,
                ..halve
            };
            let down = Blur {
                direction: [0.0, 1.0],
                ..across
            };
            for (step, from, to) in [
                (halve, source, blurred),
                (across, blurred, first),
                (down, first, blurred),
            ] {
                self.pass(
                    (&self.blur_constants, &step),
                    &self.ps_blur,
                    &to.rtv,
                    [0.0, 0.0, w, h],
                    [Some(from.srv.clone()), None, None],
                );
            }
        }
    }

    /// Draws the glass on `target`, with the canvas's corner at `offset`.
    /// Overwrites every pixel of the canvas there.
    pub fn draw(&self, shape: &MorphShape, target: &ID3D11Texture2D, offset: POINT) -> Result<()> {
        let images = self.images.as_ref().ok_or_else(Error::empty)?;
        let mut rtv = None;
        unsafe {
            self.device
                .CreateRenderTargetView(target, None, Some(&mut rtv))?;
        }
        self.begin();
        self.glass(
            shape,
            (&images.backdrop, &images.blur),
            &rtv,
            [offset.x as f32, offset.y as f32],
            self.canvas(),
        );
        self.end();
        Ok(())
    }

    /// The whole canvas.
    fn canvas(&self) -> Region {
        let border = 2 * self.border;
        Region {
            corner: [0.0; 2],
            size: [(self.size.0 - border) as f32, (self.size.1 - border) as f32],
            reach: self.shadow_reach * self.scale,
            stacked: false,
        }
    }

    /// Prepares what glass lying on `shape` shows: that glass itself,
    /// and whatever `lay` draws on it. `lay` gets the image and where the
    /// canvas's corner is in it. Needed after anything below changes.
    pub fn stack(
        &mut self,
        shape: &MorphShape,
        lay: impl FnOnce(&ID3D11Texture2D, f32) -> Result<()>,
    ) -> Result<()> {
        let (w, h) = self.size;
        let images = self.images.as_mut().ok_or_else(Error::empty)?;
        if images.under.is_none() {
            images.under = Some((
                image(&self.device, w, h, true)?,
                Blurred::new(&self.device, w, h)?,
            ));
        }
        let images = self.images.as_ref().ok_or_else(Error::empty)?;
        let (under, blurred) = images.under.as_ref().ok_or_else(Error::empty)?;
        let border = self.border as f32;
        self.begin();
        unsafe {
            self.context.CopyResource(&under.tex, &images.backdrop.tex);
            self.context.OMSetBlendState(&self.over, None, u32::MAX);
        }
        self.glass(
            shape,
            (&images.backdrop, &images.blur),
            &under.rtv,
            [border; 2],
            self.canvas(),
        );
        self.end();
        lay(&under.tex, border)?;
        self.frost(under, blurred);
        self.end();
        Ok(())
    }

    /// Lets go of what `stack` prepared.
    pub fn unstack(&mut self) {
        if let Some(images) = self.images.as_mut() {
            images.under = None;
        }
    }

    /// Draws glass lying on glass, over what `stack` prepared. `target`
    /// shows the part of the canvas at `corner`, `size` pixels large, from
    /// `offset` on. Overwrites every pixel there.
    pub fn draw_stacked(
        &self,
        shape: &MorphShape,
        target: &ID3D11Texture2D,
        offset: POINT,
        corner: [f32; 2],
        size: [f32; 2],
    ) -> Result<()> {
        let under = self.images.as_ref().and_then(|i| i.under.as_ref());
        let (under, blurred) = under.ok_or_else(Error::empty)?;
        let mut rtv = None;
        unsafe {
            self.device
                .CreateRenderTargetView(target, None, Some(&mut rtv))?;
        }
        self.begin();
        self.glass(
            shape,
            (under, blurred),
            &rtv,
            [offset.x as f32, offset.y as f32],
            Region {
                corner,
                size,
                reach: self.stacked_reach * self.scale,
                stacked: true,
            },
        );
        self.end();
        Ok(())
    }

    fn end(&self) {
        unsafe {
            self.context
                .PSSetShaderResources(0, Some(&[None, None, None]));
            self.context.OMSetRenderTargets(None, None);
        }
    }

    fn glass(
        &self,
        shape: &MorphShape,
        (sharp, blurred): (&Image, &Blurred),
        rtv: &Option<ID3D11RenderTargetView>,
        offset: [f32; 2],
        region: Region,
    ) {
        let mut tone = self.tone;
        if region.stacked {
            tone.tint = tone.tint.max(self.stacked_tint);
        }
        let glass = material(tone, self.scale);
        let (curves, detail) = glass.material.tone();
        let [control_tone, panel_tone, mut tone_ends] = curves.uniforms();
        tone_ends[3] = detail;
        // A pop scales the glass whole, lens and all.
        let pop = shape.scale / self.scale;
        let border = self.border as f32;
        let moved = |[x, y, a, b]: [f32; 4]| [x + border, y + border, a, b];
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let canvas = region.size;
        let constants = Constants {
            size: [w, h],
            canvas,
            origin: region.corner.map(|v| v + border),
            reach: region.reach,
            dark: glass.material.dark_tint as u8 as f32,
            valid: self.valid,
            bar: moved(shape.bar),
            drops: shape.drops.map(moved),
            radius: shape.radius,
            smoothing: shape.smoothing,
            tint: glass.material.tint_opacity,
            refraction: glass.optics.refraction_strength,
            depth: glass.optics.depth * pop,
            dispersion: glass.optics.dispersion,
            frost: glass.material.frost_radius * pop,
            light_intensity: glass.lighting.intensity,
            light_angle: glass.lighting.angle_degrees,
            splay: glass.lighting.splay,
            shadow: glass.lighting.shadow_strength,
            saturation: glass.material.saturation,
            brightness: glass.material.brightness,
            contrast: glass.material.contrast,
            clear_dimming: glass.material.clear_dimming,
            adaptive_response: glass.material.adaptive_response,
            ambient_reflection: glass.material.ambient_reflection,
            capsule: shape.capsule,
            stacked: region.stacked as u8 as f32,
            veil: if region.stacked && tone.dark {
                self.stacked_veil
            } else {
                0.0
            },
            control_tone,
            panel_tone,
            tone_ends,
        };
        self.pass(
            (&self.constants, &constants),
            &self.ps_glass,
            rtv,
            [offset[0], offset[1], canvas[0], canvas[1]],
            [sharp, &blurred.frost, &blurred.soft].map(|image| Some(image.srv.clone())),
        );
    }
}
