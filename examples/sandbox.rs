//! Phase 4 windowless-core proof: the SparkGlass material rendered through
//! `winit` + `glutin` + `glow`, with no Macroquad anywhere in this binary.
//!
//! Starts in `ShowcaseScene::GoosicShell` (dark, tinted, 1x scale) so captures
//! match `ffi_smoke` and `gtk_glarea` byte-for-byte. Interactive controls:
//! - `1`..`4` or `[` / `]`: switch showcase scene
//! - `D`: toggle Dark / Light appearance
//! - `C`: toggle Clear (0.0) / Tinted (1.0)
//! - `Up` / `Down` or `=` / `-`: adjust Clear <-> Tinted slider
//! - `B`: cycle backgrounds 1..4
//! - `R`: toggle reduced transparency
//! - Mouse hover / drag: highlight and reposition glass surfaces
//!
//! Run with: `cargo run --example sandbox --features test-features`

mod common;

use std::ffi::CString;
use std::num::NonZeroU32;

use common::{BACKGROUNDS, ShowcaseScene, build_showcase_scene};
use glam::{Vec2, vec2};
use glow::HasContext;
use glutin::config::ConfigTemplateBuilder;
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext, Version,
};
use glutin::display::{GetGlDisplay, GlDisplay};
use glutin::prelude::*;
use glutin::surface::{GlSurface, Surface, SwapInterval, WindowSurface};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use spark_glass::{GlGlassRenderer, GlassInteraction, GlassScene, upload_rgba8};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

struct AppState {
    window: Window,
    gl_surface: Surface<WindowSurface>,
    gl_context: PossiblyCurrentContext,
    gl: glow::Context,
    renderer: Option<GlGlassRenderer>,
    backgrounds: Vec<(glow::NativeTexture, Vec2)>,
    bg_index: usize,
    showcase: ShowcaseScene,
    dark_mode: bool,
    tint: f32,
    scale: f32,
    reduced_transparency: bool,
    scene: GlassScene,
    cursor_pos: Option<Vec2>,
    dragging: Option<(usize, Vec2)>,
    frame: u64,
}

impl AppState {
    fn rebuild_scene(&mut self) {
        let size = self.window.inner_size();
        let mut scene = build_showcase_scene(
            self.showcase,
            size.width as f32,
            size.height as f32,
            self.dark_mode,
            self.tint,
            self.scale,
        );
        scene.reduced_transparency = self.reduced_transparency;
        self.scene = scene;
        self.dragging = None;
        self.update_interactions();
        self.update_title();
    }

    fn update_interactions(&mut self) {
        let hovered = if self.dragging.is_none() {
            self.cursor_pos.and_then(|pos| self.scene.surface_at(pos))
        } else {
            None
        };
        for (idx, surface) in self.scene.surfaces.iter_mut().enumerate() {
            surface.interaction = if self.dragging.is_some_and(|(drag_idx, _)| drag_idx == idx) {
                GlassInteraction::Dragged
            } else if hovered == Some(idx) {
                GlassInteraction::Hovered
            } else {
                GlassInteraction::Idle
            };
        }
    }

    fn update_title(&self) {
        let mode = if self.dark_mode { "Dark" } else { "Light" };
        let rt = if self.reduced_transparency { " | ReducedTransparency" } else { "" };
        self.window.set_title(&format!(
            "SparkGlass Sandbox — {} | {} | Tint {:.0}%{} | Bg {}/{} | [1-4/[] Scene, D Dark/Light, C Clear/Tint, B Bg, R RT]",
            self.showcase.label(),
            mode,
            self.tint * 100.0,
            rt,
            self.bg_index + 1,
            self.backgrounds.len(),
        ));
    }

