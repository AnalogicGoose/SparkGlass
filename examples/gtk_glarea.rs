//! Phase 5 proof: SparkGlass embedded inside a real GTK4 `GtkGLArea`.
//!
//! Starts in `ShowcaseScene::GoosicShell` (dark, tinted, 1x scale). When
//! `SPARK_GLASS_SANDBOX_CAPTURE` is set, mounts a bare `GLArea` and writes a
//! capture on frame 5 (byte-identical to `sandbox` and `ffi_smoke`). When run
//! interactively, overlays native GTK4 controls to switch scenes, toggle
//! Dark/Light, adjust the Goosic Clear <-> Tinted slider, cycle backgrounds,
//! and toggle Reduced Transparency.
//!
//! Run with: `cargo run --example gtk_glarea`

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{BACKGROUNDS, ShowcaseScene, build_showcase_scene};
use glow::HasContext;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, DropDown, GLArea, Label, Orientation,
    Overlay, Scale, StringList, Switch, ToggleButton,
};
use spark_glass::{GlGlassRenderer, glam, upload_rgba8};

const APP_ID: &str = "org.analogicgoose.sparkglass.GtkGlAreaSandbox";

struct GlState {
    gl: glow::Context,
    renderer: Option<GlGlassRenderer>,
    backgrounds: Vec<(glow::NativeTexture, glam::Vec2)>,
    frame: u64,
}

#[derive(Clone)]
struct UiParams {
    showcase: Rc<Cell<ShowcaseScene>>,
    dark_mode: Rc<Cell<bool>>,
    tint: Rc<Cell<f32>>,
    bg_index: Rc<Cell<usize>>,
    reduced_transparency: Rc<Cell<bool>>,
}

impl Default for UiParams {
    fn default() -> Self {
        Self {
            showcase: Rc::new(Cell::new(ShowcaseScene::GoosicShell)),
            dark_mode: Rc::new(Cell::new(true)),
            tint: Rc::new(Cell::new(1.0)),
            bg_index: Rc::new(Cell::new(0)),
            reduced_transparency: Rc::new(Cell::new(false)),
        }
    }
}

