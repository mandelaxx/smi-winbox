//! SMI WinBox Rust — client WinBox clean-room murni Rust.
//! Brand: settingmikrotikindonesia.com (Muhammad Mandela).
//! Splash branding + WhatsApp tiap dibuka, renderer generik descriptor .jg,
//! sesi ringan anti-relog, parser toleran lintas RouterOS.

mod cond;
mod desc;
mod interfaces;
mod engine;
mod field;
mod safe_mode;
mod neighbor;

use eframe::egui;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use smi_winbox_poc::jg::{analyze, parse_jg, Jg};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const WA_URL: &str = "https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com";
const SITE_URL: &str = "https://settingmikrotikindonesia.com";
const BUILD_HASH: &str = match option_env!("SMI_BUILD_HASH") { Some(h) => h, None => "dev-build" };

// ---------- Address book (password tidak pernah plaintext) ----------
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Entry {
    name: String,
    host: String,
    port: u16,
    user: String,
    note: String,
    /// Password terenkripsi AES-128-CBC+HMAC (hex), hanya bila pengguna
    /// memilih menyimpan. Default: tidak disimpan sama sekali.
    password_enc: Option<String>,
}

fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("SMI_WINBOX_DATA") {
        return PathBuf::from(d);
    }
    let base = std::env::var("APPDATA")
        .or_else(|_| std::env::var("HOME").map(|h| format!("{h}/.local/share")))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("SMI-WinBox")
}

fn local_key() -> [u8; 32] {
    // Kunci lokal per instalasi, file terpisah dari address book.
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("local.key");
    if let Ok(bytes) = std::fs::read(&path) {
        if bytes.len() == 32 {
            return bytes.try_into().unwrap();
        }
    }
    let seed = format!(
        "{}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        std::env::var("USER").unwrap_or_default()
    );
    let key: [u8; 32] = Sha256::digest(seed.as_bytes()).into();
    let _ = std::fs::write(&path, key);
    key
}

fn encrypt_password(plain: &str) -> String { encrypt_with_key(plain, &local_key()) }
fn encrypt_with_key(plain: &str, key: &[u8;32]) -> String {
    use aes::Aes128;
    use cbc::Encryptor;
    use cipher::{BlockEncryptMut, KeyIvInit};
    use hmac::{Hmac, Mac};
    let iv: [u8; 16] = Sha256::digest(key)[..16].try_into().unwrap();
    let mut buf = plain.as_bytes().to_vec();
    let pad = 16 - (buf.len() % 16);
    buf.extend(std::iter::repeat(pad as u8).take(pad));
    let ct = Encryptor::<Aes128>::new((&key[..16]).into(), (&iv).into())
        .encrypt_padded_mut::<cipher::block_padding::NoPadding>(&mut buf.clone(), buf.len())
        .unwrap_or(&[])
        .to_vec();
    let mut mac = <Hmac<sha1::Sha1> as Mac>::new_from_slice(&key[16..]).unwrap();
    mac.update(&ct);
    let tag = mac.finalize().into_bytes();
    hex(&ct) + ":" + &hex(&tag[..8])
}

fn decrypt_password(enc: &str) -> Option<String> { decrypt_with_key(enc, &local_key()) }
fn decrypt_with_key(enc: &str, key: &[u8;32]) -> Option<String> {
    use aes::Aes128;
    use cbc::Decryptor;
    use cipher::{BlockDecryptMut, KeyIvInit};
    use hmac::{Hmac, Mac};
    let (ct_hex, tag_hex) = enc.split_once(':')?;
    let ct = unhex(ct_hex)?;
    let mut mac = <Hmac<sha1::Sha1> as Mac>::new_from_slice(&key[16..]).unwrap();
    mac.update(&ct);
    if hex(&mac.finalize().into_bytes()[..8]) != tag_hex {
        return None;
    }
    let iv: [u8; 16] = Sha256::digest(key)[..16].try_into().unwrap();
    let mut buf = ct.clone();
    let pt = Decryptor::<Aes128>::new((&key[..16]).into(), (&iv).into())
        .decrypt_padded_mut::<cipher::block_padding::NoPadding>(&mut buf)
        .ok()?
        .to_vec();
    let pad = *pt.last()? as usize;
    if pad == 0 || pad > 16 || pad > pt.len() {
        return None;
    }
    String::from_utf8(pt[..pt.len() - pad].to_vec()).ok()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn unhex(s: &str) -> Option<Vec<u8>> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

// ---------- Sesi ringan anti-relog ----------
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Session {
    selected_menu: String,
    selected_form: String,
    last_host: String,
}

fn load_session() -> Session {
    // Korup/rusak = sesi bersih, tidak pernah relog/crash.
    let path = data_dir().join("session.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
fn save_session(s: &Session) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string(s) {
        if json.len() < 64 * 1024 {
            let _ = std::fs::write(dir.join("session.json"), json);
        }
    }
}

// Model descriptor generik (Field/Form/Menu/collect/menus) ada di
// interfaces.rs — dipakai UI dan fixture Batch 7 yang sama.
use interfaces::{collect_fields, menus_from_descriptor, Field, Form, Menu};

fn load_descriptors() -> (Vec<Menu>, Vec<String>, String) {
    // Urutan: env SMI_JG_DIR -> inventaris repo (dev) -> fixture tertanam.
    let mut warnings = Vec::new();
    let candidates = [
        std::env::var("SMI_JG_DIR").ok().map(PathBuf::from),
        Some(PathBuf::from("inventaris/jg/7.25.2")),
        Some(PathBuf::from("../inventaris/jg/7.25.2")),
        Some(PathBuf::from("../../inventaris/jg/7.25.2")),
    ];
    for cand in candidates.into_iter().flatten() {
        if let Ok(rd) = std::fs::read_dir(&cand) {
            let mut menus = Vec::new();
            let mut files = 0;
            for e in rd.flatten() {
                if e.path().extension().map(|x| x == "jg").unwrap_or(false) {
                    if let Ok(text) = std::fs::read_to_string(e.path()) {
                        match parse_jg(&text) {
                            Ok(root) => {
                                let _ = analyze(&root);
                                menus.extend(menus_from_descriptor(&root, &desc::DeviceCaps::default(), &mut warnings));
                                files += 1;
                            }
                            Err(err) => warnings.push(format!("{}: {err}", e.path().display())),
                        }
                    }
                }
            }
            if files > 0 {
                warnings.sort(); warnings.dedup();
                menus.sort_by(|a, b| (a.group.clone(), a.name.clone()).cmp(&(b.group.clone(), b.name.clone())));
                return (menus, warnings, format!("descriptor {} ({files} file .jg)", cand.display()));
            }
        }
    }
    let text = include_str!("../../poc/fixtures/gps-7.25.2.jg");
    match parse_jg(text) {
        Ok(root) => (menus_from_descriptor(&root, &desc::DeviceCaps::default(), &mut warnings), warnings, "fixture tertanam GPS 7.25.2".into()),
        Err(e) => (Vec::new(), vec![e], "descriptor gagal dimuat".into()),
    }
}

// ---------- Auto-reconnect (state machine) ----------
#[derive(Debug, Clone, PartialEq)]
enum ConnState {
    Offline,
    Connecting,
    ConnectedMock,
    Reconnecting { attempt: u32 },
}
struct Reconnect {
    state: ConnState,
    next_try: Option<Instant>,
    backoff: Duration,
}
impl Reconnect {
    fn new() -> Self {
        Self { state: ConnState::Offline, next_try: None, backoff: Duration::from_secs(1) }
    }
    fn dropped(&mut self) {
        // Putus = jadwalkan sambung ulang otomatis, tanpa login manual/relog.
        let attempt = match self.state {
            ConnState::Reconnecting { attempt } => attempt + 1,
            _ => 1,
        };
        self.state = ConnState::Reconnecting { attempt };
        self.next_try = Some(Instant::now() + self.backoff);
        self.backoff = (self.backoff * 2).min(Duration::from_secs(30));
    }
    fn tick(&mut self) -> bool {
        if let Some(t) = self.next_try {
            if Instant::now() >= t {
                self.next_try = None;
                return true;
            }
        }
        false
    }
}


// ---------- Shortcut keyboard (setara WinBox 4 + tambahan SMI) ----------
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Keymap {
    new_connection: String,
    close_window: String,
    next_tab: String,
    prev_tab: String,
    menu_search: String,
    quick_connect: String,
    safe_mode: String,
    reconnect: String,
    export_session: String,
    refresh: String,
    terminal: String,
    address_book: String,
    settings: String,
}
impl Default for Keymap {
    fn default() -> Self {
        Self {
            new_connection: "Ctrl+N".into(),
            close_window: "Ctrl+W".into(),
            next_tab: "Ctrl+Tab".into(),
            prev_tab: "Ctrl+Shift+Tab".into(),
            menu_search: "Ctrl+K".into(),
            quick_connect: "Ctrl+Shift+O".into(),
            safe_mode: "Ctrl+Shift+S".into(),
            reconnect: "Ctrl+R".into(),
            export_session: "Ctrl+Shift+E".into(),
            refresh: "F5".into(),
            terminal: "Ctrl+`".into(),
            address_book: "Ctrl+B".into(),
            settings: "Ctrl+,".into(),
        }
    }
}
impl Keymap {
    fn rows(&mut self) -> Vec<(&'static str, &mut String)> {
        vec![
            ("Koneksi baru", &mut self.new_connection),
            ("Tutup jendela/form", &mut self.close_window),
            ("Tab berikutnya", &mut self.next_tab),
            ("Tab sebelumnya", &mut self.prev_tab),
            ("Cari menu (global)", &mut self.menu_search),
            ("Quick connect", &mut self.quick_connect),
            ("Safe Mode toggle", &mut self.safe_mode),
            ("Reconnect", &mut self.reconnect),
            ("Export sesi", &mut self.export_session),
            ("Refresh", &mut self.refresh),
            ("Terminal", &mut self.terminal),
            ("Address book", &mut self.address_book),
            ("Pengaturan shortcut", &mut self.settings),
        ]
    }
    fn load() -> Self {
        std::fs::read_to_string(data_dir().join("keymap.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save(&self) {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(dir.join("keymap.json"), json);
        }
    }
}
fn combo_matches(ctx: &egui::Context, combo: &str) -> bool {
    let parts: Vec<String> = combo.split('+').map(|p| p.trim().to_lowercase()).collect();
    let Some(key_name) = parts.last() else { return false };
    let key = match key_name.as_str() {
        "n" => egui::Key::N, "w" => egui::Key::W, "k" => egui::Key::K,
        "o" => egui::Key::O, "s" => egui::Key::S, "r" => egui::Key::R,
        "e" => egui::Key::E, "b" => egui::Key::B, "tab" => egui::Key::Tab,
        "f5" => egui::Key::F5, "`" => egui::Key::Backtick, "," => egui::Key::Comma,
        _ => return false,
    };
    ctx.input(|i| {
        let m = i.modifiers;
        i.key_pressed(key)
            && m.ctrl == parts.iter().any(|p| p == "ctrl")
            && m.shift == parts.iter().any(|p| p == "shift")
            && m.alt == parts.iter().any(|p| p == "alt")
    })
}


// ---------- Multi-router tab + command palette + grafik generik ----------
#[derive(Debug, Clone, Serialize, Deserialize)]
struct RouterTab { name: String, host: String, color: [u8; 3] }
const TAB_COLORS: [[u8; 3]; 6] = [[220,38,38],[37,99,235],[22,163,74],[217,119,6],[147,51,234],[8,145,178]];

#[derive(Debug, Clone, Default)]
struct GraphSeries { name: String, color: egui::Color32, points: Vec<f32> }
fn demo_graph() -> Vec<GraphSeries> {
    // Data contoh berlabel mock sampai statistik router nyata via CHR.
    let rx: Vec<f32> = (0..120).map(|i| 40.0 + 25.0 * ((i as f32) / 9.0).sin().abs() + (i % 7) as f32).collect();
    let tx: Vec<f32> = (0..120).map(|i| 18.0 + 12.0 * ((i as f32) / 13.0).cos().abs()).collect();
    vec![
        GraphSeries { name: "RX".into(), color: egui::Color32::from_rgb(22,163,74), points: rx },
        GraphSeries { name: "TX".into(), color: egui::Color32::from_rgb(37,99,235), points: tx },
    ]
}
fn draw_graph(ui: &mut egui::Ui, title: &str, series: &[GraphSeries], unit: &str) {
    ui.label(egui::RichText::new(title).strong());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(300.0), 180.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(248,250,252));
    painter.rect_stroke(rect, 6.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(203,213,225)));
    let max_v = series.iter().flat_map(|s| &s.points).cloned().fold(1.0f32, f32::max) * 1.15;
    for i in 1..4 {
        let y = rect.bottom() - rect.height() * i as f32 / 4.0;
        painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(0.5_f32, egui::Color32::from_rgb(226,232,240)));
        painter.text(egui::pos2(rect.left() + 4.0, y - 2.0), egui::Align2::LEFT_BOTTOM,
            format!("{:.0}{unit}", max_v * i as f32 / 4.0),
            egui::FontId::proportional(10.0), egui::Color32::GRAY);
    }
    for s in series {
        if s.points.len() < 2 { continue; }
        let pts: Vec<egui::Pos2> = s.points.iter().enumerate().map(|(i, v)| {
            egui::pos2(
                rect.left() + rect.width() * i as f32 / (s.points.len() - 1) as f32,
                rect.bottom() - rect.height() * (v / max_v),
            )
        }).collect();
        painter.add(egui::Shape::line(pts, egui::Stroke::new(2.0_f32, s.color)));
    }
    // Hover: garis vertikal + nilai tiap seri
    if let Some(pos) = resp.hover_pos() {
        if rect.contains(pos) {
            painter.line_segment([egui::pos2(pos.x, rect.top()), egui::pos2(pos.x, rect.bottom())],
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(220,38,38)));
            let mut label = String::new();
            for s in series {
                if s.points.is_empty() { continue; }
                let idx = (((pos.x - rect.left()) / rect.width()) * (s.points.len() - 1) as f32)
                    .round().clamp(0.0, (s.points.len() - 1) as f32) as usize;
                label.push_str(&format!("{} {:.1}{unit}  ", s.name, s.points[idx]));
            }
            painter.text(egui::pos2(pos.x + 6.0, rect.top() + 6.0), egui::Align2::LEFT_TOP,
                label, egui::FontId::proportional(12.0), egui::Color32::from_rgb(17,24,39));
        }
    }
    ui.horizontal(|ui| {
        for s in series {
            ui.colored_label(s.color, format!("■ {}", s.name));
        }
        ui.label(format!("skala otomatis maks {:.0}{unit}", max_v));
    });
}
fn export_graph_png(series: &[GraphSeries]) -> std::io::Result<std::path::PathBuf> {
    let (w, h) = (960u32, 360u32);
    let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([248,250,252,255]));
    let max_v = series.iter().flat_map(|s| &s.points).cloned().fold(1.0f32, f32::max) * 1.15;
    for s in series {
        let c = image::Rgba([s.color.r(), s.color.g(), s.color.b(), 255]);
        for i in 1..s.points.len() {
            let x0 = (i - 1) as f32 / (s.points.len() - 1) as f32 * (w - 1) as f32;
            let x1 = i as f32 / (s.points.len() - 1) as f32 * (w - 1) as f32;
            let y0 = (h - 1) as f32 - s.points[i - 1] / max_v * (h - 1) as f32;
            let y1 = (h - 1) as f32 - s.points[i] / max_v * (h - 1) as f32;
            for t in 0..=20 {
                let x = (x0 + (x1 - x0) * t as f32 / 20.0) as u32;
                let y = (y0 + (y1 - y0) * t as f32 / 20.0) as u32;
                if x < w && y < h { img.put_pixel(x, y, c); }
            }
        }
    }
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("grafik-export.png");
    img.save(&path).map_err(std::io::Error::other)?;
    Ok(path)
}


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct GraphPrefs {
    range_secs: u64,
    interval_secs: u64,
    retention_secs: u64,
}
impl Default for GraphPrefs {
    fn default() -> Self { Self { range_secs: 300, interval_secs: 1, retention_secs: 86_400 } }
}
fn downsample(points: &[f32], max_points: usize) -> Vec<f32> {
    if points.len() <= max_points || max_points == 0 { return points.to_vec(); }
    let bucket = points.len() as f32 / max_points as f32;
    (0..max_points).map(|i| {
        let start = (i as f32 * bucket) as usize;
        let end = (((i + 1) as f32 * bucket) as usize).min(points.len()).max(start + 1);
        points[start..end].iter().sum::<f32>() / (end - start) as f32
    }).collect()
}
fn apply_graph_prefs(series: &[GraphSeries], prefs: &GraphPrefs) -> Vec<GraphSeries> {
    // Retensi membatasi titik tersimpan; rentang memilih jendela tampil;
    // downsampling menjaga render ringan untuk rentang panjang.
    let keep = ((prefs.retention_secs / prefs.interval_secs.max(1)) as usize).max(2);
    let show = ((prefs.range_secs / prefs.interval_secs.max(1)) as usize).max(2);
    series.iter().map(|s| {
        let retained: Vec<f32> = s.points.iter().rev().take(keep).rev().cloned().collect();
        let window: Vec<f32> = retained.iter().rev().take(show).rev().cloned().collect();
        GraphSeries { name: s.name.clone(), color: s.color, points: downsample(&window, 240) }
    }).collect()
}

