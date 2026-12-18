//! Native GTK4 controls composited in a `gtk::Overlay` over Goosic's
//! `ShowcaseScene::GoosicShell` rendered by SparkGlass inside `GtkGLArea`.
//!
//! Exercises the GL state isolation contract while letting you interact with
//! real GTK4 widgets (sidebar nav, search entry, Dark/Light & Clear/Tinted
//! controls inside the center card, and transport buttons inside the bottom
//! player pill).
//!
//! Run with: `cargo run --example gtk_glarea_overlay`

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{BACKGROUNDS, ShowcaseScene, build_showcase_scene};
use glow::HasContext;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, Entry, GLArea, Label, Orientation,
    Overlay, Scale, ToggleButton,
};
use spark_glass::{GlGlassRenderer, glam, upload_rgba8};

const APP_ID: &str = "org.analogicgoose.sparkglass.GtkGlAreaOverlaySandbox";

struct GlState {
    gl: glow::Context,
    renderer: Option<GlGlassRenderer>,
    background: glow::NativeTexture,
    background_size: glam::Vec2,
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

fn build_ui(app: &Application) {
    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);

    let dark_mode = Rc::new(Cell::new(true));
    let tint = Rc::new(Cell::new(1.0_f32));
    let state: Rc<RefCell<Option<GlState>>> = Rc::new(RefCell::new(None));

    let render_state = state.clone();
    let render_dark = dark_mode.clone();
    let render_tint = tint.clone();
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
            let image = image::load_from_memory(BACKGROUNDS[0])
                .expect("failed to decode background")
                .to_rgba8();
            let image = image::imageops::flip_vertical(&image);
            let background_size = glam::vec2(image.width() as f32, image.height() as f32);
            let background = unsafe {
                upload_rgba8(&gl, image.width() as i32, image.height() as i32, image.as_raw())
            };
            GlState {
                gl,
                renderer: Some(renderer),
                background,
                background_size,
            }
        });

        if let Some(renderer) = state.renderer.as_mut() {
            renderer.resize_if_needed(&state.gl, width, height);
            renderer.draw_backdrop(&state.gl, state.background, state.background_size);
            let scene = build_showcase_scene(
                ShowcaseScene::GoosicShell,
                width,
                height,
                render_dark.get(),
                render_tint.get(),
                scale,
            );
            renderer.render(&state.gl, &scene);
            renderer.present(&state.gl, width as i32, height as i32);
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
                gl_state.gl.delete_texture(gl_state.background);
            }
        }
    });

    let redraw_area = gl_area.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
        redraw_area.queue_render();
        gtk4::glib::ControlFlow::Continue
    });

    let root = GtkBox::new(Orientation::Horizontal, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Left sidebar controls (aligned to the 240px GlassPreset::Sidebar).
    let sidebar = GtkBox::new(Orientation::Vertical, 10);
    sidebar.set_size_request(240, -1);
    sidebar.set_margin_start(20);
    sidebar.set_margin_end(20);
    sidebar.set_margin_top(28);
    let brand = Label::new(Some("Goosic"));
    brand.add_css_class("title-2");
    brand.set_halign(gtk4::Align::Start);
    sidebar.append(&brand);
    for item in ["Home", "Library", "Search", "Settings"] {
        let btn = Button::with_label(item);
        btn.set_halign(gtk4::Align::Fill);
        sidebar.append(&btn);
    }

    // Content column overlays (Search pill, Center card, Bottom player pill).
    let content = GtkBox::new(Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);

    let search = Entry::new();
    search.set_placeholder_text(Some("Search songs, artists, albums..."));
    search.set_size_request(320, -1);
    search.set_halign(gtk4::Align::Center);
    search.set_margin_top(26);
    content.append(&search);

    let card_controls = GtkBox::new(Orientation::Vertical, 12);
    card_controls.set_halign(gtk4::Align::Center);
    card_controls.set_valign(gtk4::Align::Center);
    card_controls.set_vexpand(true);
    let card_title = Label::new(Some("SparkGlass Native GTK4 Overlay"));
    card_title.add_css_class("title-3");
    let dark_btn = ToggleButton::with_label("Dark Mode");
    dark_btn.set_active(true);
    let d = dark_mode.clone();
    dark_btn.connect_toggled(move |btn| {
        let active = btn.is_active();
        btn.set_label(if active { "Dark Mode" } else { "Light Mode" });
        d.set(active);
    });
    let tint_scale = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.05);
    tint_scale.set_value(1.0);
    tint_scale.set_size_request(220, -1);
    let t = tint.clone();
    tint_scale.connect_value_changed(move |s| {
        t.set(s.value() as f32);
    });
    card_controls.append(&card_title);
    card_controls.append(&dark_btn);
    card_controls.append(&Label::new(Some("Clear <-> Tinted")));
    card_controls.append(&tint_scale);
    content.append(&card_controls);

    let player_row = GtkBox::new(Orientation::Horizontal, 12);
    player_row.set_halign(gtk4::Align::Center);
    player_row.set_margin_bottom(42);
    player_row.append(&Label::new(Some("Now Playing — Goosic Glass")));
    player_row.append(&Button::with_label("Prev"));
    player_row.append(&Button::with_label("Play"));
    player_row.append(&Button::with_label("Next"));
    content.append(&player_row);

    root.append(&sidebar);
    root.append(&content);

    let overlay = Overlay::new();
    overlay.set_child(Some(&gl_area));
    overlay.add_overlay(&root);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("SparkGlass — Native GTK4 Overlay over Goosic Shell")
        .default_width(1280)
        .default_height(800)
        .child(&overlay)
        .build();
    window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[]);
}
