//! Phase 2 exit-condition proof: drives SparkGlass purely through the
//! `extern "C"` functions in `src/ffi/`, the same way a C/C++ host would —
//! no `GlGlassRenderer`, no `GlassScene`, just the opaque `SparkGlassContext`
//! pointer and POD structs.
//!
//! Mirrors the exact 6 surfaces of GoosicShell (`dark_mode = true`, `tint = 1.0`)
//! so `SPARK_GLASS_SANDBOX_CAPTURE` matches `sandbox` and `gtk_glarea`
//! byte-for-byte. Interactive keys: `D` Dark/Light, `C` Clear/Tinted, `B` Bg.
//!
//! Run with: `cargo run --example ffi_smoke --features test-features`

use std::ffi::CString;
use std::num::NonZeroU32;
use std::os::raw::{c_char, c_void};
use std::sync::OnceLock;

use glutin::config::ConfigTemplateBuilder;
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext, Version,
};
use glutin::display::{Display, GetGlDisplay, GlDisplay};
use glutin::prelude::*;
use glutin::surface::{GlSurface, Surface, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use spark_glass::backend::gl::upload_rgba8;
use spark_glass::ffi::{
    SGFrame, SGGlassElement, SGQuality, SGTextureHandle, SparkGlassContext, sg_create, sg_destroy,
    sg_import_gl_texture, sg_present, sg_render_frame, sg_resize, sg_set_backdrop,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

const BACKGROUNDS: [&[u8]; 4] = [
    include_bytes!("../assets/image1.jpg"),
    include_bytes!("../assets/image2.jpg"),
    include_bytes!("../assets/image3.jpg"),
    include_bytes!("../assets/image4.jpg"),
];

static GL_DISPLAY: OnceLock<Display> = OnceLock::new();

unsafe extern "C" fn resolve_gl_proc(name: *const c_char) -> *const c_void {
    let display = GL_DISPLAY.get().expect("GL_DISPLAY must be set before sg_create");
    let cname = unsafe { std::ffi::CStr::from_ptr(name) };
    display.get_proc_address(cname) as *const c_void
}

struct AppState {
    window: Window,
    gl_surface: Surface<WindowSurface>,
    gl_context: PossiblyCurrentContext,
    ctx: *mut SparkGlassContext,
    backgrounds: Vec<SGTextureHandle>,
    bg_index: usize,
    dark_mode: bool,
    tinted: bool,
    frame: u64,
}

impl AppState {
    fn update_title(&self) {
        let mode = if self.dark_mode { "Dark" } else { "Light" };
        let tint_label = if self.tinted { "Tinted" } else { "Clear" };
        self.window.set_title(&format!(
            "SparkGlass FFI Smoke (C ABI) — Goosic Shell | {} | {} | Bg {}/{} | [D Dark/Light, C Clear/Tint, B Bg]",
            mode,
            tint_label,
            self.bg_index + 1,
            self.backgrounds.len(),
        ));
    }

    fn cleanup(&mut self) {
        if !self.ctx.is_null() {
            unsafe { sg_destroy(self.ctx) };
            self.ctx = std::ptr::null_mut();
        }
    }
}

impl Drop for AppState {
    fn drop(&mut self) {
        self.cleanup();
    }
}

#[derive(Default)]
struct App {
    state: Option<AppState>,
}

fn goosic_shell_elements(w: f32, h: f32, dark_mode: bool, tinted: bool) -> [SGGlassElement; 6] {
    let dark_tint = u8::from(dark_mode);
    let frost = 16.0 * if tinted { 1.0 } else { 0.4 };
    let tint = 1.0 * if tinted { 1.0 } else { 0.15 };
    let sidebar_w = 240.0;
    let content_cx = sidebar_w + (w - sidebar_w) * 0.5;
    let top_y = 46.0;

    let make = |id: u64, cx: f32, cy: f32, sx: f32, sy: f32, radius: f32, smoothing: f32, shadow: f32| {
        SGGlassElement {
            id,
            center_x: cx,
            center_y: cy,
            size_x: sx,
            size_y: sy,
            radius,
            smoothing,
            refraction_strength: 2.0,
            depth: 30.0,
            dispersion: 0.2,
            frost_radius: frost,
            light_intensity: 0.25,
            light_angle_degrees: 0.0,
            light_splay: 0.2,
            tint_opacity: tint,
            dark_tint,
            shadow_strength: shadow,
        }
    };

    [
        make(1, sidebar_w * 0.5, h * 0.5, sidebar_w, h, 0.0, 0.0, 0.0),
        make(2, content_cx, top_y, 360.0, 44.0, 22.0, 0.0, 1.0),
        make(3, w - 88.0, top_y, 40.0, 40.0, 20.0, 0.0, 1.0),
        make(4, w - 36.0, top_y, 40.0, 40.0, 20.0, 0.0, 1.0),
        make(5, content_cx, h * 0.5, 460.0, 260.0, 14.0, 0.6, 1.0),
        make(6, content_cx, h - 62.0, 560.0, 68.0, 34.0, 0.0, 1.0),
    ]
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }

        let window_attributes = WindowAttributes::default()
            .with_title("SparkGlass FFI Smoke — Goosic Shell")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0));

        let template = ConfigTemplateBuilder::new().with_alpha_size(8);
        let display_builder = DisplayBuilder::new().with_window_attributes(Some(window_attributes));
        let (window, gl_config) = display_builder
            .build(event_loop, template, |configs| {
                configs
                    .reduce(|best, config| {
                        if config.num_samples() > best.num_samples() {
                            config
                        } else {
                            best
                        }
                    })
                    .expect("no GL configs available")
            })
            .expect("failed to build window/GL config");
        let window = window.expect("failed to create window");

        let raw_window_handle = window.window_handle().ok().map(|h| h.as_raw());
        let gl_display = gl_config.display();
        GL_DISPLAY.set(gl_display.clone()).ok();

        let gles_attrs = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(Some(Version::new(3, 0))))
            .build(raw_window_handle);
        let fallback_attrs = ContextAttributesBuilder::new().build(raw_window_handle);
        let not_current_context = unsafe {
            gl_display
                .create_context(&gl_config, &gles_attrs)
                .or_else(|_| gl_display.create_context(&gl_config, &fallback_attrs))
                .expect("failed to create GL context")
        };

        let surface_attrs = window
            .build_surface_attributes(Default::default())
            .expect("failed to build surface attributes");
        let gl_surface = unsafe {
            gl_display
                .create_window_surface(&gl_config, &surface_attrs)
                .expect("failed to create window surface")
        };
        let gl_context = not_current_context
            .make_current(&gl_surface)
            .expect("failed to make GL context current");
        let _ = gl_surface.set_swap_interval(&gl_context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()));

        let size = window.inner_size();
        let ctx = unsafe { sg_create(resolve_gl_proc, size.width as f32, size.height as f32) };
        assert!(!ctx.is_null(), "sg_create failed");

        let asset_gl = unsafe {
            glow::Context::from_loader_function(|name| {
                resolve_gl_proc(CString::new(name).unwrap().as_ptr())
            })
        };
        let backgrounds: Vec<SGTextureHandle> = BACKGROUNDS
            .iter()
            .map(|bytes| {
                let image = image::load_from_memory(bytes)
                    .expect("failed to decode background")
                    .to_rgba8();
                let image = image::imageops::flip_vertical(&image);
                let tex = unsafe {
                    upload_rgba8(&asset_gl, image.width() as i32, image.height() as i32, image.as_raw())
                };
                let handle = unsafe {
                    sg_import_gl_texture(ctx, tex.0.get(), image.width() as f32, image.height() as f32)
                };
                assert_ne!(handle, 0, "sg_import_gl_texture failed");
                handle
            })
            .collect();

        let backdrop_result = unsafe { sg_set_backdrop(ctx, backgrounds[0]) };
        assert_eq!(backdrop_result as i32, 0, "sg_set_backdrop failed");

        let app_state = AppState {
            window,
            gl_surface,
            gl_context,
            ctx,
            backgrounds,
            bg_index: 0,
            dark_mode: true,
            tinted: true,
            frame: 0,
        };
        app_state.update_title();
        self.state = Some(app_state);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else { return };

        match event {
            WindowEvent::CloseRequested => {
                state.cleanup();
                event_loop.exit();
            }
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                state.gl_surface.resize(
                    &state.gl_context,
                    NonZeroU32::new(size.width).unwrap(),
                    NonZeroU32::new(size.height).unwrap(),
                );
                unsafe { sg_resize(state.ctx, size.width as f32, size.height as f32) };
                unsafe { sg_set_backdrop(state.ctx, state.backgrounds[state.bg_index]) };
                state.window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key.as_ref() {
                    Key::Character("d" | "D") => {
                        state.dark_mode = !state.dark_mode;
                        state.update_title();
                    }
                    Key::Character("c" | "C") => {
                        state.tinted = !state.tinted;
                        state.update_title();
                    }
                    Key::Character("b" | "B") => {
                        state.bg_index = (state.bg_index + 1) % state.backgrounds.len();
                        unsafe { sg_set_backdrop(state.ctx, state.backgrounds[state.bg_index]) };
                        state.update_title();
                    }
                    Key::Named(NamedKey::Escape) => {
                        state.cleanup();
                        event_loop.exit();
                        return;
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                state.frame += 1;
                let size = state.window.inner_size();
                let (w, h) = (size.width as f32, size.height as f32);

                let elements = goosic_shell_elements(w, h, state.dark_mode, state.tinted);
                let frame = SGFrame {
                    struct_size: std::mem::size_of::<SGFrame>(),
                    width: w,
                    height: h,
                    quality: SGQuality::High,
                    reduced_transparency: 0,
                    reduced_motion: 0,
                    elements: elements.as_ptr(),
                    element_count: elements.len(),
                };

                let render_result = unsafe { sg_render_frame(state.ctx, &frame) };
                assert_eq!(render_result as i32, 0, "sg_render_frame failed");
                let present_result =
                    unsafe { sg_present(state.ctx, size.width as i32, size.height as i32) };
                assert_eq!(present_result as i32, 0, "sg_present failed");

                if let Ok(path) = std::env::var("SPARK_GLASS_SANDBOX_CAPTURE")
                    && state.frame == 5
                {
                    capture_png(size.width, size.height, &path);
                    state.cleanup();
                    event_loop.exit();
                    return;
                }

                state
                    .gl_surface
                    .swap_buffers(&state.gl_context)
                    .expect("failed to swap buffers");
                state.window.request_redraw();
            }
            _ => {}
        }
    }
}

fn capture_png(width: u32, height: u32, path: &str) {
    use glow::HasContext;
    let gl = unsafe {
        glow::Context::from_loader_function(|name| resolve_gl_proc(CString::new(name).unwrap().as_ptr()))
    };
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    unsafe {
        gl.read_pixels(
            0,
            0,
            width as i32,
            height as i32,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(&mut pixels),
        );
    }
    let stride = (width * 4) as usize;
    let mut flipped = vec![0u8; pixels.len()];
    for row in 0..height as usize {
        let src = &pixels[row * stride..row * stride + stride];
        let dst_row = height as usize - 1 - row;
        flipped[dst_row * stride..dst_row * stride + stride].copy_from_slice(src);
    }
    image::save_buffer(path, &flipped, width, height, image::ColorType::Rgba8)
        .expect("failed to write capture PNG");
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("event loop error");
}