// ---------- Aplikasi ----------
#[derive(PartialEq)]
enum Screen {
    Splash,
    Main,
    Gallery,
}

struct App {
    screen: Screen,
    entries: Vec<Entry>,
    form: Entry,
    form_password: String,
    form_save_password: bool,
    login_host: String,
    login_user: String,
    login_password: String,
    status: String,
    menus: Vec<Menu>,
    warnings: Vec<String>,
    descriptor_src: String,
    selected_menu: usize,
    selected_form: usize,
    values: HashMap<String, String>,
    field_states: HashMap<String, field::FieldState>,
    gallery: Vec<(String, field::FieldSpec, String)>,
    gallery_states: Vec<field::FieldState>,
    search: String,
    terminal: Vec<String>,
    terminal_input: String,
    conn: Reconnect,
    session: Session,
    screenshot_path: Option<String>,
    frames: u32,
    keymap: Keymap,
    show_shortcuts: bool,
    /// Safe Mode per sesi (Batch 4): state machine + antrean CRUD
    /// tertahan; commit/rollback ke engine mock, belum router nyata.
    safe_mode: safe_mode::SafeMode,
    focus_search: bool,
    col_widths: HashMap<String, [f32; 4]>,
    freeze_first_col: bool,
    table_scroll: egui::Vec2,
    router_tabs: Vec<RouterTab>,
    active_tab: usize,
    palette_open: bool,
    palette_query: String,
    show_graph: bool,
    graph_prefs: HashMap<String, GraphPrefs>,
    dark_mode: bool,
    cond_state: cond::CondState,
    runtime: Option<FormRuntime>,
    runtime_key: String,
    mock_server: Option<engine::MockServer>,
    session_engine: engine::SessionEngine,
    comment_draft: String,
    neighbors: neighbor::Registry,
    show_neighbors: bool,
    neighbor_selected: Option<String>,
    neighbor_filter: String,
    mac_connect: neighbor::MacConnect,
    mac_last_tick: Option<Instant>,
    discovery: Option<neighbor::Discovery>,
}

/// Runtime engine satu form (Batch 6 + CRUD Batch 2, data mock).
struct FormRuntime {
    store: engine::MapStore,
    item: engine::ItemStore,
    dialog: Option<engine::EditDialog>,
    selected_row: Option<u64>,
    doit: engine::DoitEngine,
    query: engine::QueryEngine,
    action: engine::ActionEngine,
    wizard: engine::SetupWizard,
    terminal: engine::TerminalEngine,
    last_tick: Instant,
}

impl FormRuntime {
    fn new(form: &Form) -> Self {
        let defaults: BTreeMap<String, String> = interfaces::defaults_map(&form.fields);
        let columns: Vec<String> = form.fields.iter().take(8).map(|f| f.name.clone()).collect();
        let steps: Vec<String> = cond::split_tabs(
            form.node.get("c").and_then(|c| c.as_array()).unwrap_or(&[]),
        )
        .into_iter()
        .map(|(title, _)| title)
        .collect();
        Self {
            store: engine::MapStore::seeded(&defaults, 3),
            item: engine::ItemStore::new(defaults),
            dialog: None,
            selected_row: None,
            doit: engine::DoitEngine::default(),
            query: engine::QueryEngine::new(columns),
            action: engine::ActionEngine::default(),
            wizard: engine::SetupWizard::new(steps),
            terminal: engine::TerminalEngine::default(),
            last_tick: Instant::now(),
        }
    }
}