    fn cleanup(&mut self) {
        if let Some(renderer) = self.renderer.take() {
            unsafe {
                renderer.destroy(&self.gl);
                for (tex, _) in self.backgrounds.drain(..) {
                    self.gl.delete_texture(tex);
                }
            }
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

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }

        let req_width = std::env::var("SPARK_GLASS_WIDTH")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|&v| v > 0);
        let req_height = std::env::var("SPARK_GLASS_HEIGHT")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|&v| v > 0);
        let hidden = std::env::var("SPARK_GLASS_HIDDEN").as_deref() == Ok("1")
            && std::env::var_os("SPARK_GLASS_SANDBOX_CAPTURE").is_some();

        let mut window_attributes = WindowAttributes::default()
            .with_title("SparkGlass Sandbox — Goosic Shell")
            .with_visible(!hidden);
        window_attributes = match (req_width, req_height) {
            (Some(w), Some(h)) => window_attributes.with_inner_size(winit::dpi::PhysicalSize::new(w, h)),
            _ => window_attributes.with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0)),
        };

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

        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                let name = CString::new(name).unwrap();
                gl_display.get_proc_address(&name) as *const _
            })
        };

        let size = window.inner_size();
        let renderer = GlGlassRenderer::new(&gl, size.width as f32, size.height as f32);

        let backgrounds: Vec<(glow::NativeTexture, Vec2)> = BACKGROUNDS
            .iter()
            .map(|bytes| {
                let image = image::load_from_memory(bytes)
                    .expect("failed to decode sandbox background")
                    .to_rgba8();
                let image = image::imageops::flip_vertical(&image);
                let tex_size = vec2(image.width() as f32, image.height() as f32);
                let tex = unsafe {
                    upload_rgba8(&gl, image.width() as i32, image.height() as i32, image.as_raw())
                };
                (tex, tex_size)
            })
            .collect();

        let bg_index = std::env::var("SPARK_GLASS_BG")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|i| i % backgrounds.len())
            .unwrap_or(0);
        renderer.draw_backdrop(&gl, backgrounds[bg_index].0, backgrounds[bg_index].1);

        let showcase = match std::env::var("SPARK_GLASS_SCENE").as_deref() {
            Ok("goosic_full_player") => ShowcaseScene::GoosicFullPlayer,
            Ok("goosic_preset_gallery") => ShowcaseScene::GoosicPresetGallery,
            Ok("classic_reference") => ShowcaseScene::ClassicReference,
            _ => ShowcaseScene::GoosicShell,
        };
        let dark_mode = std::env::var("SPARK_GLASS_DARK").as_deref() != Ok("0");
        let tint = std::env::var("SPARK_GLASS_TINT")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .map(|v| v.clamp(0.0, 1.0))
            .unwrap_or(1.0);
        let scale = std::env::var("SPARK_GLASS_SCALE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .map(|v| v.max(1.0))
            .unwrap_or(1.0);
        let reduced_transparency = std::env::var("SPARK_GLASS_RT").as_deref() == Ok("1");
        let mut scene = build_showcase_scene(
            showcase,
            size.width as f32,
            size.height as f32,
            dark_mode,
            tint,
            scale,
        );
        scene.reduced_transparency = reduced_transparency;

        let mut app_state = AppState {
            window,
            gl_surface,
            gl_context,
            gl,
            renderer: Some(renderer),
            backgrounds,
            bg_index,
            showcase,
            dark_mode,
            tint,
            scale,
            reduced_transparency,
            scene,
            cursor_pos: None,
            dragging: None,
            frame: 0,
        };
        app_state.update_title();
        if let Ok(path) = std::env::var("SPARK_GLASS_SANDBOX_CAPTURE") {
            if let Some(renderer) = app_state.renderer.as_mut() {
                for _ in 0..5 {
                    app_state.scene.frame += 1;
                    app_state.frame += 1;
                    renderer.render(&app_state.gl, &app_state.scene);
                }
                renderer.present(&app_state.gl, size.width as i32, size.height as i32);
                capture_png(&app_state.gl, size.width, size.height, &path);
                app_state.cleanup();
                event_loop.exit();
                return;
            }
        }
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
                state
                    .gl_surface
                    .resize(&state.gl_context, NonZeroU32::new(size.width).unwrap(), NonZeroU32::new(size.height).unwrap());
                if let Some(renderer) = state.renderer.as_mut() {
                    renderer.resize_if_needed(&state.gl, size.width as f32, size.height as f32);
                    let (bg, bg_size) = state.backgrounds[state.bg_index];
                    renderer.draw_backdrop(&state.gl, bg, bg_size);
                }
                state.rebuild_scene();
                state.window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let pos = vec2(position.x as f32, position.y as f32);
                state.cursor_pos = Some(pos);
                if let Some((idx, offset)) = state.dragging {
                    let next_center = pos + offset;
                    let geometry = state.scene.surfaces[idx].geometry.with_center(next_center);
                    state.scene.surfaces[idx].geometry = geometry;
                }
                state.update_interactions();
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(pos) = state.cursor_pos
                    && let Some(idx) = state.scene.surface_at(pos)
                {
                    state.scene.bring_to_front(idx);
                    let top = state.scene.surfaces.len() - 1;
                    let offset = state.scene.surfaces[top].geometry.center() - pos;
                    state.dragging = Some((top, offset));
                    state.update_interactions();
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                state.dragging = None;
                state.update_interactions();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let mut changed = false;
                match event.logical_key.as_ref() {
                    Key::Character("1") => {
                        state.showcase = ShowcaseScene::GoosicShell;
                        changed = true;
                    }
                    Key::Character("2") => {
                        state.showcase = ShowcaseScene::GoosicFullPlayer;
                        changed = true;
                    }
                    Key::Character("3") => {
                        state.showcase = ShowcaseScene::GoosicPresetGallery;
                        changed = true;
                    }
                    Key::Character("4") => {
                        state.showcase = ShowcaseScene::ClassicReference;
                        changed = true;
                    }
                    Key::Character("[") => {
                        state.showcase = state.showcase.prev();
                        changed = true;
                    }
                    Key::Character("]") => {
                        state.showcase = state.showcase.next();
                        changed = true;
                    }
                    Key::Character("d" | "D") => {
                        state.dark_mode = !state.dark_mode;
                        changed = true;
                    }
                    Key::Character("c" | "C") => {
                        state.tint = if state.tint > 0.5 { 0.0 } else { 1.0 };
                        changed = true;
                    }
                    Key::Character("=" | "+") | Key::Named(NamedKey::ArrowUp) => {
                        state.tint = (state.tint + 0.1).min(1.0);
                        changed = true;
                    }
                    Key::Character("-") | Key::Named(NamedKey::ArrowDown) => {
                        state.tint = (state.tint - 0.1).max(0.0);
                        changed = true;
                    }
                    Key::Character("b" | "B") => {
                        state.bg_index = (state.bg_index + 1) % state.backgrounds.len();
                        if let Some(renderer) = state.renderer.as_ref() {
                            let (bg, bg_size) = state.backgrounds[state.bg_index];
                            renderer.draw_backdrop(&state.gl, bg, bg_size);
                        }
                        state.update_title();
                    }
                    Key::Character("r" | "R") => {
                        state.reduced_transparency = !state.reduced_transparency;
                        changed = true;
                    }
                    Key::Named(NamedKey::Escape) => {
                        state.cleanup();
                        event_loop.exit();
                        return;
                    }
                    _ => {}
                }
                if changed {
                    state.rebuild_scene();
                }
            }
            WindowEvent::RedrawRequested => {
                state.scene.frame += 1;
                state.frame += 1;
                if let Some(renderer) = state.renderer.as_mut() {
                    renderer.render(&state.gl, &state.scene);
                    let size = state.window.inner_size();
                    renderer.present(&state.gl, size.width as i32, size.height as i32);

                    if let Ok(path) = std::env::var("SPARK_GLASS_SANDBOX_CAPTURE")
                        && state.frame == 5
                    {
                        capture_png(&state.gl, size.width, size.height, &path);
                        state.cleanup();
                        event_loop.exit();
                        return;
                    }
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

fn capture_png(gl: &glow::Context, width: u32, height: u32, path: &str) {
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
        .expect("failed to write sandbox capture PNG");
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("event loop error");
}
