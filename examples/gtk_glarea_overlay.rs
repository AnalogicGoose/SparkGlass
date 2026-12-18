//! Native GTK4 controls composited in a `gtk::Overlay` over Goosic's
//! `ShowcaseScene::GoosicShell` rendered by SparkGlass inside `GtkGLArea`,
//! styled with GoosicReborn's monochrome glass design language.
//!
//! Run with: `cargo run --example gtk_glarea_overlay --features test-features`

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{BACKGROUNDS, ShowcaseScene, build_showcase_scene};
use glow::HasContext;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Entry, GLArea, Image,
    Label, Orientation, Overlay, Scale, Separator, Switch, ToggleButton, gdk,
};
use spark_glass::{GlGlassRenderer, glam, upload_rgba8};

const APP_ID: &str = "org.analogicgoose.sparkglass.GtkGlAreaOverlaySandbox";
const GOOSIC_CSS: &str = include_str!("common/goosic_gtk.css");

struct GlState {
    gl: glow::Context,
    renderer: Option<GlGlassRenderer>,
    backgrounds: Vec<(glow::NativeTexture, glam::Vec2)>,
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

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(GOOSIC_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn nav_button(icon_name: &str, title: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 10);
    let icon = Image::from_icon_name(icon_name);
    icon.set_pixel_size(15);
    let label = Label::new(Some(title));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.append(&icon);
    row.append(&label);
    let btn = Button::new();
    btn.set_child(Some(&row));
    btn.add_css_class("sg-nav-btn");
    btn
}

fn build_ui(app: &Application) {
    load_css();

    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);

    let dark_mode = Rc::new(Cell::new(true));
    let tint = Rc::new(Cell::new(1.0_f32));
    let bg_index = Rc::new(Cell::new(0usize));
    let reduced_transparency = Rc::new(Cell::new(false));
    let state: Rc<RefCell<Option<GlState>>> = Rc::new(RefCell::new(None));