impl App {
    fn new(screenshot_path: Option<String>, skip_splash: bool) -> Self {
        let (menus, warnings, descriptor_src) = load_descriptors();
        let session = load_session();
        let selected_menu = menus
            .iter()
            .position(|m| format!("{}>{}", m.group, m.name) == session.selected_menu)
            .unwrap_or(0);
        let entries: Vec<Entry> = std::fs::read_to_string(data_dir().join("address-book.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self {
            screen: if skip_splash { Screen::Main } else { Screen::Splash },
            entries,
            form: Entry { port: 8291, ..Default::default() },
            form_password: String::new(),
            form_save_password: false,
            login_host: session.last_host.clone(),
            login_user: "admin".into(),
            login_password: String::new(),
            status: "Belum terhubung. Engine sesi teruji melawan mock lokal; login router nyata menunggu kredensial/target uji.".into(),
            menus,
            warnings,
            descriptor_src,
            selected_menu,
            selected_form: 0,
            values: HashMap::new(),
            field_states: HashMap::new(),
            gallery: field::gallery_rows()
                .into_iter()
                .chain(field::gallery_rows_adv())
                .collect(),
            gallery_states: vec![
                field::FieldState::default();
                field::gallery_rows().len() + field::gallery_rows_adv().len()
            ],
            search: String::new(),
            terminal: vec![
                "SMI WinBox Terminal (mock lokal — belum terhubung router nyata)".into(),
                "Ketik 'help'. Terminal M2 nyata aktif sesudah login CHR terbukti.".into(),
            ],
            terminal_input: String::new(),
            conn: Reconnect::new(),
            session,
            screenshot_path,
            frames: 0,
            keymap: Keymap::load(),
            show_shortcuts: false,
            safe_mode: safe_mode::SafeMode::new(),
            focus_search: false,
            col_widths: std::fs::read_to_string(data_dir().join("table-layout.json"))
                .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
            freeze_first_col: true,
            table_scroll: egui::Vec2::ZERO,
            router_tabs: vec![RouterTab { name: "Router 1".into(), host: String::new(), color: TAB_COLORS[0] }],
            active_tab: 0,
            palette_open: false,
            palette_query: String::new(),
            show_graph: false,
            graph_prefs: std::fs::read_to_string(data_dir().join("graph-prefs.json"))
                .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
            dark_mode: std::fs::read_to_string(data_dir().join("theme.txt"))
                .map(|t| t.trim() == "dark").unwrap_or(false),
            cond_state: cond::CondState::default(),
            runtime: None,
            runtime_key: String::new(),
            mock_server: None,
            session_engine: engine::SessionEngine::new(),
            comment_draft: String::new(),
            neighbors: neighbor::Registry::new(),
            show_neighbors: false,
            neighbor_selected: None,
            neighbor_filter: String::new(),
            mac_connect: neighbor::MacConnect::default(),
            mac_last_tick: None,
            discovery: None,
        }
    }

    fn save_entries(&self) {
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(&self.entries) {
            let _ = std::fs::write(dir.join("address-book.json"), json);
        }
    }

    fn splash(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                // Logo SMI: monogram + sinyal wifi (gambar vektor egui)
                let (rect, _) = ui.allocate_exact_size(egui::vec2(120.0, 86.0), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, 14.0, egui::Color32::from_rgb(24, 24, 28));
                p.text(
                    rect.center() + egui::vec2(-16.0, 4.0),
                    egui::Align2::CENTER_CENTER,
                    "SMI",
                    egui::FontId::proportional(40.0),
                    egui::Color32::WHITE,
                );
                for i in 0..3 {
                    let r = 10.0 + i as f32 * 9.0;
                    p.circle_stroke(
                        rect.center() + egui::vec2(40.0, -22.0),
                        r,
                        egui::Stroke::new(3.0_f32, egui::Color32::from_rgb(220, 38, 38)),
                    );
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("settingmikrotikindonesia.com")
                        .size(30.0)
                        .strong()
                        .color(egui::Color32::from_rgb(17, 24, 39)),
                );
                ui.label(egui::RichText::new("SMI WinBox — murni Rust, buatan Muhammad Mandela").size(17.0));
                ui.add_space(8.0);
                ui.label("Aman: tanpa telemetri, tanpa kirim data ke mana pun.");
                ui.label("Kredensial router hanya dikirim ke router tujuan Anda.");
                ui.label(format!("SHA-256 build: {BUILD_HASH}"));
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Jasa Setting MikroTik & Jaringan Remote")
                        .strong(),
                );
                ui.label("Garansi 30 hari  •  Coba dulu 24 jam tanpa DP");
                ui.add_space(18.0);
                if ui
                    .add_sized(
                        [430.0, 46.0],
                        egui::Button::new(
                            egui::RichText::new("Chat WhatsApp — Order Jasa Setting MikroTik")
                                .size(17.0)
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(22, 163, 74)),
                    )
                    .clicked()
                {
                    let _ = open::that(WA_URL);
                }
                ui.add_space(8.0);
                if ui.add_sized([430.0, 38.0], egui::Button::new("Kunjungi settingmikrotikindonesia.com")).clicked() {
                    let _ = open::that(SITE_URL);
                }
                ui.add_space(8.0);
                if ui
                    .add_sized(
                        [430.0, 46.0],
                        egui::Button::new(egui::RichText::new("Mulai").size(18.0).strong()),
                    )
                    .clicked()
                {
                    self.screen = Screen::Main;
                }
            });
        });
    }

    fn gallery_ui(&mut self, ctx: &egui::Context) {
        // Galeri widget H-FIELD inti (Batch 5): tampil -> edit -> simpan,
        // kolom kanonik membuktikan nilai wire yang tersimpan.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Galeri Widget Field — 75 Tipe Inventaris SMI WinBox");
                if ui.button(if self.dark_mode { "☀ Terang" } else { "☾ Gelap" }).clicked() {
                    self.toggle_theme();
                }
                if ui.button("Ke aplikasi").clicked() {
                    self.screen = Screen::Main;
                }
            });
            ui.label("Edit nilai; kolom Kanonik = nilai tersimpan yang dibaca balik identik. Secret/password tersamar, tombol Lihat untuk membuka.");
            ui.separator();
            egui::ScrollArea::both().show(ui, |ui| {
                egui::Grid::new("gallery").num_columns(4).striped(true)
                    .min_col_width(190.0).show(ui, |ui| {
                        ui.strong("Tipe");
                        ui.strong("Widget (edit)");
                        ui.strong("Kanonik tersimpan");
                        ui.strong("Tampil");
                        ui.end_row();
                        for i in 0..self.gallery.len() {
                            let (name, spec, canon) = &mut self.gallery[i];
                            let state = &mut self.gallery_states[i];
                            ui.label(name.clone());
                            field::field_widget(ui, &name.clone(), spec, canon, state, false, 240.0);
                            ui.monospace(if canon.is_empty() { "(kosong/unset)".into() } else { canon.clone() });
                            ui.label(field::display(spec, canon));
                            ui.end_row();
                        }
                    });
            });
        });
    }

    fn toggle_theme(&mut self) {
        self.dark_mode = !self.dark_mode;
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("theme.txt"), if self.dark_mode { "dark" } else { "light" });
    }

    /// Toggle Safe Mode (shortcut/palette/tombol banner): OFF ->
    /// ON menahan CRUD di antrean; ON -> lepas = commit antrean ke
    /// engine mock form pemilik antrean. Mock/offline: belum ada
    /// router nyata, commit bukan ke RouterOS.
    fn toggle_safe_mode(&mut self) {
        if !self.safe_mode.is_on() {
            self.safe_mode.enable();
            self.status =
                "Safe Mode ON (mock/offline) — perubahan CRUD tertahan di antrean, belum diterapkan. Lepas = commit, putus sesi = rollback."
                    .into();
            return;
        }
        let queued = self.safe_mode.queued_len();
        if queued > 0 {
            let scope_ok = self.runtime.is_some()
                && self.safe_mode.scope() == Some(self.runtime_key.as_str());
            if !scope_ok {
                self.status = format!(
                    "Safe Mode tetap ON: {queued} perubahan tertahan milik form '{}'. Buka form itu lagi untuk commit, atau putus sesi untuk rollback.",
                    self.safe_mode.scope().unwrap_or("-")
                );
                return;
            }
        }
        let mut rt = self.runtime.take();
        let result = match rt.as_mut() {
            Some(rt) => self.safe_mode.release(&mut rt.store, &mut rt.item),
            // Antrean kosong dan belum ada form: transisi saja.
            None => self
                .safe_mode
                .release(&mut engine::MapStore::new(), &mut engine::ItemStore::default()),
        };
        self.runtime = rt;
        match result {
            Ok(report) => {
                self.status = format!(
                    "Safe Mode OFF — commit {} perubahan ke engine mock{} (belum router nyata).",
                    report.applied,
                    if report.failed.is_empty() {
                        String::new()
                    } else {
                        format!(", {} gagal: {}", report.failed.len(), report.failed.join("; "))
                    }
                );
            }
            Err(e) => self.status = format!("Safe Mode gagal lepas: {e}"),
        }
    }

    /// Sesi putus: Safe Mode rollback (antrean dibuang, store mock
    /// tidak berubah) + auto-reconnect terjadwal tanpa relog manual.
    fn session_dropped(&mut self) {
        let discarded = self.safe_mode.on_disconnect();
        self.session_engine.simulate_drop();
        self.conn.dropped();
        self.status = if discarded > 0 {
            format!(
                "Koneksi putus — Safe Mode ROLLBACK: {discarded} perubahan tertahan dibuang, store mock tidak berubah. Auto-reconnect terjadwal."
            )
        } else {
            "Koneksi putus — auto-reconnect terjadwal, tanpa relog manual.".into()
        };
    }

    /// Status seragam hasil submit CRUD lewat Safe Mode.
    fn report_submit(
        &mut self,
        what: &str,
        result: Result<safe_mode::SubmitOutcome, String>,
    ) -> Option<safe_mode::SubmitOutcome> {
        match result {
            Ok(outcome) => {
                self.status = match &outcome {
                    safe_mode::SubmitOutcome::Applied { .. } => {
                        format!("{what} diterapkan ke store mock.")
                    }
                    safe_mode::SubmitOutcome::Queued { position, .. } => format!(
                        "{what} TERTAHAN antrean Safe Mode #{position} — belum diterapkan (lepas = commit, putus = rollback)."
                    ),
                };
                Some(outcome)
            }
            Err(e) => {
                self.status = e;
                None
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::D)) {
            self.toggle_theme();
        }
        let km = self.keymap.clone();
        if combo_matches(ctx, &km.menu_search) { self.palette_open = true; self.palette_query.clear(); }
        if combo_matches(ctx, &km.new_connection) || combo_matches(ctx, &km.quick_connect) {
            self.status = "Koneksi baru: isi host di panel Login Router lalu Connect.".into();
        }
        if combo_matches(ctx, &km.close_window) {
            self.selected_form = 0;
            self.status = "Form ditutup.".into();
        }
        if combo_matches(ctx, &km.next_tab) && !self.router_tabs.is_empty() {
            self.active_tab = (self.active_tab + 1) % self.router_tabs.len();
            self.login_host = self.router_tabs[self.active_tab].host.clone();
        }
        if combo_matches(ctx, &km.prev_tab) && !self.router_tabs.is_empty() {
            self.active_tab = (self.active_tab + self.router_tabs.len() - 1) % self.router_tabs.len();
            self.login_host = self.router_tabs[self.active_tab].host.clone();
        }
        if combo_matches(ctx, &km.safe_mode) {
            self.toggle_safe_mode();
        }
        if combo_matches(ctx, &km.reconnect) {
            self.session_dropped();
        }
        if combo_matches(ctx, &km.export_session) {
            save_session(&self.session);
            self.status = "Sesi diexport ke session.json (ringan, tanpa kredensial).".into();
        }
        if combo_matches(ctx, &km.refresh) {
            let (menus, warnings, src) = load_descriptors();
            self.menus = menus; self.warnings = warnings; self.descriptor_src = src;
            self.status = "Descriptor dimuat ulang.".into();
        }
        if combo_matches(ctx, &km.settings) { self.show_shortcuts = !self.show_shortcuts; }
        if combo_matches(ctx, &km.terminal) {
            self.status = "Terminal ada di panel kanan bawah.".into();
        }
        if combo_matches(ctx, &km.address_book) {
            self.status = "Address book ada di panel kanan.".into();
        }
    }

    /// Connect engine sesi M2 ke mock server lokal (Batch 2 offline).
    /// Tidak menghubungi router mana pun; login nyata menunggu
    /// kredensial/target uji dari pemilik.
    fn connect_mock(&mut self) {
        if self.mock_server.is_none() {
            match engine::MockServer::start("admin", "mock-lokal") {
                Ok(server) => self.mock_server = Some(server),
                Err(e) => {
                    self.status = format!("Mock server lokal gagal mulai: {e}");
                    return;
                }
            }
        }
        let addr = self.mock_server.as_ref().unwrap().addr.to_string();
        match self.session_engine.connect(&addr, "admin", "mock-lokal") {
            Ok(info) => {
                self.conn.state = ConnState::ConnectedMock;
                self.conn.backoff = Duration::from_secs(1);
                self.status = format!(
                    "Sesi M2 mock lokal terhubung ({addr}): {info}. Bukan router nyata."
                );
            }
            Err(e) => self.status = format!("Sesi M2 mock gagal: {e}"),
        }
    }

    fn name_values(&self, form: &Form) -> HashMap<String, String> {
        interfaces::name_values_map_with_generic(&self.menus, form, &self.values)
    }

    /// Panel engine form: map/item/doit/query/action/setup/termopen
    /// generik dari descriptor, data mock berlabel jujur.
    fn engine_ui(&mut self, ui: &mut egui::Ui, menu: &Menu, form: &Form) {
        let runtime_key = format!("{}>{}:{}", menu.group, menu.name, form.title);
        if self.runtime_key != runtime_key || self.runtime.is_none() {
            self.runtime = Some(FormRuntime::new(form));
            self.runtime_key = runtime_key.clone();
        }
        // Ambil runtime keluar agar borrow UI bebas.
        let mut rt = self.runtime.take().unwrap();
        let caps = desc::DeviceCaps::default();
        let name_values = self.name_values(form);
        let conds = cond::collect_conds(&form.node, &name_values, &caps);
        let makero_conds = cond::collect_makero_conds(&form.node);
        // Batch 16: target alias (Passthrough Mangle) dari node form utuh.
        let aliases = cond::collect_alias_targets(&form.node);
        let mut cond_action: Option<cond::CondAction> = None;
        let nodes: Vec<Jg> = form
            .node
            .get("c")
            .and_then(|c| c.as_array())
            .map(|a| a.to_vec())
            .unwrap_or_default();

        ui.label(
            egui::RichText::new(format!(
                "Engine form '{}' — data mock lokal (belum router nyata)",
                form.ty
            ))
            .strong(),
        );
        if self.safe_mode.is_on() {
            ui.label(
                egui::RichText::new(format!(
                    "⚠ SAFE MODE ON — {} perubahan tertahan: {}",
                    self.safe_mode.queued_len(),
                    self.safe_mode.queue_labels().join("  •  ")
                ))
                .strong()
                .color(egui::Color32::from_rgb(185, 28, 28)),
            );
        }

        // Tick streaming query/action berkala.
        let streaming = rt.query.running
            || matches!(rt.action.state, engine::ActionState::Running { .. });
        if streaming && rt.last_tick.elapsed() >= Duration::from_millis(500) {
            rt.query.tick();
            rt.action.tick(&form.title);
            rt.last_tick = Instant::now();
        }
        if streaming {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }

        match form.ty.as_str() {
            "map" => {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(form.can_add(), egui::Button::new("＋ Tambah"))
                        .clicked()
                    {
                        let defaults = interfaces::defaults_map(&form.fields);
                        rt.dialog = Some(engine::EditDialog::add(defaults));
                    }
                    let has_sel = rt.selected_row.is_some();
                    if ui
                        .add_enabled(has_sel && form.can_edit_rows(), egui::Button::new("Edit"))
                        .clicked()
                    {
                        if let Some(row) =
                            rt.store.rows.iter().find(|r| Some(r.id) == rt.selected_row).cloned()
                        {
                            rt.dialog = Some(engine::EditDialog::edit(&row));
                        }
                    }
                    if ui
                        .add_enabled(has_sel && form.can_remove(), egui::Button::new("Hapus"))
                        .clicked()
                    {
                        if let Some(id) = rt.selected_row {
                            let result = self.safe_mode.remove(
                                id,
                                &runtime_key,
                                &mut rt.store,
                                &mut rt.item,
                            );
                            if self.report_submit("Hapus baris", result).is_some()
                                && !self.safe_mode.is_on()
                            {
                                rt.selected_row = None;
                            }
                        }
                    }
                    if ui
                        .add_enabled(
                            has_sel && form.can_edit_rows(),
                            egui::Button::new("Enable/Disable"),
                        )
                        .clicked()
                    {
                        if let Some(id) = rt.selected_row {
                            let disabled = rt
                                .store
                                .rows
                                .iter()
                                .find(|r| r.id == id)
                                .map(|r| r.disabled)
                                .unwrap_or(false);
                            let result = self.safe_mode.set_disabled(
                                id,
                                !disabled,
                                &runtime_key,
                                &mut rt.store,
                                &mut rt.item,
                            );
                            self.report_submit("Enable/disable baris", result);
                        }
                    }
                    if ui
                        .add_enabled(has_sel && form.can_edit_rows(), egui::Button::new("↑ Move"))
                        .clicked()
                    {
                        if let Some(id) = rt.selected_row {
                            let result = self.safe_mode.move_up(
                                id,
                                &runtime_key,
                                &mut rt.store,
                                &mut rt.item,
                            );
                            self.report_submit("Move baris ke atas", result);
                        }
                    }
                    if ui
                        .add_enabled(has_sel && form.can_edit_rows(), egui::Button::new("↓ Move"))
                        .clicked()
                    {
                        if let Some(id) = rt.selected_row {
                            let result = self.safe_mode.move_down(
                                id,
                                &runtime_key,
                                &mut rt.store,
                                &mut rt.item,
                            );
                            self.report_submit("Move baris ke bawah", result);
                        }
                    }
                    if ui
                        .add_enabled(
                            rt.store.can_undo() || self.safe_mode.queued_len() > 0,
                            egui::Button::new("Undo"),
                        )
                        .clicked()
                    {
                        match self.safe_mode.undo_map(&runtime_key, &mut rt.store, &mut rt.item)
                        {
                            Ok(Some(msg)) => self.status = msg,
                            Ok(None) => {}
                            Err(e) => self.status = e,
                        }
                    }
                });
                if form.nonaddable && form.removable {
                    ui.weak("Form nonaddable+removable descriptor: baris tidak bisa ditambah, tapi bisa dihapus (mock).");
                } else if form.nonaddable {
                    ui.weak("Form nonaddable descriptor: baris fisik tidak bisa ditambah/dihapus (mock).");
                }
                if form.read_only {
                    ui.weak("Form read-only descriptor: baris hanya ditampilkan (mock).");
                }
                ui.horizontal(|ui| {
                    ui.label("Comment baris terpilih:");
                    ui.text_edit_singleline(&mut self.comment_draft);
                    if ui
                        .add_enabled(form.can_edit_rows(), egui::Button::new("Simpan comment"))
                        .clicked()
                    {
                        if let Some(id) = rt.selected_row {
                            let result = self.safe_mode.set_comment(
                                id,
                                self.comment_draft.clone(),
                                &runtime_key,
                                &mut rt.store,
                                &mut rt.item,
                            );
                            self.report_submit("Comment baris", result);
                        }
                    }
                });
                let cols: Vec<&Field> = form.fields.iter().take(5).collect();
                egui::ScrollArea::vertical()
                    .id_salt("map-rows")
                    .max_height(170.0)
                    .show(ui, |ui| {
                        egui::Grid::new("map-grid").striped(true).show(ui, |ui| {
                            ui.strong("#");
                            for f in &cols {
                                ui.strong(&f.name);
                            }
                            ui.strong("Comment");
                            ui.end_row();
                            for row in rt.store.rows.clone() {
                                let label = if row.disabled {
                                    format!("{} (disabled)", row.id)
                                } else {
                                    row.id.to_string()
                                };
                                if ui
                                    .selectable_label(rt.selected_row == Some(row.id), label)
                                    .clicked()
                                {
                                    rt.selected_row = Some(row.id);
                                    self.comment_draft = row.comment.clone();
                                }
                                for f in &cols {
                                    let v = row.values.get(&f.id).cloned().unwrap_or_default();
                                    ui.label(field::display(&f.spec, &v));
                                }
                                ui.label(&row.comment);
                                ui.end_row();
                            }
                        });
                    });
                if let Some(last) = rt.store.audit.last() {
                    ui.weak(format!("Audit mock: {last}"));
                }
            }
            "item" => {
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("item-form")
                    .max_height(260.0)
                    .show(ui, |ui| {
                        cond::render_tabbed(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
                ui.horizontal(|ui| {
                    if ui.button("Apply (mock)").clicked() {
                        let mut snapshot: BTreeMap<String, String> = BTreeMap::new();
                        for f in &form.fields {
                            let key = format!("{}:{}", form.title, f.id);
                            snapshot.entry(f.id.clone()).or_insert_with(|| {
                                self.values
                                    .get(&key)
                                    .cloned()
                                    .unwrap_or_else(|| f.spec.default_canonical())
                            });
                        }
                        let result = self.safe_mode.item_apply(
                            snapshot,
                            &runtime_key,
                            &mut rt.store,
                            &mut rt.item,
                        );
                        self.report_submit("Item", result);
                    }
                    if ui.button("Cancel").clicked() {
                        for (id, value) in rt.item.committed.clone() {
                            self.values
                                .insert(format!("{}:{}", form.title, id), value);
                        }
                        self.field_states.clear();
                        self.status = "Perubahan item dibatalkan (kembali ke nilai tersimpan mock).".into();
                    }
                    if ui.button("Undo").clicked() {
                        match self
                            .safe_mode
                            .undo_item(&runtime_key, &mut rt.store, &mut rt.item)
                        {
                            Ok(Some(msg)) => {
                                self.status = msg;
                                if !self.safe_mode.is_on() {
                                    for (id, value) in rt.item.committed.clone() {
                                        self.values
                                            .insert(format!("{}:{}", form.title, id), value);
                                    }
                                    self.field_states.clear();
                                }
                            }
                            Ok(None) => {}
                            Err(e) => self.status = e,
                        }
                    }
                });
            }
            "doit" => {
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("doit-form")
                    .max_height(220.0)
                    .show(ui, |ui| {
                        cond::render_tabbed(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
                if ui.button(format!("Jalankan {} (mock)", form.title)).clicked() {
                    rt.doit.request();
                }
                for line in &rt.doit.log {
                    ui.weak(line);
                }
                if rt.doit.state == engine::DoitState::AwaitingConfirm {
                    let mut open = true;
                    egui::Window::new("Konfirmasi aksi")
                        .open(&mut open)
                        .show(ui.ctx(), |ui| {
                            let confirm = form
                                .node
                                .get("confirm")
                                .and_then(|c| c.as_str())
                                .unwrap_or("Jalankan aksi ini? (mock, belum ke router nyata)");
                            ui.label(confirm);
                            ui.horizontal(|ui| {
                                if ui.button("Ya, jalankan").clicked() {
                                    rt.doit.confirm(&form.title);
                                }
                                if ui.button("Batal").clicked() {
                                    rt.doit.cancel();
                                }
                            });
                        });
                    if !open {
                        rt.doit.cancel();
                    }
                }
            }
            "query" => {
                let request_nodes: Vec<Jg> = form
                    .node
                    .get("request")
                    .and_then(|c| c.as_array())
                    .map(|a| a.to_vec())
                    .unwrap_or_else(|| nodes.clone());
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("query-req")
                    .max_height(150.0)
                    .show(ui, |ui| {
                        cond::render_children(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &request_nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!rt.query.running, egui::Button::new("▶ Start stream (mock)"))
                        .clicked()
                    {
                        rt.query.start();
                        rt.last_tick = Instant::now();
                    }
                    if ui
                        .add_enabled(rt.query.running, egui::Button::new("■ Stop"))
                        .clicked()
                    {
                        rt.query.stop();
                    }
                    ui.label(format!(
                        "{} baris stream mock{}",
                        rt.query.rows.len(),
                        if rt.query.running { " — berjalan" } else { " — berhenti" }
                    ));
                });
                egui::ScrollArea::both()
                    .id_salt("query-rows")
                    .max_height(170.0)
                    .show(ui, |ui| {
                        egui::Grid::new("query-grid").striped(true).show(ui, |ui| {
                            for col in &rt.query.columns {
                                ui.strong(col);
                            }
                            ui.end_row();
                            for row in rt.query.rows.iter().rev().take(30) {
                                for cell in row {
                                    ui.label(cell);
                                }
                                ui.end_row();
                            }
                        });
                    });
            }
            "action" => {
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("action-form")
                    .max_height(200.0)
                    .show(ui, |ui| {
                        cond::render_tabbed(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
                ui.horizontal(|ui| {
                    if ui.button("▶ Start (mock)").clicked() {
                        rt.action.start();
                        rt.last_tick = Instant::now();
                    }
                    if ui.button("■ Cancel").clicked() {
                        rt.action.cancel();
                    }
                    if let engine::ActionState::Running { progress } = rt.action.state {
                        ui.add(egui::ProgressBar::new(progress as f32 / 100.0).show_percentage());
                    }
                });
                for line in &rt.action.log {
                    ui.weak(line);
                }
            }
            "setup" => {
                let steps = cond::split_tabs(&nodes);
                ui.label(format!(
                    "Langkah {}/{}: {}",
                    rt.wizard.current + 1,
                    rt.wizard.steps.len(),
                    rt.wizard
                        .steps
                        .get(rt.wizard.current)
                        .cloned()
                        .unwrap_or_default()
                ));
                ui.add(
                    egui::ProgressBar::new(
                        (rt.wizard.current + 1) as f32 / rt.wizard.steps.len().max(1) as f32,
                    )
                    .show_percentage(),
                );
                let step_nodes = steps
                    .get(rt.wizard.current)
                    .map(|(_, n)| n.clone())
                    .unwrap_or_default();
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("setup-step")
                    .max_height(240.0)
                    .show(ui, |ui| {
                        cond::render_children(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &step_nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(rt.wizard.current > 0, egui::Button::new("← Back"))
                        .clicked()
                    {
                        rt.wizard.back();
                    }
                    let next_label = if rt.wizard.is_last() { "Finish (mock)" } else { "Next →" };
                    if ui.button(next_label).clicked() {
                        // Validasi field langkah ini sebelum maju.
                        let mut step_fields = Vec::new();
                        let mut warnings = Vec::new();
                        for node in &step_nodes {
                            collect_fields(node, &mut step_fields, &mut warnings);
                        }
                        let invalid: Vec<String> = step_fields
                            .iter()
                            .filter_map(|f| {
                                let key = format!("{}:{}", form.title, f.id);
                                let value = self
                                    .values
                                    .get(&key)
                                    .cloned()
                                    .unwrap_or_else(|| f.spec.default_canonical());
                                field::validate(&f.spec, &value)
                                    .err()
                                    .map(|e| format!("{}: {e}", f.name))
                            })
                            .collect();
                        if invalid.is_empty() {
                            rt.wizard.next();
                            if rt.wizard.finished {
                                self.status =
                                    "Wizard setup selesai (mock — belum diterapkan ke router)."
                                        .into();
                            }
                        } else {
                            self.status = format!("Langkah belum valid: {}", invalid.join("; "));
                        }
                    }
                    if ui.button("Cancel wizard").clicked() {
                        rt.wizard.cancel();
                    }
                });
                for line in &rt.wizard.log {
                    ui.weak(line);
                }
            }
            "alias" | "termopen" => {
                ui.horizontal(|ui| {
                    if ui.button("Buka terminal (mock)").clicked() {
                        rt.terminal.open();
                    }
                    if ui.button("Tutup terminal").clicked() {
                        rt.terminal.close();
                    }
                    ui.weak(if rt.terminal.open { "terbuka" } else { "tertutup" });
                });
                if rt.terminal.open {
                    egui::ScrollArea::vertical()
                        .id_salt("termopen-lines")
                        .max_height(180.0)
                        .show(ui, |ui| {
                            for line in &rt.terminal.lines {
                                ui.monospace(line);
                            }
                        });
                    ui.horizontal(|ui| {
                        let resp = ui.text_edit_singleline(&mut self.terminal_input);
                        if (resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                            || ui.button("Kirim").clicked()
                        {
                            let cmd = self.terminal_input.clone();
                            rt.terminal.input(&cmd);
                            self.terminal_input.clear();
                        }
                    });
                }
            }
            _ => {
                let mut rctx = cond::RenderCtx {
                    values: &mut self.values,
                    states: &mut self.field_states,
                    caps: &caps,
                    key_prefix: format!("{}:", form.title),
                    name_values: name_values.clone(),
                    read_only: false,
                    makero_conds: makero_conds.clone(),
                    aliases: aliases.clone(),
                    action: &mut cond_action,
                };
                egui::ScrollArea::vertical()
                    .id_salt("generic-form")
                    .max_height(260.0)
                    .show(ui, |ui| {
                        cond::render_tabbed(
                            ui,
                            &mut rctx,
                            &mut self.cond_state,
                            &nodes,
                            &conds,
                            &runtime_key,
                        );
                    });
            }
        }

        // Dialog edit map (apply/cancel).
        if let Some(mut dialog) = rt.dialog.take() {
            let mut open = true;
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new(match dialog.mode {
                engine::DialogMode::Add => "Tambah baris (mock)".to_string(),
                engine::DialogMode::Edit(id) => format!("Edit baris #{id} (mock)"),
            })
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                    for f in form.fields.iter().filter(|f| !f.nonpublic) {
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(
                                egui::vec2(180.0, 20.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(egui::Label::new(&f.name).truncate());
                                },
                            );
                            let canon = dialog
                                .draft
                                .entry(f.id.clone())
                                .or_insert_with(|| f.spec.default_canonical());
                            let state = self
                                .field_states
                                .entry(format!("dialog:{}", f.id))
                                .or_default();
                            field::field_widget(
                                ui,
                                &format!("dialog:{}", f.id),
                                &f.spec,
                                canon,
                                state,
                                f.read_only,
                                280.0,
                            );
                        });
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Comment");
                    ui.text_edit_singleline(&mut dialog.comment);
                    ui.checkbox(&mut dialog.disabled, "Disabled");
                });
                ui.horizontal(|ui| {
                    if ui.button("Apply (mock)").clicked() {
                        apply = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                    if dialog.dirty() {
                        ui.weak("ada perubahan belum diterapkan");
                    }
                });
            });
            if apply {
                let result =
                    self.safe_mode
                        .dialog_apply(dialog, &runtime_key, &mut rt.store, &mut rt.item);
                if let Some(outcome) = self.report_submit("Baris dialog", result) {
                    // Baris tertahan belum ada di grid; seleksi hanya
                    // untuk id asli hasil terapkan langsung.
                    if let safe_mode::SubmitOutcome::Applied { id: Some(id) } = outcome {
                        rt.selected_row = Some(id);
                    }
                }
            } else if cancel || !open {
                self.status = "Dialog dibatalkan — store mock tidak berubah.".into();
            } else {
                rt.dialog = Some(dialog);
            }
        }

        match cond_action {
            Some(cond::CondAction::OpenMenu { group, name, tab }) => {
                if let Some(i) = self
                    .menus
                    .iter()
                    .position(|m| m.name == name && (group.is_empty() || m.group == group))
                {
                    self.selected_menu = i;
                    self.selected_form = self.menus[i]
                        .forms
                        .iter()
                        .position(|f| f.title == tab)
                        .unwrap_or(0);
                    self.status = format!("Dibuka dari toolbar/contextmenu: {group} > {name} / {tab}");
                } else {
                    self.status =
                        format!("Menu tujuan '{group} > {name}' tidak ada di descriptor saat ini.");
                }
            }
            Some(cond::CondAction::Doit(label)) => {
                self.status = format!("Aksi '{label}' (mock — belum ke router nyata).");
            }
            Some(cond::CondAction::Status(msg)) => self.status = msg,
            None => {}
        }

        self.runtime = Some(rt);
    }

    /// Jendela Neighbors (Batch 3): daftar discovery MNDP dedup,
    /// connect IP (engine mock) / MAC (state machine mock/offline,
    /// L2 nyata belum terbukti tanpa perangkat), simpan alamat.
    fn neighbor_ui(&mut self, ctx: &egui::Context) {
        // Datagram discovery nyata yang sudah masuk diproses di sini.
        if let Some(discovery) = &self.discovery {
            let (processed, error) = discovery.poll(&mut self.neighbors);
            if processed > 0 {
                self.status = format!(
                    "Discovery MNDP: {processed} datagram masuk, {} perangkat di daftar.",
                    self.neighbors.devices.len()
                );
            }
            if let Some(error) = error {
                self.status = error;
                self.discovery = None;
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        // MAC connect mock maju tahap berkala sampai selesai/gagal.
        if self.mac_connect.is_busy() {
            let due = self
                .mac_last_tick
                .map(|t| t.elapsed() >= Duration::from_millis(700))
                .unwrap_or(true);
            if due {
                self.mac_connect.tick(true);
                self.mac_last_tick = Some(Instant::now());
                self.status = self.mac_connect.status_text();
            }
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        if !self.show_neighbors {
            return;
        }
        let mut open = true;
        egui::Window::new("Neighbors — discovery MNDP")
            .open(&mut open)
            .default_width(760.0)
            .show(ctx, |ui| {
                ui.label(
                    "Perangkat yang mengumumkan diri via MNDP (UDP 5678). \
                     Perangkat yang sama tampil sekali (dedup MAC/identitas/IP).",
                );
                ui.weak(
                    "Connect IP memakai engine mock lokal; MAC connect masih \
                     state machine mock/offline — L2 nyata belum terbukti tanpa perangkat.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Muat contoh sintetis (offline)").clicked() {
                        for fixture in neighbor::synthetic_fixtures() {
                            let _ = self.neighbors.ingest_bytes(&fixture, None);
                        }
                        self.status =
                            "Contoh sintetis dimuat: 4 datagram, 3 perangkat sesudah dedup."
                                .into();
                    }
                    if self.discovery.is_none() {
                        if ui.button("Dengar MNDP (UDP 5678, segmen lokal)").clicked() {
                            match neighbor::Discovery::start() {
                                Ok(discovery) => {
                                    self.discovery = Some(discovery);
                                    self.status =
                                        "Mendengar MNDP di UDP 5678 + request discovery terkirim."
                                            .into();
                                }
                                Err(e) => self.status = e,
                            }
                        }
                    } else if ui.button("Berhenti dengar").clicked() {
                        self.discovery = None;
                        self.status = "Discovery MNDP dihentikan.".into();
                    }
                    if ui.button("Kosongkan daftar").clicked() {
                        self.neighbors = neighbor::Registry::new();
                        self.neighbor_selected = None;
                    }
                    ui.label("Saring:");
                    ui.text_edit_singleline(&mut self.neighbor_filter);
                });
                ui.separator();
                let filter = self.neighbor_filter.to_lowercase();
                let rows: Vec<neighbor::Neighbor> = self
                    .neighbors
                    .sorted()
                    .into_iter()
                    .filter(|n| {
                        filter.is_empty()
                            || format!(
                                "{} {} {} {}",
                                n.identity,
                                n.mac.as_ref().map(neighbor::format_mac).unwrap_or_default(),
                                n.ipv4.map(|ip| ip.to_string()).unwrap_or_default(),
                                n.board
                            )
                            .to_lowercase()
                            .contains(&filter)
                    })
                    .cloned()
                    .collect();
                if rows.is_empty() {
                    ui.label("Belum ada perangkat. Muat contoh sintetis atau dengar MNDP.");
                }
                egui::ScrollArea::vertical()
                    .id_salt("neighbor-rows")
                    .max_height(240.0)
                    .show(ui, |ui| {
                        egui::Grid::new("neighbor-grid").striped(true).show(ui, |ui| {
                            for head in ["Identity", "MAC", "IP", "Versi", "Board", "Terlihat"] {
                                ui.strong(head);
                            }
                            ui.end_row();
                            for n in &rows {
                                let key = n.key();
                                if ui
                                    .selectable_label(
                                        self.neighbor_selected.as_deref() == Some(&key),
                                        n.display_name(),
                                    )
                                    .clicked()
                                {
                                    self.neighbor_selected = Some(key);
                                }
                                ui.monospace(
                                    n.mac.as_ref().map(neighbor::format_mac).unwrap_or_default(),
                                );
                                ui.label(
                                    n.ipv4
                                        .map(|ip| ip.to_string())
                                        .or_else(|| n.ipv6.map(|ip| ip.to_string()))
                                        .unwrap_or_else(|| "(tanpa IP)".into()),
                                );
                                ui.label(&n.version);
                                ui.label(&n.board);
                                ui.label(format!("{}x", n.seen_count));
                                ui.end_row();
                            }
                        });
                    });
                ui.separator();
                let selected = self
                    .neighbor_selected
                    .clone()
                    .and_then(|key| self.neighbors.find(&key).cloned());
                if let Some(n) = selected {
                    ui.label(format!(
                        "Terpilih: {} · {} · interface {} · uptime {}",
                        n.display_name(),
                        if n.platform.is_empty() { "-" } else { &n.platform },
                        if n.interface_name.is_empty() { "-" } else { &n.interface_name },
                        n.uptime_secs
                            .map(|s| format!("{s} detik"))
                            .unwrap_or_else(|| "-".into()),
                    ));
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(n.ipv4.is_some(), egui::Button::new("Connect IP (mock engine)"))
                            .clicked()
                        {
                            self.login_host = n.ipv4.unwrap().to_string();
                            self.session.last_host = self.login_host.clone();
                            save_session(&self.session);
                            self.connect_mock();
                        }
                        if ui
                            .add_enabled(n.mac.is_some(), egui::Button::new("Connect MAC (mock/offline)"))
                            .clicked()
                        {
                            let mac = neighbor::format_mac(&n.mac.unwrap());
                            match self.mac_connect.begin(&mac) {
                                Ok(()) => {
                                    self.mac_last_tick = Some(Instant::now());
                                    self.status = self.mac_connect.status_text();
                                }
                                Err(e) => self.status = e,
                            }
                        }
                        if ui.button("Simpan alamat").clicked() {
                            let saved = neighbor::saved_address(&n);
                            if saved.host.is_empty() {
                                self.status =
                                    "Neighbor tanpa IP/MAC tidak bisa disimpan.".into();
                            } else if self.entries.iter().any(|e| e.host == saved.host) {
                                self.status =
                                    format!("Alamat {} sudah ada di address book.", saved.host);
                            } else {
                                self.entries.push(Entry {
                                    name: saved.name.clone(),
                                    host: saved.host.clone(),
                                    port: 8291,
                                    user: "admin".into(),
                                    note: saved.note.clone(),
                                    password_enc: None,
                                });
                                self.save_entries();
                                self.status = format!(
                                    "Alamat tersimpan: {} ({}) tanpa kredensial.",
                                    saved.name, saved.host
                                );
                            }
                        }
                    });
                } else {
                    ui.weak("Klik satu baris perangkat untuk connect / simpan alamat.");
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(self.mac_connect.status_text());
                    if self.mac_connect.is_busy() && ui.button("Batalkan").clicked() {
                        self.mac_connect.cancel();
                        self.status = self.mac_connect.status_text();
                    }
                });
                for line in self.mac_connect.log.iter().rev().take(4) {
                    ui.weak(line);
                }
            });
        self.show_neighbors = open;
    }

    fn main_ui(&mut self, ctx: &egui::Context) {
        self.handle_shortcuts(ctx);
        self.neighbor_ui(ctx);
        if self.show_shortcuts {
            let mut open = true;
            egui::Window::new("Pengaturan Shortcut").open(&mut open).show(ctx, |ui| {
                ui.label("Ubah kombinasi lalu klik Simpan. Format: Ctrl+Shift+K, F5, Ctrl+Tab.");
                let mut changed = false;
                for (label, value) in self.keymap.rows() {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        if ui.text_edit_singleline(value).changed() { changed = true; }
                    });
                }
                if ui.button("Simpan shortcut").clicked() || changed {
                    self.keymap.save();
                }
                if ui.button("Reset bawaan WinBox 4 + SMI").clicked() {
                    self.keymap = Keymap::default();
                    self.keymap.save();
                }
            });
            self.show_shortcuts = open;
        }
        if self.conn.tick() {
            self.conn.state = ConnState::ConnectedMock;
            self.conn.backoff = Duration::from_secs(1);
            if !self.session_engine.addr.is_empty() && !self.session_engine.is_connected() {
                match self.session_engine.reconnect("mock-lokal") {
                    Ok(info) => {
                        self.status =
                            format!("Tersambung ulang otomatis ke mock lokal: {info}");
                    }
                    Err(e) => self.status = format!("Auto-reconnect mock gagal: {e}"),
                }
            } else {
                self.status = "Tersambung ulang otomatis (mock).".into();
            }
        }
        if self.palette_open {
            let mut open = true;
            egui::Window::new("Command Palette — cari menu/aksi").open(&mut open)
                .default_width(520.0).show(ctx, |ui| {
                    let resp = ui.text_edit_singleline(&mut self.palette_query);
                    resp.request_focus();
                    let q = self.palette_query.to_lowercase();
                    let mut jump: Option<usize> = None;
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for (i, m) in self.menus.iter().enumerate() {
                            let label = format!("{} > {}", m.group, m.name);
                            if q.is_empty() || label.to_lowercase().contains(&q) {
                                if ui.selectable_label(false, label).clicked() { jump = Some(i); }
                            }
                        }
                        for (label, act) in [("Aksi: Safe Mode toggle", 1), ("Aksi: Reconnect", 2), ("Aksi: Grafik traffic", 3), ("Aksi: Pengaturan shortcut", 4)] {
                            if q.is_empty() || label.to_lowercase().contains(&q) {
                                if ui.selectable_label(false, label).clicked() {
                                    match act {
                                        1 => self.toggle_safe_mode(),
                                        2 => self.session_dropped(),
                                        3 => self.show_graph = true,
                                        _ => self.show_shortcuts = true,
                                    }
                                    self.palette_open = false;
                                }
                            }
                        }
                    });
                    if let Some(i) = jump {
                        self.selected_menu = i;
                        self.selected_form = 0;
                        self.palette_open = false;
                    }
                });
            self.palette_open = open && self.palette_open;
        }
        egui::TopBottomPanel::top("routertabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mut switch: Option<usize> = None;
                let mut close: Option<usize> = None;
                for (i, tab) in self.router_tabs.iter().enumerate() {
                    let c = egui::Color32::from_rgb(tab.color[0], tab.color[1], tab.color[2]);
                    ui.colored_label(c, "●");
                    if ui.selectable_label(i == self.active_tab, &tab.name).clicked() { switch = Some(i); }
                    if self.router_tabs.len() > 1 && ui.small_button("×").clicked() { close = Some(i); }
                }
                if ui.button("+ Router").clicked() {
                    let n = self.router_tabs.len();
                    self.router_tabs.push(RouterTab {
                        name: format!("Router {}", n + 1),
                        host: String::new(),
                        color: TAB_COLORS[n % TAB_COLORS.len()],
                    });
                    self.active_tab = n;
                }
                if ui.button(if self.show_graph { "Sembunyikan Grafik" } else { "Grafik" }).clicked() {
                    self.show_graph = !self.show_graph;
                }
                if ui.button("Neighbors").clicked() {
                    self.show_neighbors = !self.show_neighbors;
                }
                if let Some(i) = switch {
                    self.active_tab = i;
                    self.login_host = self.router_tabs[i].host.clone();
                }
                if let Some(i) = close {
                    self.router_tabs.remove(i);
                    self.active_tab = self.active_tab.min(self.router_tabs.len() - 1);
                }
            });
        });
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("SMI WinBox").strong().size(18.0));
                ui.label("settingmikrotikindonesia.com");
                ui.separator();
                ui.label(format!("Status: {:?}", self.conn.state));
                ui.label(&self.descriptor_src);
                if ui.button("Shortcut (Ctrl+,)").clicked() { self.show_shortcuts = true; }
                // Indikator Safe Mode mencolok + tombol toggle.
                let fill = match self.safe_mode.state() {
                    safe_mode::SafeModeState::Off => egui::Color32::from_rgb(75, 85, 99),
                    safe_mode::SafeModeState::On => egui::Color32::from_rgb(185, 28, 28),
                    safe_mode::SafeModeState::PendingCommit { .. } => {
                        egui::Color32::from_rgb(194, 65, 12)
                    }
                    safe_mode::SafeModeState::RolledBack { .. } => {
                        egui::Color32::from_rgb(109, 40, 217)
                    }
                };
                let badge = if self.safe_mode.is_on() {
                    format!(
                        "⚠ {} — {} tertahan",
                        self.safe_mode.state().label().to_uppercase(),
                        self.safe_mode.queued_len()
                    )
                } else if matches!(self.safe_mode.state(), safe_mode::SafeModeState::Off) {
                    self.safe_mode.state().label()
                } else {
                    format!("⚠ {}", self.safe_mode.state().label().to_uppercase())
                };
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(badge).strong().color(egui::Color32::WHITE),
                        )
                        .fill(fill),
                    )
                    .on_hover_text(format!(
                        "Toggle Safe Mode ({}) — ON menahan CRUD, lepas = commit, putus sesi = rollback (mock/offline)",
                        self.keymap.safe_mode
                    ))
                    .clicked()
                {
                    self.toggle_safe_mode();
                }
                if ui.button(if self.dark_mode { "☀ Terang" } else { "☾ Gelap" }).clicked() {
                    self.toggle_theme();
                }
                if ui.button("Chat WhatsApp").clicked() {
                    let _ = open::that(WA_URL);
                }
            });
            ui.label(&self.status);
        });

        // Banner Safe Mode selebar jendela selama ON/commit/rollback.
        if !matches!(self.safe_mode.state(), safe_mode::SafeModeState::Off) {
            egui::TopBottomPanel::top("safe-mode-banner").show(ctx, |ui| {
                let fill = match self.safe_mode.state() {
                    safe_mode::SafeModeState::On => egui::Color32::from_rgb(185, 28, 28),
                    safe_mode::SafeModeState::PendingCommit { .. } => {
                        egui::Color32::from_rgb(194, 65, 12)
                    }
                    _ => egui::Color32::from_rgb(109, 40, 217),
                };
                egui::Frame::none()
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let text = match self.safe_mode.state() {
                                safe_mode::SafeModeState::On => format!(
                                    "⚠ SAFE MODE ON (mock/offline) — {} perubahan CRUD tertahan di antrean, BELUM diterapkan. Lepas = commit ke engine mock, putus sesi = rollback.",
                                    self.safe_mode.queued_len()
                                ),
                                safe_mode::SafeModeState::PendingCommit { queued } => {
                                    format!("⚠ SAFE MODE COMMIT — menerapkan {queued} perubahan ke engine mock…")
                                }
                                safe_mode::SafeModeState::RolledBack { discarded } => format!(
                                    "⚠ SAFE MODE ROLLBACK — sesi putus, {discarded} perubahan tertahan dibuang; store mock tidak berubah."
                                ),
                                safe_mode::SafeModeState::Off => String::new(),
                            };
                            ui.label(
                                egui::RichText::new(text)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            );
                            if self.safe_mode.is_on()
                                && ui
                                    .button(format!(
                                        "Lepas Safe Mode (commit {})",
                                        self.safe_mode.queued_len()
                                    ))
                                    .clicked()
                            {
                                self.toggle_safe_mode();
                            }
                            if matches!(
                                self.safe_mode.state(),
                                safe_mode::SafeModeState::RolledBack { .. }
                            ) && ui.button("Tutup pemberitahuan").clicked()
                            {
                                self.safe_mode.acknowledge_rollback();
                            }
                        });
                        let labels = self.safe_mode.queue_labels();
                        if !labels.is_empty() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Antrean{}: {}",
                                    self.safe_mode
                                        .scope()
                                        .map(|s| format!(" ({s})"))
                                        .unwrap_or_default(),
                                    labels
                                        .iter()
                                        .enumerate()
                                        .map(|(i, l)| format!("{}. {l}", i + 1))
                                        .collect::<Vec<_>>()
                                        .join("  •  ")
                                ))
                                .color(egui::Color32::WHITE),
                            );
                        }
                    });
            });
        }

        egui::SidePanel::left("menus").default_width(205.0).show(ctx, |ui| {
            ui.label(egui::RichText::new("Menu").strong().size(13.0));
            let search_resp = ui.text_edit_singleline(&mut self.search);
            if self.focus_search { search_resp.request_focus(); self.focus_search = false; }
            let search = self.search.to_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut last_group = String::new();
                for (i, menu) in self.menus.iter().enumerate() {
                    // Menu nonpublic (Port Mapping/LTE eSIM): dibuka
                    // contextmenu/owner, bukan pohon utama.
                    if !menu.tree_visible(i == self.selected_menu) {
                        continue;
                    }
                    if !search.is_empty()
                        && !format!("{} {}", menu.group, menu.name).to_lowercase().contains(&search)
                    {
                        continue;
                    }
                    if menu.group != last_group {
                        let icon = match menu.group.as_str() {
                            "IP" => "🌐", "IPv6" => "🌍", "System" => "⚙", "Tools" => "🔧",
                            "Routing" => "🧭", "Switch" => "🔀", "Wireless" => "📶",
                            "Dude" => "🗺", "IoT" => "📡", "MPLS" => "🏷", _ => "▸",
                        };
                        ui.label(egui::RichText::new(format!("{icon} {}", if menu.group.is_empty() { "Utama" } else { &menu.group })).strong());
                        last_group = menu.group.clone();
                    }
                    if ui.selectable_label(i == self.selected_menu, format!("    {}", menu.name)).clicked() {
                        self.selected_menu = i;
                        self.selected_form = 0;
                        self.session.selected_menu = format!("{}>{}", menu.group, menu.name);
                        save_session(&self.session);
                    }
                }
            });
        });

        egui::SidePanel::right("addr").default_width(262.0).show(ctx, |ui| {
            ui.heading("Login Router");
            ui.label("Host / IP");
            ui.text_edit_singleline(&mut self.login_host);
            ui.label("User");
            ui.text_edit_singleline(&mut self.login_user);
            ui.label("Password");
            ui.add(egui::TextEdit::singleline(&mut self.login_password).password(true));
            if ui.button("Connect mock lokal (engine M2, bukan router)").clicked() {
                self.session.last_host = self.login_host.clone();
                save_session(&self.session);
                self.connect_mock();
                self.login_password.clear();
            }
            ui.weak("Login router nyata menunggu kredensial/target uji; host di atas belum dihubungi.");
            if ui.button("Simulasikan putus (uji auto-reconnect + rollback Safe Mode)").clicked() {
                self.session_dropped();
            }
            ui.separator();
            ui.heading("Address Book");
            let mut remove = None;
            for (i, e) in self.entries.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button(format!("{} ({}:{})", e.name, e.host, e.port)).clicked() {
                        self.login_host = e.host.clone();
                        self.login_user = e.user.clone();
                        if let Some(enc) = &e.password_enc {
                            self.login_password = decrypt_password(enc).unwrap_or_default();
                        }
                    }
                    if ui.small_button("hapus").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                self.entries.remove(i);
                self.save_entries();
            }
            ui.separator();
            ui.label("Tambah alamat");
            ui.horizontal(|ui| {
                ui.label("Nama");
                ui.text_edit_singleline(&mut self.form.name);
            });
            ui.horizontal(|ui| {
                ui.label("Host");
                ui.text_edit_singleline(&mut self.form.host);
            });
            ui.horizontal(|ui| {
                ui.label("User");
                ui.text_edit_singleline(&mut self.form.user);
            });
            ui.horizontal(|ui| {
                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut self.form_password).password(true));
            });
            ui.checkbox(&mut self.form_save_password, "Simpan password (terenkripsi lokal)");
            if ui.button("Simpan alamat").clicked() && !self.form.host.is_empty() {
                let mut e = self.form.clone();
                if e.name.is_empty() {
                    e.name = e.host.clone();
                }
                e.password_enc = if self.form_save_password && !self.form_password.is_empty() {
                    Some(encrypt_password(&self.form_password))
                } else {
                    None
                };
                self.entries.push(e);
                self.save_entries();
                self.form = Entry { port: 8291, ..Default::default() };
                self.form_password.clear();
                self.form_save_password = false;
            }
            ui.separator();
            ui.heading("Terminal");
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for line in &self.terminal {
                    ui.monospace(line);
                }
            });
            ui.horizontal(|ui| {
                let resp = ui.text_edit_singleline(&mut self.terminal_input);
                if (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.button("Kirim").clicked()
                {
                    let cmd = self.terminal_input.trim().to_string();
                    if !cmd.is_empty() {
                        self.terminal.push(format!("> {cmd}"));
                        self.terminal.push(match cmd.as_str() {
                            "help" => "perintah mock: help, version, quit".into(),
                            "version" => "SMI WinBox Rust 0.1.0 (mock terminal)".into(),
                            _ => format!("(mock) '{cmd}' akan dikirim via terminal M2 sesudah login CHR terbukti"),
                        });
                        self.terminal_input.clear();
                    }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(menu) = self.menus.get(self.selected_menu).cloned() else {
                ui.label("Descriptor kosong.");
                return;
            };
            ui.heading(format!("{} > {}", menu.group, menu.name));
            ui.horizontal(|ui| {
                for (i, form) in menu.forms.iter().enumerate() {
                    // Form hide:1 = sub-form contextmenu, bukan tab
                    // utama; tampil hanya bila sedang terpilih.
                    if !form.tab_visible(i == self.selected_form) {
                        continue;
                    }
                    let label = if form.hidden {
                        format!("{} [{}] (sub-form)", form.title, form.ty)
                    } else {
                        format!("{} [{}]", form.title, form.ty)
                    };
                    if ui.selectable_label(i == self.selected_form, label).clicked() {
                        self.selected_form = i;
                    }
                }
            });
            ui.separator();
            let Some(form) = menu.forms.get(self.selected_form) else {
                ui.label("Tidak ada form pada menu ini.");
                return;
            };
            ui.label(format!(
                "Form generik '{}' tipe {} — {} field dari descriptor (nol hardcode)",
                form.title,
                form.ty,
                form.fields.len()
            ));
            let form_clone = form.clone();
            let menu_clone = menu.clone();
            self.engine_ui(ui, &menu_clone, &form_clone);
            ui.separator();
            ui.label(egui::RichText::new("Semua field descriptor").strong());
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.freeze_first_col, "Freeze kolom pertama");
                ui.label("Geser tabel: dua jari trackpad / Shift+scroll / drag scrollbar. Seret batas header untuk lebar kolom (tersimpan per menu).");
            });
            // Shift+scroll mouse = scroll horizontal; trackpad dua jari
            // mengirim delta horizontal yang ditangani ScrollArea::both.
            let (shift, delta) = ui.input(|i| (i.modifiers.shift, i.smooth_scroll_delta));
            if shift && delta.y != 0.0 {
                self.table_scroll.x = (self.table_scroll.x - delta.y).max(0.0);
            }
            let menu_key = format!("{}>{}:{}", menu.group, menu.name, form.title);
            let mut widths = *self.col_widths.entry(menu_key.clone()).or_insert([220.0, 130.0, 90.0, 240.0]);
            let headers = ["Field", "Tipe", "ID", "Nilai"];
            let render_row = |ui: &mut egui::Ui, cells: [&str; 4], widths: [f32; 4], freeze: bool| {
                ui.horizontal(|ui| {
                    for (i, cell) in cells.iter().enumerate() {
                        if freeze && i == 0 { continue; }
                        ui.allocate_ui_with_layout(
                            egui::vec2(widths[i], 20.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| { ui.label(*cell); },
                        );
                    }
                });
            };
            ui.horizontal(|ui| {
                if self.freeze_first_col {
                    ui.allocate_ui_with_layout(
                        egui::vec2(widths[0], 22.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| { ui.strong(headers[0]); },
                    );
                }
                // Header dengan handle seret untuk lebar kolom
                for i in 0..4 {
                    if self.freeze_first_col && i == 0 { continue; }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(widths[i], 22.0), egui::Sense::drag());
                    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, headers[i],
                        egui::FontId::proportional(14.0), ui.visuals().text_color());
                    let handle = egui::Rect::from_min_max(
                        egui::pos2(rect.right() - 4.0, rect.top()),
                        egui::pos2(rect.right() + 4.0, rect.bottom()));
                    let hresp = ui.interact(handle, ui.id().with(("colw", i)), egui::Sense::drag());
                    if hresp.dragged() {
                        widths[i] = (widths[i] + hresp.drag_delta().x).clamp(60.0, 600.0);
                    }
                    let _ = resp;
                }
            });
            if self.col_widths.get(&menu_key) != Some(&widths) {
                self.col_widths.insert(menu_key.clone(), widths);
                let dir = data_dir();
                let _ = std::fs::create_dir_all(&dir);
                if let Ok(json) = serde_json::to_string(&self.col_widths) {
                    let _ = std::fs::write(dir.join("table-layout.json"), json);
                }
            }
            ui.horizontal_top(|ui| {
                if self.freeze_first_col {
                    // Kolom beku: layout vertikal eksplisit selebar widths[0],
                    // scroll Y mengikuti tabel utama (mousepad/trackpad tetap).
                    ui.allocate_ui_with_layout(
                        egui::vec2(widths[0], ui.available_height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            egui::ScrollArea::vertical().id_salt("frozen-col")
                                .scroll_offset(egui::vec2(0.0, self.table_scroll.y))
                                .show(ui, |ui| {
                                    ui.set_min_width(widths[0]);
                                    ui.set_max_width(widths[0]);
                                    for f in &form.fields {
                                        let rh = if f.spec.ty == "multilinestring" { 54.0 } else { 22.0 };
                                        ui.allocate_ui_with_layout(egui::vec2(widths[0], rh),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| { ui.add(egui::Label::new(&f.name).truncate()); });
                                    }
                                });
                        },
                    );
                }
                let table_size = egui::vec2(ui.available_width(), ui.available_height());
                let out = ui.allocate_ui_with_layout(table_size,
                    egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    egui::ScrollArea::both().id_salt("field-table")
                    .scroll_offset(self.table_scroll)
                    .show(ui, |ui| {
                        for f in &form.fields {
                            let rh = if f.spec.ty == "multilinestring" { 54.0 } else { 22.0 };
                            ui.horizontal(|ui| {
                                if !self.freeze_first_col {
                                    ui.add_sized([widths[0], rh], egui::Label::new(&f.name).truncate());
                                }
                                ui.add_sized([widths[1], rh], egui::Label::new(&f.ty).truncate());
                                ui.add_sized([widths[2], rh], egui::Label::new(&f.id).truncate());
                                let key = format!("{}:{}", form.title, f.id);
                                ui.allocate_ui_with_layout(egui::vec2(widths[3], rh),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        // H-FIELD inti: widget+validasi per tipe;
                                        // tipe lain generik string (Batch 6).
                                        let canon = self.values.entry(key.clone())
                                            .or_insert_with(|| f.spec.default_canonical());
                                        let state = self.field_states.entry(key.clone()).or_default();
                                        field::field_widget(ui, &key, &f.spec, canon, state, f.read_only, widths[3]);
                                    });
                            });
                        }
                        let _ = render_row;
                    })
                    }).inner;
                self.table_scroll = out.state.offset;
            });
                if self.show_graph {
                    ui.separator();
                    let prefs_key = format!("{}:{}", self.router_tabs.get(self.active_tab).map(|t| t.name.clone()).unwrap_or_default(), interfaces::menu_key(&menu));
                    let mut prefs = self.graph_prefs.get(&prefs_key).cloned().unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.label("Rentang:");
                        for (label, secs) in [("1m",60),("5m",300),("15m",900),("1j",3600),("6j",21600),("24j",86400)] {
                            if ui.selectable_label(prefs.range_secs == secs, label).clicked() { prefs.range_secs = secs; }
                        }
                        ui.label("custom detik:");
                        ui.add(egui::DragValue::new(&mut prefs.range_secs).range(10..=604_800));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Interval update:");
                        for secs in [1u64,2,5,10] {
                            if ui.selectable_label(prefs.interval_secs == secs, format!("{secs}d")).clicked() { prefs.interval_secs = secs; }
                        }
                        ui.label("custom detik:");
                        ui.add(egui::DragValue::new(&mut prefs.interval_secs).range(1..=3600));
                        ui.label("Retensi lokal detik:");
                        ui.add(egui::DragValue::new(&mut prefs.retention_secs).range(60..=2_592_000));
                    });
                    if self.graph_prefs.get(&prefs_key) != Some(&prefs) {
                        self.graph_prefs.insert(prefs_key.clone(), prefs.clone());
                        let dir = data_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        if let Ok(json) = serde_json::to_string(&self.graph_prefs) {
                            let _ = std::fs::write(dir.join("graph-prefs.json"), json);
                        }
                    }
                    let series = apply_graph_prefs(&demo_graph(), &prefs);
                    draw_graph(ui, "Traffic Interface — RX/TX (data contoh mock, nyata sesudah CHR)", &series, " Mbps");
                    draw_graph(ui, "Resource CPU/Memory (data contoh mock)", &[
                        GraphSeries { name: "CPU".into(), color: egui::Color32::from_rgb(220,38,38),
                            points: (0..120).map(|i| 35.0 + 20.0 * ((i as f32)/11.0).sin().abs()).collect() },
                        GraphSeries { name: "Memory".into(), color: egui::Color32::from_rgb(217,119,6),
                            points: (0..120).map(|i| 55.0 + 8.0 * ((i as f32)/17.0).cos().abs()).collect() },
                    ], "%");
                    if ui.button("Ekspor gambar grafik (PNG)").clicked() {
                        match export_graph_png(&series) {
                            Ok(p) => self.status = format!("Grafik diekspor: {}", p.display()),
                            Err(e) => self.status = format!("Ekspor grafik gagal: {e}"),
                        }
                    }
                }
                if !self.warnings.is_empty() {
                    ui.separator();
                    ui.label(format!("Peringatan parser toleran: {} tipe asing di-skip", self.warnings.len()));
                    for w in self.warnings.iter().take(5) {
                        ui.small(w);
                    }
                }
            });
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    // Terang ala WinBox 3 (default SMI) / gelap ala WinBox 4.
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    if dark {
        v.panel_fill = egui::Color32::from_rgb(30, 30, 32);
        v.window_fill = egui::Color32::from_rgb(37, 37, 40);
        v.extreme_bg_color = egui::Color32::from_rgb(24, 24, 26);
        v.faint_bg_color = egui::Color32::from_rgb(45, 45, 48);
        v.selection.bg_fill = egui::Color32::from_rgb(0, 90, 160);
    } else {
        v.panel_fill = egui::Color32::from_rgb(240, 240, 240);
        v.window_fill = egui::Color32::WHITE;
        v.extreme_bg_color = egui::Color32::WHITE;
        v.faint_bg_color = egui::Color32::from_rgb(248, 248, 248);
        v.selection.bg_fill = egui::Color32::from_rgb(0, 120, 215);
    }
    v.selection.stroke.color = egui::Color32::WHITE;
    v.widgets.noninteractive.rounding = egui::Rounding::same(2.0);
    v.widgets.inactive.rounding = egui::Rounding::same(2.0);
    v.widgets.hovered.rounding = egui::Rounding::same(2.0);
    v.widgets.active.rounding = egui::Rounding::same(2.0);
    ctx.set_visuals(v);
    ctx.style_mut(|st| {
        st.spacing.item_spacing = egui::vec2(4.0, 3.0);
        st.spacing.button_padding = egui::vec2(6.0, 2.0);
        st.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(12.5));
        st.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(12.5));
        st.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        st.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(15.0));
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_theme(ctx, self.dark_mode);
        self.frames += 1;
        if let Some(path) = self.screenshot_path.clone() {
            ctx.request_repaint();
            if self.frames == 8 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = shot {
                let [w, h] = image.size;
                let mut rgba = Vec::with_capacity(w * h * 4);
                for px in &image.pixels {
                    rgba.extend_from_slice(&px.to_array());
                }
                if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                    let _ = img.save(&path);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if self.frames > 120 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        match self.screen {
            Screen::Splash => self.splash(ctx),
            Screen::Main => self.main_ui(ctx),
            Screen::Gallery => self.gallery_ui(ctx),
        }
        if matches!(self.conn.state, ConnState::Reconnecting { .. }) {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1).cloned());
    let gallery = args.iter().any(|a| a == "--gallery");
    let form_type = args
        .iter()
        .position(|a| a == "--form-type")
        .and_then(|i| args.get(i + 1).cloned());
    let neighbors_qc = args.iter().any(|a| a == "--neighbors");
    let skip_splash =
        gallery || neighbors_qc || args.iter().any(|a| a == "--main" || a == "--graph");
    let show_graph = args.iter().any(|a| a == "--graph");
    let force_dark = args.iter().any(|a| a == "--dark");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("SMI WinBox — settingmikrotikindonesia.com"),
        ..Default::default()
    };
    eframe::run_native(
        "SMI WinBox",
        options,
        Box::new(move |_cc| {
            let mut app = App::new(screenshot, skip_splash);
            app.show_graph = show_graph;
            if neighbors_qc {
                // QC visual Batch 3: contoh sintetis offline, tanpa jaringan.
                for fixture in neighbor::synthetic_fixtures() {
                    let _ = app.neighbors.ingest_bytes(&fixture, None);
                }
                app.show_neighbors = true;
            }
            if force_dark { app.dark_mode = true; }
            if gallery { app.screen = Screen::Gallery; }
            if let Some(want) = &form_type {
                // Pilih form pertama bertipe itu (QC screenshot per engine).
                'outer: for (mi, menu) in app.menus.iter().enumerate() {
                    for (fi, form) in menu.forms.iter().enumerate() {
                        if &form.ty == want {
                            app.selected_menu = mi;
                            app.selected_form = fi;
                            break 'outer;
                        }
                    }
                }
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_tidak_plaintext_dan_roundtrip() {
        let key = [7u8; 32];
        let enc = encrypt_with_key("rahasia-uji-123", &key);
        assert!(!enc.contains("rahasia"));
        assert_eq!(decrypt_with_key(&enc, &key).as_deref(), Some("rahasia-uji-123"));
        assert_eq!(decrypt_with_key(&enc, &[8u8; 32]), None);
    }

    #[test]
    fn renderer_generik_dari_descriptor_nyata() {
        let (menus, warnings, _src) = load_descriptors();
        assert!(!menus.is_empty());
        let total_fields: usize = menus.iter().flat_map(|m| &m.forms).map(|f| f.fields.len()).sum();
        assert!(total_fields > 100, "field generik: {total_fields}");
        let _ = warnings;
    }

    #[test]
    fn tipe_asing_di_skip_tidak_crash() {
        let root = parse_jg("[{name:'X',group:'G',c:[{title:'F',type:'hologram2099',c:[]},{title:'Ok',type:'item',c:[{name:'A',type:'quantumfield',id:'u1'},{name:'B',type:'string',id:'s1'}]}]}]").unwrap();
        let mut warnings = Vec::new();
        let menus = menus_from_descriptor(&root, &desc::DeviceCaps::default(), &mut warnings);
        assert_eq!(menus.len(), 1);
        // Tipe masa depan ditampilkan generik, bukan hilang/crash.
        assert_eq!(menus[0].forms.len(), 2);
        assert_eq!(menus[0].forms[1].fields.len(), 2);
        assert_eq!(warnings.len(), 3);
    }

    #[test]
    fn sesi_korup_jadi_bersih() {
        let dir = std::env::temp_dir().join("smi-winbox-test-korup");
        std::env::set_var("SMI_WINBOX_DATA", &dir);
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("session.json"), "{{{korup").unwrap();
        let s = load_session();
        assert_eq!(s.selected_menu, "");
    }

    #[test]
    fn keymap_bawaan_lengkap_dan_bisa_rebind() {
        let mut km = Keymap::default();
        assert_eq!(km.menu_search, "Ctrl+K");
        assert_eq!(km.new_connection, "Ctrl+N");
        assert_eq!(km.rows().len(), 13);
        km.menu_search = "Ctrl+Shift+P".into();
        let json = serde_json::to_string(&km).unwrap();
        let back: Keymap = serde_json::from_str(&json).unwrap();
        assert_eq!(back.menu_search, "Ctrl+Shift+P");
    }

    #[test]
    fn grafik_generik_dan_export() {
        let series = demo_graph();
        assert_eq!(series.len(), 2);
        assert_eq!(series[0].points.len(), 120);
        std::env::set_var("SMI_WINBOX_DATA", std::env::temp_dir().join("smi-winbox-graph"));
        let path = export_graph_png(&series).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn grafik_retensi_interval_downsampling() {
        let pts: Vec<f32> = (0..10_000).map(|i| i as f32).collect();
        assert_eq!(downsample(&pts, 240).len(), 240);
        let series = vec![GraphSeries { name: "RX".into(), color: egui::Color32::GREEN, points: pts }];
        let prefs = GraphPrefs { range_secs: 3600, interval_secs: 10, retention_secs: 86400 };
        let out = apply_graph_prefs(&series, &prefs);
        assert!(out[0].points.len() <= 240);
        let prefs2 = GraphPrefs { range_secs: 60, interval_secs: 1, retention_secs: 120 };
        assert_eq!(apply_graph_prefs(&series, &prefs2)[0].points.len(), 60);
    }

    #[test]
    fn auto_reconnect_backoff() {
        let mut r = Reconnect::new();
        r.dropped();
        assert!(matches!(r.state, ConnState::Reconnecting { attempt: 1 }));
        assert!(!r.tick());
    }
    #[test]
    fn jendela_neighbors_render_dan_dedup() {
        // Batch 3: contoh sintetis offline masuk daftar dedup dan
        // jendela Neighbors dirender satu frame tanpa panic.
        let mut app = App::new(None, true);
        for fixture in neighbor::synthetic_fixtures() {
            app.neighbors.ingest_bytes(&fixture, None).unwrap();
        }
        assert_eq!(app.neighbors.devices.len(), 3);
        app.show_neighbors = true;
        app.neighbor_selected = Some("mac:4C:5E:0C:01:02:03".into());
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            app.neighbor_ui(ctx);
        });
        assert!(app.show_neighbors);
    }

    #[test]
    fn render_semua_form_descriptor_nyata_tidak_panic() {
        // Audit Batch 6: setiap form 7.25.2 dirender satu frame lewat
        // engine generik (map/item/doit/query/action/setup/alias/
        // termopen) + H-COND. Di checkout tanpa descriptor, fixture
        // tertanam tetap dirender.
        let mut app = App::new(None, true);
        let menus = app.menus.clone();
        let total_forms: usize = menus.iter().map(|m| m.forms.len()).sum();
        assert!(total_forms > 0);
        let mut by_type: HashMap<String, usize> = HashMap::new();
        let ctx = egui::Context::default();
        for menu in &menus {
            for form in &menu.forms {
                *by_type.entry(form.ty.clone()).or_default() += 1;
                app.runtime = None;
                app.runtime_key.clear();
                let menu_c = menu.clone();
                let form_c = form.clone();
                let _ = ctx.run(egui::RawInput::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        app.engine_ui(ui, &menu_c, &form_c);
                    });
                });
            }
        }
        if total_forms > 100 {
            for ty in ["map", "item", "doit", "query", "action", "setup", "alias", "termopen"] {
                assert!(
                    by_type.get(ty).copied().unwrap_or(0) > 0,
                    "tipe form {ty} tidak ter-render dari descriptor nyata"
                );
            }
        }
    }

    #[test]
    fn safe_mode_ui_toggle_commit_dan_putus_rollback() {
        // Batch 4 wiring: banner/badge render saat ON, toggle lepas
        // commit ke runtime form pemilik antrean, putus sesi rollback.
        let mut app = App::new(None, true);
        let menu = app.menus[app.selected_menu].clone();
        let form = menu.forms[app.selected_form].clone();
        app.runtime = Some(FormRuntime::new(&form));
        app.runtime_key = format!("{}>{}:{}", menu.group, menu.name, form.title);
        let rows_before = app.runtime.as_ref().unwrap().store.rows.len();

        app.toggle_safe_mode();
        assert!(app.safe_mode.is_on());
        assert!(app.status.contains("Safe Mode ON"), "{}", app.status);
        let values: BTreeMap<String, String> =
            [("name".to_string(), "tertahan-ui".to_string())].into_iter().collect();
        {
            let mut rt = app.runtime.take().unwrap();
            let out = app
                .safe_mode
                .add(values, &app.runtime_key.clone(), &mut rt.store, &mut rt.item)
                .unwrap();
            assert!(out.is_queued());
            assert_eq!(rt.store.rows.len(), rows_before, "tertahan: store utuh");
            app.runtime = Some(rt);
        }
        // Render satu frame main_ui (badge + banner antrean) tanpa panic.
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.main_ui(ctx));
        assert!(app.safe_mode.is_on());

        // Lepas = commit ke runtime yang sama.
        app.toggle_safe_mode();
        assert_eq!(app.safe_mode.state(), &safe_mode::SafeModeState::Off);
        assert!(app.status.contains("commit 1 perubahan"), "{}", app.status);
        assert_eq!(app.runtime.as_ref().unwrap().store.rows.len(), rows_before + 1);

        // ON lagi, antrekan, lalu putus sesi = rollback terbukti.
        app.toggle_safe_mode();
        {
            let mut rt = app.runtime.take().unwrap();
            let values: BTreeMap<String, String> =
                [("name".to_string(), "dibuang".to_string())].into_iter().collect();
            app.safe_mode
                .add(values, &app.runtime_key.clone(), &mut rt.store, &mut rt.item)
                .unwrap();
            app.runtime = Some(rt);
        }
        app.session_dropped();
        assert_eq!(
            app.safe_mode.state(),
            &safe_mode::SafeModeState::RolledBack { discarded: 1 }
        );
        assert!(app.status.contains("ROLLBACK"), "{}", app.status);
        assert_eq!(app.runtime.as_ref().unwrap().store.rows.len(), rows_before + 1);
        // Banner rollback render tanpa panic.
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.main_ui(ctx));
    }

}
