//! Phase 5 proof: SparkGlass embedded inside a real GTK4 `GtkGLArea`, styled
//! with GoosicReborn's monochrome glass design philosophy.
//!
//! Starts in `ShowcaseScene::GoosicShell` (dark, tinted). When
//! `SPARK_GLASS_SANDBOX_CAPTURE` is set, mounts a bare `GLArea` and writes a
//! capture on frame 5 (byte-identical to `sandbox` and `ffi_smoke`). When run
//! interactively, overlays borderless Goosic-styled GTK4 controls directly
//! inside each SparkGlass surface.
//!
//! Run with: `cargo run --example gtk_glarea --features test-features`

mod common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::{BACKGROUNDS, ShowcaseScene, build_showcase_scene};
use glow::HasContext;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Entry, GLArea, Grid,
    Image, Label, Orientation, Overlay, Scale, Separator, Switch, ToggleButton, gdk,
};
use spark_glass::{GlGlassRenderer, GlassPreset, GlassStyle, glam, preset_with_tint, upload_rgba8};

const APP_ID: &str = "org.analogicgoose.sparkglass.GtkGlAreaSandbox";
const GOOSIC_CSS: &str = include_str!("common/goosic_gtk.css");

struct GlState {
    gl: glow::Context,
    renderer: Option<GlGlassRenderer>,
    backgrounds: Vec<(glow::NativeTexture, glam::Vec2)>,
    frame: u64,
}