    let render_state = state.clone();
    let r_dark = dark_mode.clone();
    let r_tint = tint.clone();
    let r_bg = bg_index.clone();
    let r_rt = reduced_transparency.clone();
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
            }
        });

        if let Some(renderer) = state.renderer.as_mut() {
            renderer.resize_if_needed(&state.gl, width, height);
            let (bg, bg_size) = state.backgrounds[r_bg.get()];
            renderer.draw_backdrop(&state.gl, bg, bg_size);
            let mut scene = build_showcase_scene(
                ShowcaseScene::GoosicShell,
                width,
                height,
                r_dark.get(),
                r_tint.get(),
                scale,
            );
            scene.reduced_transparency = r_rt.get();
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

    let root = GtkBox::new(Orientation::Horizontal, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    // 1. Left Sidebar (240px wide).
    let sidebar = GtkBox::new(Orientation::Vertical, 6);
    sidebar.set_size_request(240, -1);
    sidebar.add_css_class("sg-sidebar");

    let brand = Label::new(Some("Goosic"));
    brand.set_xalign(0.0);
    brand.add_css_class("sg-brand");
    sidebar.append(&brand);

    let discover = Label::new(Some("DISCOVER"));
    discover.set_xalign(0.0);
    discover.add_css_class("sg-section");
    sidebar.append(&discover);

    let nav_specs = [
        ("go-home-symbolic", "Home", false),
        ("system-search-symbolic", "Search", false),
        ("library-music-symbolic", "Library", false),
        ("preferences-desktop-theme-symbolic", "Appearance", true),
        ("emblem-system-symbolic", "Settings", false),
    ];
    let nav_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    for (idx, (icon, label, active)) in nav_specs.iter().enumerate() {
        if idx == 2 {
            let lib = Label::new(Some("LIBRARY"));
            lib.set_xalign(0.0);
            lib.add_css_class("sg-section");
            sidebar.append(&lib);
        }
        let btn = nav_button(icon, label);
        if *active {
            btn.add_css_class("sg-active");
        }
        let btns_ref = nav_buttons.clone();
        btn.connect_clicked(move |clicked| {
            for b in btns_ref.borrow().iter() {
                b.remove_css_class("sg-active");
            }
            clicked.add_css_class("sg-active");
        });
        sidebar.append(&btn);
        nav_buttons.borrow_mut().push(btn);
    }

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar.append(&spacer);

    let div = Separator::new(Orientation::Horizontal);
    div.add_css_class("sg-divider");
    sidebar.append(&div);

    let account = GtkBox::new(Orientation::Horizontal, 10);
    account.add_css_class("sg-account-row");
    let avatar = Label::new(Some("AG"));
    avatar.add_css_class("sg-account-avatar");
    avatar.set_halign(gtk4::Align::Center);
    avatar.set_valign(gtk4::Align::Center);
    let acct_text = GtkBox::new(Orientation::Vertical, 1);
    let acct_name = Label::new(Some("Analogic Goose"));
    acct_name.set_xalign(0.0);
    acct_name.add_css_class("sg-account-name");
    let acct_sub = Label::new(Some("SparkGlass Native"));
    acct_sub.set_xalign(0.0);
    acct_sub.add_css_class("sg-secondary");
    acct_text.append(&acct_name);
    acct_text.append(&acct_sub);
    account.append(&avatar);
    account.append(&acct_text);
    sidebar.append(&account);

    // 2. Content Overlay (SearchPill, 2 Circle buttons, Center Appearance Card, PlayerPill).
    let content = Overlay::new();
    content.set_hexpand(true);
    content.set_vexpand(true);

    let search_pill = GtkBox::new(Orientation::Horizontal, 8);
    search_pill.set_size_request(360, 44);
    search_pill.set_halign(gtk4::Align::Center);
    search_pill.set_valign(gtk4::Align::Start);
    search_pill.set_margin_top(24);
    search_pill.add_css_class("sg-search-pill");
    let search_icon = Image::from_icon_name("system-search-symbolic");
    search_icon.set_pixel_size(15);
    let search_entry = Entry::new();
    search_entry.set_placeholder_text(Some("Search songs, artists, albums..."));
    search_entry.set_hexpand(true);
    search_entry.add_css_class("sg-search-entry");
    search_pill.append(&search_icon);
    search_pill.append(&search_entry);
    content.add_overlay(&search_pill);

    let theme_circle = Button::from_icon_name("weather-clear-night-symbolic");
    theme_circle.set_size_request(40, 40);
    theme_circle.set_halign(gtk4::Align::End);
    theme_circle.set_valign(gtk4::Align::Start);
    theme_circle.set_margin_top(26);
    theme_circle.set_margin_end(68);
    theme_circle.add_css_class("sg-circle-btn");
    content.add_overlay(&theme_circle);

    let bg_circle = Button::from_icon_name("image-x-generic-symbolic");
    bg_circle.set_size_request(40, 40);
    bg_circle.set_halign(gtk4::Align::End);
    bg_circle.set_valign(gtk4::Align::Start);
    bg_circle.set_margin_top(26);
    bg_circle.set_margin_end(16);
    bg_circle.add_css_class("sg-circle-btn");
    let b_ref = bg_index.clone();
    bg_circle.connect_clicked(move |_| {
        b_ref.set((b_ref.get() + 1) % BACKGROUNDS.len());
    });
    content.add_overlay(&bg_circle);

    // Center Card: Goosic Settings > Appearance & Liquid Glass.
    let card = GtkBox::new(Orientation::Vertical, 12);
    card.set_size_request(460, 260);
    card.set_halign(gtk4::Align::Center);
    card.set_valign(gtk4::Align::Center);
    card.add_css_class("sg-card");

    let card_title = Label::new(Some("Appearance"));
    card_title.set_xalign(0.0);
    card_title.add_css_class("sg-card-title");
    card.append(&card_title);

    let seg = GtkBox::new(Orientation::Horizontal, 4);
    seg.add_css_class("sg-segmented");
    seg.set_homogeneous(true);
    let dark_btn = ToggleButton::with_label("Dark");
    let light_btn = ToggleButton::with_label("Light");
    dark_btn.set_active(true);
    seg.append(&dark_btn);
    seg.append(&light_btn);
    card.append(&seg);

    let div2 = Separator::new(Orientation::Horizontal);
    div2.add_css_class("sg-divider");
    card.append(&div2);

    let lg_row = GtkBox::new(Orientation::Horizontal, 0);
    let lg_lbl = Label::new(Some("Liquid Glass"));
    lg_lbl.set_xalign(0.0);
    lg_lbl.set_hexpand(true);
    lg_lbl.add_css_class("sg-metric-val");
    let lg_pct = Label::new(Some("100%"));
    lg_pct.add_css_class("sg-secondary");
    lg_row.append(&lg_lbl);
    lg_row.append(&lg_pct);
    card.append(&lg_row);

    let slider_row = GtkBox::new(Orientation::Horizontal, 10);
    let clear_lbl = Label::new(Some("Clear"));
    clear_lbl.add_css_class("sg-tertiary");
    let tint_scale = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.02);
    tint_scale.set_value(1.0);
    tint_scale.set_hexpand(true);
    tint_scale.add_css_class("sg-slider");
    let tinted_lbl = Label::new(Some("Tinted"));
    tinted_lbl.add_css_class("sg-tertiary");
    slider_row.append(&clear_lbl);
    slider_row.append(&tint_scale);
    slider_row.append(&tinted_lbl);
    card.append(&slider_row);

    let rt_row = GtkBox::new(Orientation::Horizontal, 8);
    let rt_lbl = Label::new(Some("Reduced Transparency"));
    rt_lbl.set_xalign(0.0);
    rt_lbl.set_hexpand(true);
    rt_lbl.add_css_class("sg-secondary");
    let rt_switch = Switch::new();
    rt_switch.add_css_class("sg-switch");
    rt_switch.set_valign(gtk4::Align::Center);
    let rt_ref = reduced_transparency.clone();
    rt_switch.connect_state_set(move |_, active| {
        rt_ref.set(active);
        gtk4::glib::Propagation::Proceed
    });
    rt_row.append(&rt_lbl);
    rt_row.append(&rt_switch);
    card.append(&rt_row);
    content.add_overlay(&card);

    // Bottom Player Pill (560x68).
    let player = GtkBox::new(Orientation::Horizontal, 14);
    player.set_size_request(560, 68);
    player.set_halign(gtk4::Align::Center);
    player.set_valign(gtk4::Align::End);
    player.set_margin_bottom(28);
    player.add_css_class("sg-player-pill");

    let art = Image::from_icon_name("audio-x-generic-symbolic");
    art.set_pixel_size(18);
    art.add_css_class("sg-art-badge");
    art.set_valign(gtk4::Align::Center);

    let track_box = GtkBox::new(Orientation::Vertical, 3);
    track_box.set_hexpand(true);
    track_box.set_valign(gtk4::Align::Center);
    let title = Label::new(Some("Glass Resonance"));
    title.set_xalign(0.0);
    title.add_css_class("sg-player-title");
    let artist = Label::new(Some("Goosic — GTK4 Native Overlay"));
    artist.set_xalign(0.0);
    artist.add_css_class("sg-player-artist");
    artist.add_css_class("sg-secondary");
    let progress = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.01);
    progress.set_value(0.52);
    progress.add_css_class("sg-progress");
    track_box.append(&title);
    track_box.append(&artist);
    track_box.append(&progress);

    let prev = Button::from_icon_name("media-skip-backward-symbolic");
    prev.add_css_class("sg-transport-btn");
    prev.set_valign(gtk4::Align::Center);
    let playing = Rc::new(Cell::new(true));
    let play = Button::from_icon_name("media-playback-pause-symbolic");
    play.add_css_class("sg-play-btn");
    play.set_valign(gtk4::Align::Center);
    let pl = playing.clone();
    play.connect_clicked(move |b| {
        let next = !pl.get();
        pl.set(next);
        b.set_icon_name(if next {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        });
    });
    let next = Button::from_icon_name("media-skip-forward-symbolic");
    next.add_css_class("sg-transport-btn");
    next.set_valign(gtk4::Align::Center);

    player.append(&art);
    player.append(&track_box);
    player.append(&prev);
    player.append(&play);
    player.append(&next);
    content.add_overlay(&player);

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
    window.add_css_class("sg-window");

    // Synchronize dark/light appearance across window CSS class, segmented pill, and quick toggle.
    let syncing = Rc::new(Cell::new(false));
    let apply_dark = {
        let dark_mode = dark_mode.clone();
        let syncing = syncing.clone();
        let dark_btn = dark_btn.clone();
        let light_btn = light_btn.clone();
        let theme_circle = theme_circle.clone();
        let window = window.clone();
        move |dark: bool| {
            dark_mode.set(dark);
            syncing.set(true);
            dark_btn.set_active(dark);
            light_btn.set_active(!dark);
            theme_circle.set_icon_name(if dark {
                "weather-clear-night-symbolic"
            } else {
                "weather-clear-symbolic"
            });
            if dark {
                window.remove_css_class("sg-light");
            } else {
                window.add_css_class("sg-light");
            }
            syncing.set(false);
        }
    };

    let s = syncing.clone();
    let ad = apply_dark.clone();
    dark_btn.connect_toggled(move |b| {
        if !s.get() && b.is_active() {
            ad(true);
        }
    });
    let s = syncing.clone();
    let ad = apply_dark.clone();
    light_btn.connect_toggled(move |b| {
        if !s.get() && b.is_active() {
            ad(false);
        }
    });
    let d_ref = dark_mode.clone();
    let ad = apply_dark.clone();
    theme_circle.connect_clicked(move |_| ad(!d_ref.get()));

    let t_ref = tint.clone();
    let pct_ref = lg_pct.clone();
    tint_scale.connect_value_changed(move |scale| {
        let v = scale.value() as f32;
        t_ref.set(v);
        pct_ref.set_text(&format!("{:.0}%", v * 100.0));
    });

    window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[]);
}