fn capture_png(gl: &glow::Context, width: i32, height: i32, path: &str) {
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    unsafe {
        gl.read_pixels(
            0,
            0,
            width,
            height,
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
    image::save_buffer(path, &flipped, width as u32, height as u32, image::ColorType::Rgba8)
        .expect("failed to write capture PNG");
}

struct GlLoader {
    _egl: libloading::Library,
    get_proc_address: unsafe extern "C" fn(*const std::os::raw::c_char) -> *const std::ffi::c_void,
}

impl GlLoader {
    fn load() -> Self {
        let egl = unsafe { libloading::Library::new("libEGL.so.1") }.expect("libEGL.so.1 not found");
        let get_proc_address = *unsafe {
            egl.get::<unsafe extern "C" fn(*const std::os::raw::c_char) -> *const std::ffi::c_void>(
                b"eglGetProcAddress\0",
            )
        }
        .expect("eglGetProcAddress not found in libEGL");
        Self {
            _egl: egl,
            get_proc_address,
        }
    }

    fn get(&self, name: &str) -> *const std::ffi::c_void {
        let Ok(cname) = std::ffi::CString::new(name) else {
            return std::ptr::null();
        };
        unsafe { (self.get_proc_address)(cname.as_ptr()) }
    }
}

fn build_controls(params: &UiParams) -> GtkBox {
    let bar = GtkBox::new(Orientation::Horizontal, 10);
    bar.set_halign(gtk4::Align::Center);
    bar.set_valign(gtk4::Align::Start);
    bar.set_margin_top(16);

    let scene_names: Vec<&str> = ShowcaseScene::ALL.iter().map(|s| s.label()).collect();
    let dropdown = DropDown::new(Some(StringList::new(&scene_names)), gtk4::Expression::NONE);
    let p = params.clone();
    dropdown.connect_selected_notify(move |dd| {
        if let Some(&scene) = ShowcaseScene::ALL.get(dd.selected() as usize) {
            p.showcase.set(scene);
        }
    });

    let dark_btn = ToggleButton::with_label("Dark");
    dark_btn.set_active(true);
    let p = params.clone();
    dark_btn.connect_toggled(move |btn| {
        let dark = btn.is_active();
        btn.set_label(if dark { "Dark" } else { "Light" });
        p.dark_mode.set(dark);
    });

    let tint_label = Label::new(Some("Tint"));
    let tint_scale = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.05);
    tint_scale.set_value(1.0);
    tint_scale.set_size_request(140, -1);
    let p = params.clone();
    tint_scale.connect_value_changed(move |scale| {
        p.tint.set(scale.value() as f32);
    });

    let bg_btn = Button::with_label("Bg 1/4");
    let p = params.clone();
    bg_btn.connect_clicked(move |btn| {
        let next = (p.bg_index.get() + 1) % BACKGROUNDS.len();
        p.bg_index.set(next);
        btn.set_label(&format!("Bg {}/{}", next + 1, BACKGROUNDS.len()));
    });

    let rt_label = Label::new(Some("RT"));
    let rt_switch = Switch::new();
    rt_switch.set_valign(gtk4::Align::Center);
    let p = params.clone();
    rt_switch.connect_state_set(move |_, active| {
        p.reduced_transparency.set(active);
        gtk4::glib::Propagation::Proceed
    });

    bar.append(&dropdown);
    bar.append(&dark_btn);
    bar.append(&tint_label);
    bar.append(&tint_scale);
    bar.append(&bg_btn);
    bar.append(&rt_label);
    bar.append(&rt_switch);
    bar
}

fn build_ui(app: &Application) {
    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);

    let capture_mode = std::env::var_os("SPARK_GLASS_SANDBOX_CAPTURE").is_some();
    let params = UiParams::default();
    let state: Rc<RefCell<Option<GlState>>> = Rc::new(RefCell::new(None));

    let render_state = state.clone();
    let render_params = params.clone();
    gl_area.connect_render(move |area, _gdk_context| {
        let scale = area.scale_factor().max(1) as f32;
        let width = area.width() as f32 * scale;
        let height = area.height() as f32 * scale;
        if width <= 0.0 || height <= 0.0 {
            return gtk4::glib::Propagation::Stop;
        }

        let mut state = render_state.borrow_mut();
        let state = state.get_or_insert_with(|| {
            let loader = GlLoader::load();
            let gl = unsafe { glow::Context::from_loader_function(|name| loader.get(name)) };
            let renderer = GlGlassRenderer::new(&gl, width, height);
            let backgrounds = BACKGROUNDS
                .iter()
                .map(|bytes| {
                    let image = image::load_from_memory(bytes)
                        .expect("failed to decode background")
                        .to_rgba8();
                    let image = image::imageops::flip_vertical(&image);
                    let size = glam::vec2(image.width() as f32, image.height() as f32);
                    let tex = unsafe {
                        upload_rgba8(&gl, image.width() as i32, image.height() as i32, image.as_raw())
                    };
                    (tex, size)
                })
                .collect();
            GlState {
                gl,
                renderer: Some(renderer),
                backgrounds,
                frame: 0,
            }
        });

        state.frame += 1;
        if let Some(renderer) = state.renderer.as_mut() {
            renderer.resize_if_needed(&state.gl, width, height);
            let (bg, bg_size) = state.backgrounds[render_params.bg_index.get()];
            renderer.draw_backdrop(&state.gl, bg, bg_size);

            let scene_scale = if capture_mode { 1.0 } else { scale };
            let mut scene = build_showcase_scene(
                render_params.showcase.get(),
                width,
                height,
                render_params.dark_mode.get(),
                render_params.tint.get(),
                scene_scale,
            );
            scene.reduced_transparency = render_params.reduced_transparency.get();
            renderer.render(&state.gl, &scene);
            renderer.present(&state.gl, width as i32, height as i32);
        }

        if let Ok(path) = std::env::var("SPARK_GLASS_SANDBOX_CAPTURE")
            && state.frame == 5
        {
            capture_png(&state.gl, width as i32, height as i32, &path);
            std::process::exit(0);
        }

        gtk4::glib::Propagation::Stop
    });

    let unrealize_state = state.clone();
    gl_area.connect_unrealize(move |area| {
        area.make_current();
        if let Some(mut gl_state) = unrealize_state.borrow_mut().take()
            && let Some(renderer) = gl_state.renderer.take()
        {
            unsafe {
                renderer.destroy(&gl_state.gl);
                for (tex, _) in gl_state.backgrounds.drain(..) {
                    gl_state.gl.delete_texture(tex);
                }
            }
        }
    });

    let redraw_area = gl_area.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
        redraw_area.queue_render();
        gtk4::glib::ControlFlow::Continue
    });

    let window = if capture_mode {
        ApplicationWindow::builder()
            .application(app)
            .title("SparkGlass — GTK4 GtkGLArea integration")
            .default_width(1280)
            .default_height(800)
            .child(&gl_area)
            .build()
    } else {
        let overlay = Overlay::new();
        overlay.set_child(Some(&gl_area));
        overlay.add_overlay(&build_controls(&params));
        ApplicationWindow::builder()
            .application(app)
            .title("SparkGlass — GTK4 Goosic Glass Sandbox")
            .default_width(1280)
            .default_height(800)
            .child(&overlay)
            .build()
    };
    window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[]);
}