#[derive(Clone)]
struct UiState {
    showcase: Rc<Cell<ShowcaseScene>>,
    dark_mode: Rc<Cell<bool>>,
    tint: Rc<Cell<f32>>,
    bg_index: Rc<Cell<usize>>,
    reduced_transparency: Rc<Cell<bool>>,
    playing: Rc<Cell<bool>>,
    syncing: Rc<Cell<bool>>,
    listeners: Rc<RefCell<Vec<Box<dyn Fn()>>>>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            showcase: Rc::new(Cell::new(ShowcaseScene::GoosicShell)),
            dark_mode: Rc::new(Cell::new(true)),
            tint: Rc::new(Cell::new(1.0)),
            bg_index: Rc::new(Cell::new(0)),
            reduced_transparency: Rc::new(Cell::new(false)),
            playing: Rc::new(Cell::new(true)),
            syncing: Rc::new(Cell::new(false)),
            listeners: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl UiState {
    fn subscribe(&self, f: impl Fn() + 'static) {
        self.listeners.borrow_mut().push(Box::new(f));
    }

    fn notify(&self) {
        self.syncing.set(true);
        for cb in self.listeners.borrow().iter() {
            cb();
        }
        self.syncing.set(false);
    }

    fn set_showcase(&self, scene: ShowcaseScene) {
        if self.showcase.replace(scene) != scene {
            self.notify();
        }
    }

    fn set_dark_mode(&self, dark: bool) {
        if self.dark_mode.replace(dark) != dark {
            self.notify();
        }
    }

    fn set_tint(&self, tint: f32) {
        let tint = tint.clamp(0.0, 1.0);
        if (self.tint.get() - tint).abs() > f32::EPSILON {
            self.tint.set(tint);
            self.notify();
        }
    }

    fn set_bg_index(&self, idx: usize) {
        let idx = idx % BACKGROUNDS.len();
        if self.bg_index.replace(idx) != idx {
            self.notify();
        }
    }

    fn cycle_bg(&self) {
        self.set_bg_index((self.bg_index.get() + 1) % BACKGROUNDS.len());
    }

    fn set_reduced_transparency(&self, rt: bool) {
        if self.reduced_transparency.replace(rt) != rt {
            self.notify();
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

fn section_label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("sg-section");
    label
}

fn build_shell_overlay(ui: &UiState) -> GtkBox {
    let root = GtkBox::new(Orientation::Horizontal, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    // 1. Left Sidebar (240px wide, aligned to GlassPreset::Sidebar).
    let sidebar = GtkBox::new(Orientation::Vertical, 6);
    sidebar.set_size_request(240, -1);
    sidebar.add_css_class("sg-sidebar");

    let brand = Label::new(Some("SparkGlass"));
    brand.set_xalign(0.0);
    brand.add_css_class("sg-brand");
    let sub = Label::new(Some("Liquid Glass Engine"));
    sub.set_xalign(0.0);
    sub.add_css_class("sg-secondary");
    sidebar.append(&brand);
    sidebar.append(&sub);

    sidebar.append(&section_label("SCENES"));
    let scene_items = [
        (ShowcaseScene::GoosicShell, "go-home-symbolic", "Goosic Shell"),
        (ShowcaseScene::GoosicFullPlayer, "audio-x-generic-symbolic", "Full Player"),
        (ShowcaseScene::GoosicPresetGallery, "view-grid-symbolic", "Preset Gallery"),
        (ShowcaseScene::ClassicReference, "applications-graphics-symbolic", "Classic Reference"),
    ];
    let mut scene_btns = Vec::new();
    for (scene_kind, icon, title) in scene_items {
        let btn = nav_button(icon, title);
        let u = ui.clone();
        btn.connect_clicked(move |_| u.set_showcase(scene_kind));
        sidebar.append(&btn);
        scene_btns.push((scene_kind, btn));
    }

    let div1 = Separator::new(Orientation::Horizontal);
    div1.add_css_class("sg-divider");
    sidebar.append(&div1);

    sidebar.append(&section_label("APPEARANCE"));
    let seg = GtkBox::new(Orientation::Horizontal, 4);
    seg.add_css_class("sg-segmented");
    seg.set_homogeneous(true);
    let dark_btn = ToggleButton::with_label("Dark");
    let light_btn = ToggleButton::with_label("Light");
    dark_btn.set_active(true);
    let u = ui.clone();
    dark_btn.connect_toggled(move |b| {
        if !u.syncing.get() && b.is_active() {
            u.set_dark_mode(true);
        }
    });
    let u = ui.clone();
    light_btn.connect_toggled(move |b| {
        if !u.syncing.get() && b.is_active() {
            u.set_dark_mode(false);
        }
    });
    seg.append(&dark_btn);
    seg.append(&light_btn);
    sidebar.append(&seg);

    sidebar.append(&section_label("LIQUID GLASS"));
    let tint_hdr = GtkBox::new(Orientation::Horizontal, 0);
    let clear_lbl = Label::new(Some("Clear"));
    clear_lbl.add_css_class("sg-tertiary");
    clear_lbl.set_xalign(0.0);
    clear_lbl.set_hexpand(true);
    let tint_pct = Label::new(Some("100%"));
    tint_pct.add_css_class("sg-secondary");
    let tinted_lbl = Label::new(Some("Tinted"));
    tinted_lbl.add_css_class("sg-tertiary");
    tinted_lbl.set_xalign(1.0);
    tinted_lbl.set_hexpand(true);
    tint_hdr.append(&clear_lbl);
    tint_hdr.append(&tint_pct);
    tint_hdr.append(&tinted_lbl);
    sidebar.append(&tint_hdr);

    let tint_slider = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.02);
    tint_slider.set_value(1.0);
    tint_slider.add_css_class("sg-slider");
    let u = ui.clone();
    tint_slider.connect_value_changed(move |s| {
        if !u.syncing.get() {
            u.set_tint(s.value() as f32);
        }
    });
    sidebar.append(&tint_slider);

    sidebar.append(&section_label("BACKDROP"));
    let bg_row = GtkBox::new(Orientation::Horizontal, 6);
    bg_row.set_homogeneous(true);
    let mut bg_btns = Vec::new();
    for i in 0..BACKGROUNDS.len() {
        let chip = Button::with_label(&format!("{}", i + 1));
        chip.add_css_class("sg-bg-chip");
        let u = ui.clone();
        chip.connect_clicked(move |_| u.set_bg_index(i));
        bg_row.append(&chip);
        bg_btns.push(chip);
    }
    sidebar.append(&bg_row);

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar.append(&spacer);

    let rt_row = GtkBox::new(Orientation::Horizontal, 8);
    let rt_lbl = Label::new(Some("Reduced Transparency"));
    rt_lbl.set_xalign(0.0);
    rt_lbl.set_hexpand(true);
    rt_lbl.add_css_class("sg-secondary");
    let rt_switch = Switch::new();
    rt_switch.add_css_class("sg-switch");
    rt_switch.set_valign(gtk4::Align::Center);
    let u = ui.clone();
    rt_switch.connect_state_set(move |_, active| {
        if !u.syncing.get() {
            u.set_reduced_transparency(active);
        }
        gtk4::glib::Propagation::Proceed
    });
    rt_row.append(&rt_lbl);
    rt_row.append(&rt_switch);
    sidebar.append(&rt_row);

    // 2. Right Content Area (SearchPill, Circle buttons, Center Card, Bottom PlayerPill).
    let content = Overlay::new();
    content.set_hexpand(true);
    content.set_vexpand(true);

    // Search pill at top center (360x44, y=24..68).
    let search_pill = GtkBox::new(Orientation::Horizontal, 8);
    search_pill.set_size_request(360, 44);
    search_pill.set_halign(gtk4::Align::Center);
    search_pill.set_valign(gtk4::Align::Start);
    search_pill.set_margin_top(24);
    search_pill.add_css_class("sg-search-pill");
    let search_icon = Image::from_icon_name("system-search-symbolic");
    search_icon.set_pixel_size(15);
    let search_entry = Entry::new();
    search_entry.set_placeholder_text(Some("Search SparkGlass presets..."));
    search_entry.set_hexpand(true);
    search_entry.add_css_class("sg-search-entry");
    search_pill.append(&search_icon);
    search_pill.append(&search_entry);
    content.add_overlay(&search_pill);

    // Top-right Circle 1: Dark/Light quick toggle (40x40, center at w-88, y=46).
    let theme_circle = Button::from_icon_name("weather-clear-night-symbolic");
    theme_circle.set_size_request(40, 40);
    theme_circle.set_halign(gtk4::Align::End);
    theme_circle.set_valign(gtk4::Align::Start);
    theme_circle.set_margin_top(26);
    theme_circle.set_margin_end(68);
    theme_circle.add_css_class("sg-circle-btn");
    theme_circle.set_tooltip_text(Some("Toggle Dark / Light appearance"));
    let u = ui.clone();
    theme_circle.connect_clicked(move |_| u.set_dark_mode(!u.dark_mode.get()));
    content.add_overlay(&theme_circle);

    // Top-right Circle 2: Cycle backdrop (40x40, center at w-36, y=46).
    let bg_circle = Button::from_icon_name("image-x-generic-symbolic");
    bg_circle.set_size_request(40, 40);
    bg_circle.set_halign(gtk4::Align::End);
    bg_circle.set_valign(gtk4::Align::Start);
    bg_circle.set_margin_top(26);
    bg_circle.set_margin_end(16);
    bg_circle.add_css_class("sg-circle-btn");
    bg_circle.set_tooltip_text(Some("Cycle backdrop"));
    let u = ui.clone();
    bg_circle.connect_clicked(move |_| u.cycle_bg());
    content.add_overlay(&bg_circle);

    // Center Card (460x260, centered).
    let card = GtkBox::new(Orientation::Vertical, 14);
    card.set_size_request(460, 260);
    card.set_halign(gtk4::Align::Center);
    card.set_valign(gtk4::Align::Center);
    card.add_css_class("sg-card");

    let card_title = Label::new(Some("Goosic Liquid Glass"));
    card_title.set_xalign(0.0);
    card_title.add_css_class("sg-card-title");
    let card_sub = Label::new(Some("Real-time glow GL/GLES renderer — live material telemetry"));
    card_sub.set_xalign(0.0);
    card_sub.add_css_class("sg-card-subtitle");
    card_sub.add_css_class("sg-secondary");
    card.append(&card_title);
    card.append(&card_sub);

    let card_div = Separator::new(Orientation::Horizontal);
    card_div.add_css_class("sg-divider");
    card.append(&card_div);

    let grid = Grid::new();
    grid.set_row_spacing(12);
    grid.set_column_spacing(22);
    grid.set_column_homogeneous(true);
    let make_metric = |col: i32, row: i32, key: &str| -> Label {
        let box_v = GtkBox::new(Orientation::Vertical, 2);
        let k = Label::new(Some(key));
        k.set_xalign(0.0);
        k.add_css_class("sg-metric-key");
        let v = Label::new(Some("-"));
        v.set_xalign(0.0);
        v.add_css_class("sg-metric-val");
        box_v.append(&k);
        box_v.append(&v);
        grid.attach(&box_v, col, row, 1, 1);
        v
    };
    let val_appearance = make_metric(0, 0, "APPEARANCE");
    let val_tint_pct = make_metric(1, 0, "LIQUID TINT");
    let val_frost = make_metric(0, 1, "FROST RADIUS");
    let val_opacity = make_metric(1, 1, "TINT OPACITY");
    let val_optics = make_metric(0, 2, "REFRACTION / DEPTH");
    let val_smoothing = make_metric(1, 2, "CARD SMOOTHING");
    card.append(&grid);
    content.add_overlay(&card);

    // Bottom Player Pill (560x68, center at h-62).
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
    let track_title = Label::new(Some("Midnight Refraction"));
    track_title.set_xalign(0.0);
    track_title.add_css_class("sg-player-title");
    let track_artist = Label::new(Some("Analogic Goose — SparkGlass"));
    track_artist.set_xalign(0.0);
    track_artist.add_css_class("sg-player-artist");
    track_artist.add_css_class("sg-secondary");
    let progress = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.01);
    progress.set_value(0.38);
    progress.add_css_class("sg-progress");
    track_box.append(&track_title);
    track_box.append(&track_artist);
    track_box.append(&progress);

    let prev_btn = Button::from_icon_name("media-skip-backward-symbolic");
    prev_btn.add_css_class("sg-transport-btn");
    prev_btn.set_valign(gtk4::Align::Center);
    let play_btn = Button::from_icon_name("media-playback-pause-symbolic");
    play_btn.add_css_class("sg-play-btn");
    play_btn.set_valign(gtk4::Align::Center);
    let u = ui.clone();
    play_btn.connect_clicked(move |_| {
        u.playing.set(!u.playing.get());
        u.notify();
    });
    let next_btn = Button::from_icon_name("media-skip-forward-symbolic");
    next_btn.add_css_class("sg-transport-btn");
    next_btn.set_valign(gtk4::Align::Center);

    player.append(&art);
    player.append(&track_box);
    player.append(&prev_btn);
    player.append(&play_btn);
    player.append(&next_btn);
    content.add_overlay(&player);

    root.append(&sidebar);
    root.append(&content);

    // Keep all controls and metrics in sync with UiState.
    let u = ui.clone();
    let sync = move || {
        let dark = u.dark_mode.get();
        let tint = u.tint.get();
        let bg = u.bg_index.get();
        let rt = u.reduced_transparency.get();
        let active_scene = u.showcase.get();

        for (kind, btn) in &scene_btns {
            if *kind == active_scene {
                btn.add_css_class("sg-active");
            } else {
                btn.remove_css_class("sg-active");
            }
        }
        dark_btn.set_active(dark);
        light_btn.set_active(!dark);
        tint_slider.set_value(f64::from(tint));
        tint_pct.set_text(&format!("{:.0}%", tint * 100.0));
        for (i, chip) in bg_btns.iter().enumerate() {
            if i == bg {
                chip.add_css_class("sg-active");
            } else {
                chip.remove_css_class("sg-active");
            }
        }
        rt_switch.set_active(rt);
        theme_circle.set_icon_name(if dark {
            "weather-clear-night-symbolic"
        } else {
            "weather-clear-symbolic"
        });
        play_btn.set_icon_name(if u.playing.get() {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        });

        let (mat, opt, _) = preset_with_tint(GlassStyle::Regular, dark, tint, 1.0);
        val_appearance.set_text(if dark { "Dark" } else { "Light" });
        val_tint_pct.set_text(&format!("{:.0}%", tint * 100.0));
        val_frost.set_text(&format!("{:.1} px", if rt { 0.0 } else { mat.frost_radius }));
        val_opacity.set_text(&format!("{:.2}", mat.tint_opacity));
        val_optics.set_text(&format!("{:.1} / {:.0} px", opt.refraction_strength, opt.depth));
        val_smoothing.set_text(&format!("{:.1} (squircle)", GlassPreset::Card.corner_smoothing()));
    };
    sync();
    ui.subscribe(sync);

    root
}

fn build_full_player_overlay(ui: &UiState) -> Overlay {
    let layer = Overlay::new();
    layer.set_hexpand(true);
    layer.set_vexpand(true);
    layer.add_css_class("sg-clear-chrome");

    // Top-left ClearCapsule (112x40, center at 84, 46 -> margin_start 28, margin_top 26).
    let back_box = GtkBox::new(Orientation::Horizontal, 6);
    let back_icon = Image::from_icon_name("go-previous-symbolic");
    back_icon.set_pixel_size(14);
    back_box.append(&back_icon);
    back_box.append(&Label::new(Some("Shell")));
    let back_btn = Button::new();
    back_btn.set_child(Some(&back_box));
    back_btn.set_size_request(112, 40);
    back_btn.set_halign(gtk4::Align::Start);
    back_btn.set_valign(gtk4::Align::Start);
    back_btn.set_margin_start(28);
    back_btn.set_margin_top(26);
    back_btn.add_css_class("sg-clear-pill");
    let u = ui.clone();
    back_btn.connect_clicked(move |_| u.set_showcase(ShowcaseScene::GoosicShell));
    layer.add_overlay(&back_btn);

    // Top-right ClearCircle 1 (40x40, center at w-96, 46 -> margin_end 76, margin_top 26).
    let bg_btn = Button::from_icon_name("image-x-generic-symbolic");
    bg_btn.set_size_request(40, 40);
    bg_btn.set_halign(gtk4::Align::End);
    bg_btn.set_valign(gtk4::Align::Start);
    bg_btn.set_margin_top(26);
    bg_btn.set_margin_end(76);
    bg_btn.add_css_class("sg-clear-circle");
    bg_btn.set_tooltip_text(Some("Cycle artwork backdrop"));
    let u = ui.clone();
    bg_btn.connect_clicked(move |_| u.cycle_bg());
    layer.add_overlay(&bg_btn);

    // Top-right ClearCircle 2 (40x40, center at w-44, 46 -> margin_end 24, margin_top 26).
    let next_scene_btn = Button::from_icon_name("view-grid-symbolic");
    next_scene_btn.set_size_request(40, 40);
    next_scene_btn.set_halign(gtk4::Align::End);
    next_scene_btn.set_valign(gtk4::Align::Start);
    next_scene_btn.set_margin_top(26);
    next_scene_btn.set_margin_end(24);
    next_scene_btn.add_css_class("sg-clear-circle");
    next_scene_btn.set_tooltip_text(Some("Open Preset Gallery"));
    let u = ui.clone();
    next_scene_btn.connect_clicked(move |_| u.set_showcase(ShowcaseScene::GoosicPresetGallery));
    layer.add_overlay(&next_scene_btn);

    // Bottom row: ClearCircle Like (48) + 24px + ClearCapsule transport (320x64) + 24px + ClearCircle More (48).
    let bottom_row = GtkBox::new(Orientation::Horizontal, 24);
    bottom_row.set_halign(gtk4::Align::Center);
    bottom_row.set_valign(gtk4::Align::End);
    bottom_row.set_margin_bottom(36);

    let like_btn = Button::from_icon_name("emblem-favorite-symbolic");
    like_btn.set_size_request(48, 48);
    like_btn.set_valign(gtk4::Align::Center);
    like_btn.add_css_class("sg-clear-circle");

    let transport = GtkBox::new(Orientation::Horizontal, 28);
    transport.set_size_request(320, 64);
    transport.set_halign(gtk4::Align::Center);
    transport.set_valign(gtk4::Align::Center);
    let prev = Button::from_icon_name("media-skip-backward-symbolic");
    prev.add_css_class("sg-clear-circle");
    prev.set_size_request(44, 44);
    prev.set_valign(gtk4::Align::Center);
    prev.set_hexpand(true);
    let play = Button::from_icon_name("media-playback-pause-symbolic");
    play.add_css_class("sg-clear-circle");
    play.set_size_request(48, 48);
    play.set_valign(gtk4::Align::Center);
    play.set_hexpand(true);
    let u = ui.clone();
    play.connect_clicked(move |_| {
        u.playing.set(!u.playing.get());
        u.notify();
    });
    let next = Button::from_icon_name("media-skip-forward-symbolic");
    next.add_css_class("sg-clear-circle");
    next.set_size_request(44, 44);
    next.set_valign(gtk4::Align::Center);
    next.set_hexpand(true);
    transport.append(&prev);
    transport.append(&play);
    transport.append(&next);

    let more_btn = Button::from_icon_name("view-more-symbolic");
    more_btn.set_size_request(48, 48);
    more_btn.set_valign(gtk4::Align::Center);
    more_btn.add_css_class("sg-clear-circle");

    bottom_row.append(&like_btn);
    bottom_row.append(&transport);
    bottom_row.append(&more_btn);
    layer.add_overlay(&bottom_row);

    let u = ui.clone();
    let sync = move || {
        play.set_icon_name(if u.playing.get() {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        });
    };
    sync();
    ui.subscribe(sync);

    layer
}

fn build_floating_dock(ui: &UiState) -> GtkBox {
    let dock = GtkBox::new(Orientation::Horizontal, 10);
    dock.set_halign(gtk4::Align::Center);
    dock.set_valign(gtk4::Align::End);
    dock.set_margin_bottom(20);
    dock.add_css_class("sg-floating-dock");

    let prev_btn = Button::from_icon_name("go-previous-symbolic");
    prev_btn.add_css_class("sg-dock-btn");
    let u = ui.clone();
    prev_btn.connect_clicked(move |_| u.set_showcase(u.showcase.get().prev()));

    let scene_lbl = Label::new(Some("Goosic Preset Gallery"));
    scene_lbl.add_css_class("sg-player-title");

    let next_btn = Button::from_icon_name("go-next-symbolic");
    next_btn.add_css_class("sg-dock-btn");
    let u = ui.clone();
    next_btn.connect_clicked(move |_| u.set_showcase(u.showcase.get().next()));

    let dark_btn = Button::with_label("Dark");
    dark_btn.add_css_class("sg-dock-btn");
    let u = ui.clone();
    dark_btn.connect_clicked(move |_| u.set_dark_mode(!u.dark_mode.get()));

    let tint_slider = Scale::with_range(Orientation::Horizontal, 0.0, 1.0, 0.02);
    tint_slider.set_value(1.0);
    tint_slider.set_size_request(110, -1);
    tint_slider.add_css_class("sg-slider");
    let u = ui.clone();
    tint_slider.connect_value_changed(move |s| {
        if !u.syncing.get() {
            u.set_tint(s.value() as f32);
        }
    });

    let bg_btn = Button::from_icon_name("image-x-generic-symbolic");
    bg_btn.add_css_class("sg-dock-btn");
    bg_btn.set_tooltip_text(Some("Cycle backdrop"));
    let u = ui.clone();
    bg_btn.connect_clicked(move |_| u.cycle_bg());

    dock.append(&prev_btn);
    dock.append(&scene_lbl);
    dock.append(&next_btn);
    dock.append(&dark_btn);
    dock.append(&tint_slider);
    dock.append(&bg_btn);

    let u = ui.clone();
    let sync = move || {
        scene_lbl.set_text(u.showcase.get().label());
        dark_btn.set_label(if u.dark_mode.get() { "Dark" } else { "Light" });
        tint_slider.set_value(f64::from(u.tint.get()));
    };
    sync();
    ui.subscribe(sync);

    dock
}

fn build_ui(app: &Application) {
    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);

    let capture_mode = std::env::var_os("SPARK_GLASS_SANDBOX_CAPTURE").is_some();
    let ui = UiState::default();
    let state: Rc<RefCell<Option<GlState>>> = Rc::new(RefCell::new(None));

    let render_state = state.clone();
    let render_ui = ui.clone();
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
            let (bg, bg_size) = state.backgrounds[render_ui.bg_index.get()];
            renderer.draw_backdrop(&state.gl, bg, bg_size);

            let scene_scale = if capture_mode { 1.0 } else { scale };
            let mut scene = build_showcase_scene(
                render_ui.showcase.get(),
                width,
                height,
                render_ui.dark_mode.get(),
                render_ui.tint.get(),
                scene_scale,
            );
            scene.reduced_transparency = render_ui.reduced_transparency.get();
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

    if capture_mode {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("SparkGlass — GTK4 GtkGLArea integration")
            .default_width(1280)
            .default_height(800)
            .child(&gl_area)
            .build();
        window.present();
        return;
    }

    load_css();

    let shell_overlay = build_shell_overlay(&ui);
    let full_player_overlay = build_full_player_overlay(&ui);
    let floating_dock = build_floating_dock(&ui);

    let overlay = Overlay::new();
    overlay.set_child(Some(&gl_area));
    overlay.add_overlay(&shell_overlay);
    overlay.add_overlay(&full_player_overlay);
    overlay.add_overlay(&floating_dock);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("SparkGlass — Goosic Glass Studio")
        .default_width(1280)
        .default_height(800)
        .child(&overlay)
        .build();
    window.add_css_class("sg-window");

    let u = ui.clone();
    let win_ref = window.clone();
    let sync_root = move || {
        if u.dark_mode.get() {
            win_ref.remove_css_class("sg-light");
        } else {
            win_ref.add_css_class("sg-light");
        }
        let scene = u.showcase.get();
        shell_overlay.set_visible(scene == ShowcaseScene::GoosicShell);
        full_player_overlay.set_visible(scene == ShowcaseScene::GoosicFullPlayer);
        floating_dock.set_visible(matches!(
            scene,
            ShowcaseScene::GoosicPresetGallery | ShowcaseScene::ClassicReference
        ));
    };
    sync_root();
    ui.subscribe(sync_root);

    window.present();
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[]);
}
