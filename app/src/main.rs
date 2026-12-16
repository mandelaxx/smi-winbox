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
mod icons;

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
    #[serde(default)]
    session: String,
    #[serde(default, rename = "group")]
    group_name: String,
    #[serde(default)]
    romon: String,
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
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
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
            let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths {
                let e = path;
                if e.extension().map(|x| x == "jg").unwrap_or(false) {
                    if let Ok(text) = std::fs::read_to_string(&e) {
                        match parse_jg(&text) {
                            Ok(root) => {
                                let _ = analyze(&root);
                                menus.extend(menus_from_descriptor(&root, &desc::DeviceCaps::default(), &mut warnings));
                                files += 1;
                            }
                            Err(err) => warnings.push(format!("{}: {err}", e.display())),
                        }
                    }
                }
            }
            if files > 0 {
                warnings.sort(); warnings.dedup();
                menus.sort_by_key(|m| menu_rank(m));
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
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Splash,
    Loader,
    Main,
    Gallery,
}

/// Satu jendela anak MDI (menu + form descriptor yang dibuka).
#[derive(Clone, Copy, PartialEq)]
struct ChildWin {
    menu: usize,
    form: usize,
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
    terminal_history: Vec<String>,
    terminal_hist_idx: Option<usize>,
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
    // Loader WinBox 3 (Addresses)
    loader_tab: usize,
    loader_selected: Option<usize>,
    keep_password: bool,
    autosave_session: bool,
    open_new_window: bool,
    auto_reconnect: bool,
    loader_note: String,
    loader_session: String,
    loader_group: String,
    loader_romon: String,
    loader_find: String,
    // MDI jendela utama
    children: Vec<ChildWin>,
    expanded: std::collections::HashSet<String>,
    show_terminal: bool,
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


// ---------- Pohon menu WinBox 3 ----------
// Urutan/struktur persis menu kiri WinBox 3; submenu dari grup
// descriptor. Menu descriptor di luar daftar inti (versi RouterOS
// lebih baru) tetap tampil sesudahnya — tidak ada yang hilang.
const WINBOX_TREE: &[&str] = &[
    "Quick Set", "CAPsMAN", "Interfaces", "Wireless", "Bridge", "PPP",
    "Switch", "Mesh", "IP", "MPLS", "Routing", "System", "Queues",
    "Files", "Log", "RADIUS", "Tools", "New Terminal", "Make Supout.rif",
];
const WINBOX_GROUPS: &[&str] = &["Switch", "IP", "MPLS", "Routing", "System", "Tools"];

fn menu_rank(m: &Menu) -> (usize, usize, String) {
    // Inti WinBox 3 dulu sesuai urutan pohon; submenu mengikuti
    // urutan descriptor (stabil), sisanya di belakang.
    let top = if m.group.is_empty() {
        WINBOX_TREE.iter().position(|t| *t == m.name)
    } else if m.group == "Wireless" {
        WINBOX_TREE.iter().position(|t| *t == m.name)
    } else {
        WINBOX_TREE.iter().position(|t| *t == m.group)
    };
    match top {
        Some(i) => (0, i, String::new()),
        None => (1, 0, format!("{}>{}", m.group, m.name)),
    }
}

enum TreeItem {
    Leaf { label: String, menu: usize },
    Group { label: String, menus: Vec<usize> },
}

fn winbox_tree(menus: &[Menu]) -> Vec<TreeItem> {
    let mut used = vec![false; menus.len()];
    let mut out = Vec::new();
    let find = |menus: &[Menu], group: &str, name: &str| {
        menus.iter().position(|m| m.group == group && m.name == name)
    };
    for label in WINBOX_TREE {
        if WINBOX_GROUPS.contains(label) {
            let subs: Vec<usize> = menus
                .iter()
                .enumerate()
                .filter(|(_, m)| m.group == *label)
                .map(|(i, _)| i)
                .collect();
            if !subs.is_empty() {
                for &i in &subs { used[i] = true; }
                out.push(TreeItem::Group { label: label.to_string(), menus: subs });
                continue;
            }
        }
        // Leaf: top-level, atau menu grup Wireless (CAPsMAN/Wireless).
        let idx = find(menus, "", label)
            .or_else(|| find(menus, "Wireless", label));
        if let Some(i) = idx {
            used[i] = true;
            out.push(TreeItem::Leaf { label: label.to_string(), menu: i });
        } else {
            // Tetap tampil (mis. Quick Set tanpa descriptor): klik
            // memberi status jujur, bukan menu hilang.
            out.push(TreeItem::Leaf { label: label.to_string(), menu: usize::MAX });
        }
    }
    // Sisa descriptor: grup lain (IPv6/IoT/Dude/...) lalu leaf lain.
    let mut rest_groups: Vec<String> = Vec::new();
    for (i, m) in menus.iter().enumerate() {
        if !used[i] && !m.group.is_empty() && !rest_groups.contains(&m.group) {
            rest_groups.push(m.group.clone());
        }
    }
    for g in rest_groups {
        let subs: Vec<usize> = menus
            .iter()
            .enumerate()
            .filter(|(i, m)| !used[*i] && m.group == g)
            .map(|(i, _)| i)
            .collect();
        for &i in &subs { used[i] = true; }
        out.push(TreeItem::Group { label: g, menus: subs });
    }
    for (i, m) in menus.iter().enumerate() {
        if !used[i] {
            out.push(TreeItem::Leaf { label: m.name.clone(), menu: i });
        }
    }
    out
}

/// Ikon menu kecil digambar vektor (tanpa aset/font emoji).
fn draw_menu_icon(p: &egui::Painter, rect: egui::Rect, label: &str, color: egui::Color32) {
    let c = rect.center();
    let s = egui::Stroke::new(1.4_f32, color);
    match label {
        "Quick Set" => {
            let pts = vec![
                c + egui::vec2(1.0, -7.0), c + egui::vec2(-4.0, 1.0),
                c + egui::vec2(0.0, 1.0), c + egui::vec2(-1.0, 7.0),
                c + egui::vec2(4.0, -1.0), c + egui::vec2(0.0, -1.0),
            ];
            p.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        "CAPsMAN" | "Wireless" | "WiFi" => {
            let base = c + egui::vec2(0.0, 5.0);
            for r in [3.5, 6.0, 8.5] {
                let pts: Vec<egui::Pos2> = (0..=12).map(|i| {
                    let a = std::f32::consts::PI * (0.78 + 0.44 * i as f32 / 12.0);
                    base + egui::vec2(r * a.cos(), -r * a.sin())
                }).collect();
                p.add(egui::Shape::line(pts, s));
            }
            p.circle_filled(base, 1.6, color);
        }
        "Interfaces" | "Switch" => {
            p.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(13.0, 8.0)), 1.0, s);
            for dx in [-4.0, 0.0, 4.0] {
                p.line_segment([c + egui::vec2(dx, 4.0), c + egui::vec2(dx, 7.0)], s);
                p.circle_filled(c + egui::vec2(dx, -1.0), 1.2, color);
            }
        }
        "Bridge" => {
            p.line_segment([c + egui::vec2(-7.0, 4.0), c + egui::vec2(7.0, 4.0)], s);
            p.circle_stroke(c + egui::vec2(0.0, 4.0), 6.0, s);
            for dx in [-4.0, 0.0, 4.0] {
                p.line_segment([c + egui::vec2(dx, 4.0), c + egui::vec2(dx, -1.0)], s);
            }
        }
        "PPP" | "RADIUS" => {
            p.circle_stroke(c + egui::vec2(-2.5, -2.5), 3.0, s);
            p.circle_stroke(c + egui::vec2(3.5, 3.5), 3.0, s);
            p.line_segment([c + egui::vec2(-0.5, -0.5), c + egui::vec2(1.5, 1.5)], s);
        }
        "Mesh" => {
            let pts = [
                c + egui::vec2(-6.0, -4.0), c + egui::vec2(6.0, -4.0),
                c + egui::vec2(0.0, 5.0), c + egui::vec2(-6.0, 5.0),
            ];
            for a in pts { for b in pts { p.line_segment([a, b], egui::Stroke::new(0.8_f32, color)); } }
            for a in pts { p.circle_filled(a, 2.0, color); }
        }
        "IP" | "IPv6" => {
            p.circle_stroke(c, 6.5, s);
            p.line_segment([c + egui::vec2(-6.5, 0.0), c + egui::vec2(6.5, 0.0)], s);
            p.line_segment([c + egui::vec2(0.0, -6.5), c + egui::vec2(0.0, 6.5)], s);
        }
        "MPLS" => {
            p.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(12.0, 7.0)), 1.0, s);
            p.circle_filled(c + egui::vec2(-3.5, 0.0), 1.5, color);
        }
        "Routing" => {
            p.circle_stroke(c, 6.5, s);
            let pts = vec![c + egui::vec2(4.0, -4.0), c + egui::vec2(-1.0, 1.0), c + egui::vec2(-4.0, 4.0), c + egui::vec2(1.0, -1.0)];
            p.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        "System" => {
            p.circle_stroke(c, 3.2, s);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let d = egui::vec2(a.cos(), a.sin());
                p.line_segment([c + d * 4.2, c + d * 6.8], s);
            }
        }
        "Queues" => {
            for (i, h) in [4.0, 8.0, 12.0].iter().enumerate() {
                let x = c.x - 5.0 + i as f32 * 5.0;
                p.rect_filled(egui::Rect::from_min_max(
                    egui::pos2(x - 1.8, c.y + 6.0 - h), egui::pos2(x + 1.8, c.y + 6.0)), 0.0, color);
            }
        }
        "Files" => {
            p.rect_stroke(egui::Rect::from_min_max(c + egui::vec2(-7.0, -3.0), c + egui::vec2(7.0, 6.0)), 1.0, s);
            p.line_segment([c + egui::vec2(-7.0, -3.0), c + egui::vec2(-3.0, -6.0)], s);
            p.line_segment([c + egui::vec2(-3.0, -6.0), c + egui::vec2(2.0, -6.0)], s);
        }
        "Log" => {
            for dy in [-4.5, 0.0, 4.5] {
                p.line_segment([c + egui::vec2(-6.0, dy), c + egui::vec2(6.0, dy)], s);
            }
        }
        "Tools" => {
            p.line_segment([c + egui::vec2(-5.0, 5.0), c + egui::vec2(3.0, -3.0)],
                egui::Stroke::new(2.6_f32, color));
            p.circle_stroke(c + egui::vec2(4.5, -4.5), 3.0, s);
        }
        "New Terminal" => {
            p.rect_filled(egui::Rect::from_center_size(c, egui::vec2(14.0, 11.0)), 1.0, color);
            p.text(c + egui::vec2(-4.0, 0.0), egui::Align2::CENTER_CENTER, ">_",
                egui::FontId::monospace(8.0), egui::Color32::WHITE);
        }
        "Make Supout.rif" => {
            p.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(10.0, 13.0)), 1.0, s);
            for dy in [-2.5, 0.5, 3.5] {
                p.line_segment([c + egui::vec2(-3.0, dy), c + egui::vec2(3.0, dy)], s);
            }
        }
        _ => {
            p.circle_stroke(c, 4.5, s);
            p.circle_filled(c, 1.6, color);
        }
    }
}

impl App {
    fn new(screenshot_path: Option<String>, start: Screen) -> Self {
        let (menus, warnings, descriptor_src) = load_descriptors();
        let session = load_session();
        let selected_menu = menus
            .iter()
            .position(|m| format!("{}>{}", m.group, m.name) == session.selected_menu)
            .or_else(|| menus.iter().position(|m| m.group.is_empty() && m.name == "Interfaces"))
            .unwrap_or(0);
        let first_entry = std::fs::read_to_string(data_dir().join("address-book.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<Entry>>(s.trim_start_matches('\u{feff}')).ok())
            .and_then(|v| v.into_iter().next());
        let entries: Vec<Entry> = std::fs::read_to_string(data_dir().join("address-book.json"))
            .ok()
            .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
            .unwrap_or_default();
        Self {
            screen: start,
            entries,
            form: Entry { port: 8291, ..Default::default() },
            form_password: String::new(),
            form_save_password: false,
            login_host: session.last_host.clone(),
            login_user: first_entry.as_ref().map(|e| e.user.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| "admin".into()),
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
            search: "all".into(),
            terminal: vec![
                "  MikroTik RouterOS terminal (mock lokal — belum terhubung router nyata)".into(),
                "  Ketik 'help'. Terminal M2 nyata aktif sesudah login terbukti.".into(),
                String::new(),
            ],
            terminal_input: String::new(),
            terminal_history: Vec::new(),
            terminal_hist_idx: None,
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
            loader_tab: 0,
            loader_selected: if first_entry.is_some() { Some(0) } else { None },
            keep_password: true,
            autosave_session: false,
            open_new_window: false,
            auto_reconnect: true,
            loader_note: first_entry.as_ref().map(|e| e.note.clone()).unwrap_or_default(),
            loader_session: first_entry.as_ref().map(|e| e.session.clone()).unwrap_or_default(),
            loader_group: first_entry.as_ref().map(|e| e.group_name.clone()).unwrap_or_default(),
            loader_romon: first_entry.as_ref().map(|e| e.romon.clone()).unwrap_or_default(),
            loader_find: String::new(),
            children: vec![ChildWin { menu: selected_menu, form: 0 }],
            expanded: std::collections::HashSet::new(),
            show_terminal: false,
        }
    }

    fn open_child(&mut self, menu: usize, form: usize) {
        if menu >= self.menus.len() { return; }
        self.selected_menu = menu;
        self.selected_form = form;
        self.session.selected_menu =
            format!("{}>{}", self.menus[menu].group, self.menus[menu].name);
        save_session(&self.session);
        if let Some(pos) = self.children.iter().position(|c| c.menu == menu) {
            self.children[pos].form = form;
            let child = self.children.remove(pos);
            self.children.push(child);
        } else {
            self.children.push(ChildWin { menu, form });
        }
    }

    fn goto_loader(&mut self, ctx: &egui::Context) {
        self.screen = Screen::Loader;
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
            "SMI WinBox (Addresses) — settingmikrotikindonesia.com".into()));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
            egui::vec2(940.0, 700.0)));
    }

    fn goto_main(&mut self, ctx: &egui::Context) {
        self.screen = Screen::Main;
        let host = if self.login_host.is_empty() { "mock lokal".to_string() } else { self.login_host.clone() };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
            format!("{}@{} (mock) — SMI WinBox", self.login_user, host)));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
            egui::vec2(1280.0, 800.0)));
    }

    fn reload_entries(&mut self) {
        if let Ok(text) = std::fs::read_to_string(data_dir().join("address-book.json")) {
            if let Ok(entries) = serde_json::from_str::<Vec<Entry>>(text.trim_start_matches('\u{feff}')) {
                self.entries = entries;
            }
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
                    self.goto_loader(ctx);
                }
            });
        });
    }

    /// Loader/address book persis WinBox 3 (Addresses): File/Tools,
    /// Connect To/Login/Password/Session/Note/Group/RoMON Agent,
    /// checkbox kanan, Add/Set + Connect, tab Managed/Neighbors,
    /// tabel Address/User/Session/Note, status "N items".
    fn loader_ui(&mut self, ctx: &egui::Context) {
        // Bilah menu File | Tools
        egui::TopBottomPanel::top("loader-menu")
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(4.0, 1.0)))
            .show(ctx, |ui| {
                ui.visuals_mut().widgets.inactive.bg_fill = ui.visuals().panel_fill;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.horizontal(|ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("New WinBox").clicked() {
                            self.spawn_new_window();
                            ui.close_menu();
                        }
                        if ui.button("New Connection").clicked() {
                            self.login_host.clear();
                            self.login_password.clear();
                            self.loader_selected = None;
                            ui.close_menu();
                        }
                        if ui.button("Neighbors").clicked() {
                            self.loader_tab = 1;
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button("Tools", |ui| {
                        if ui.button("Neighbors (discovery MNDP)").clicked() {
                            self.show_neighbors = true;
                            ui.close_menu();
                        }
                        if ui.button("Pengaturan Shortcut").clicked() {
                            self.show_shortcuts = true;
                            ui.close_menu();
                        }
                        if ui.button(if self.dark_mode { "Mode Terang" } else { "Mode Gelap" }).clicked() {
                            self.toggle_theme();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Chat WhatsApp — Order Jasa Setting MikroTik").clicked() {
                            let _ = open::that(WA_URL);
                            ui.close_menu();
                        }
                        if ui.button("settingmikrotikindonesia.com").clicked() {
                            let _ = open::that(SITE_URL);
                            ui.close_menu();
                        }
                    });
                });
            });
        // Status bar bawah: "N items" + label mock jujur
        egui::TopBottomPanel::bottom("loader-status")
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(6.0, 2.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("{} items", self.entries.len()));
                    ui.separator();
                    ui.label("SMI WinBox — engine mock lokal, belum login router nyata");
                    ui.separator();
                    ui.label(&self.descriptor_src);
                });
            });
        self.neighbor_ui(ctx);
        if self.show_shortcuts {
            self.shortcuts_window(ctx);
        }

        let mut do_connect = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(10.0, 8.0)))
            .show(ctx, |ui| {
                let label_w = 104.0;
                let check_w = 196.0;
                let input_w = (ui.available_width() - label_w - check_w - 18.0).max(220.0);
                let row = |ui: &mut egui::Ui, label: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(label_w, 22.0),
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| { ui.label(label); },
                        );
                        add(ui);
                    });
                    ui.add_space(3.0);
                };
                // Baris 1-4 dengan checkbox kanan seperti WinBox 3
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(label_w, 22.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| { ui.label("Connect To:"); });
                    ui.add_sized([input_w, 22.0], egui::TextEdit::singleline(&mut self.login_host));
                    ui.checkbox(&mut self.keep_password, "Keep Password");
                });
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(label_w, 22.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| { ui.label("Login:"); });
                    ui.add_sized([input_w, 22.0], egui::TextEdit::singleline(&mut self.login_user));
                    ui.checkbox(&mut self.autosave_session, "Autosave Session");
                });
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(label_w, 22.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| { ui.label("Password:"); });
                    let resp = ui.add_sized([input_w, 22.0],
                        egui::TextEdit::singleline(&mut self.login_password).password(true));
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        do_connect = true;
                    }
                    ui.checkbox(&mut self.open_new_window, "Open In New Window");
                });
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(label_w, 22.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| { ui.label("Session:"); });
                    let mut sessions: Vec<String> = self.entries.iter()
                        .map(|e| e.session.clone()).filter(|s| !s.is_empty()).collect();
                    sessions.sort(); sessions.dedup();
                    ui.add_sized([input_w - 92.0, 22.0],
                        egui::TextEdit::singleline(&mut self.loader_session));
                    ui.menu_button("v", |ui| {
                        for sname in &sessions {
                            if ui.button(sname).clicked() {
                                self.loader_session = sname.clone();
                                ui.close_menu();
                            }
                        }
                        if sessions.is_empty() { ui.weak("(belum ada sesi tersimpan)"); }
                    });
                    if ui.add_sized([64.0, 22.0], egui::Button::new("Browse...")).clicked() {
                        self.status = "Browse sesi: pilih dari daftar ▾ atau ketik nama sesi.".into();
                    }
                    ui.checkbox(&mut self.auto_reconnect, "Auto Reconnect");
                });
                ui.add_space(3.0);
                row(ui, "Note:", &mut |ui: &mut egui::Ui| {
                    ui.add_sized([input_w, 22.0], egui::TextEdit::singleline(&mut self.loader_note));
                });
                row(ui, "Group:", &mut |ui: &mut egui::Ui| {
                    ui.add_sized([input_w - 28.0, 22.0],
                        egui::TextEdit::singleline(&mut self.loader_group));
                    let mut groups: Vec<String> = self.entries.iter()
                        .map(|e| e.group_name.clone()).filter(|s| !s.is_empty()).collect();
                    groups.sort(); groups.dedup();
                    ui.menu_button("v", |ui| {
                        for g in &groups {
                            if ui.button(g).clicked() {
                                self.loader_group = g.clone();
                                ui.close_menu();
                            }
                        }
                        if groups.is_empty() { ui.weak("(belum ada grup)"); }
                    });
                });
                row(ui, "RoMON Agent:", &mut |ui: &mut egui::Ui| {
                    ui.add_sized([input_w - 28.0, 22.0],
                        egui::TextEdit::singleline(&mut self.loader_romon));
                    ui.menu_button("v", |ui| {
                        if ui.button(&self.login_host.clone()).clicked() {
                            self.loader_romon = self.login_host.clone();
                            ui.close_menu();
                        }
                    });
                });
                // Add/Set kiri, Connect kanan
                ui.horizontal(|ui| {
                    ui.add_space(label_w + 4.0);
                    if ui.add_sized([84.0, 24.0], egui::Button::new("Add/Set")).clicked() {
                        self.loader_add_set();
                    }
                    let spacer = (ui.available_width() - 92.0).max(0.0);
                    ui.add_space(spacer);
                    let connect = egui::Button::new(
                        egui::RichText::new("Connect").strong())
                        .stroke(egui::Stroke::new(1.2_f32, egui::Color32::from_rgb(60, 60, 60)));
                    if ui.add_sized([84.0, 24.0], connect).clicked() {
                        do_connect = true;
                    }
                });
                ui.add_space(6.0);
                ui.separator();
                // Tab Managed | Neighbors
                ui.horizontal(|ui| {
                    for (i, name) in ["Managed", "Neighbors"].iter().enumerate() {
                        let sel = self.loader_tab == i;
                        let fill = if sel {
                            if self.dark_mode { egui::Color32::from_rgb(55,55,58) }
                            else { egui::Color32::WHITE }
                        } else if self.dark_mode { egui::Color32::from_rgb(40,40,42) }
                        else { egui::Color32::from_rgb(232,232,232) };
                        if ui.add(egui::Button::new(*name).fill(fill)
                            .stroke(egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(160,160,160))))
                            .clicked() {
                            self.loader_tab = i;
                        }
                    }
                });
                if self.loader_tab == 1 {
                    // Neighbors persis WinBox 3: discovery MNDP
                    // otomatis saat tab dibuka, tabel real-time,
                    // klik mengisi Connect To, double-click connect.
                    if self.discovery.is_none() {
                        match neighbor::Discovery::start() {
                            Ok(d) => { self.discovery = Some(d);
                                self.status = "Discovery MNDP berjalan (UDP 5678)…".into(); }
                            Err(e) => self.status = e,
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Refresh").clicked() {
                            self.discovery = None;
                            match neighbor::Discovery::start() {
                                Ok(d) => { self.discovery = Some(d);
                                    self.status = "Refresh Neighbors: request discovery terkirim…".into(); }
                                Err(e) => self.status = e,
                            }
                        }
                        if self.discovery.is_some() { ui.spinner(); }
                        ui.label(format!("{} neighbors", self.neighbors.devices.len()));
                    });
                    let rows: Vec<neighbor::Neighbor> = self.neighbors.sorted().into_iter().cloned().collect();
                    let total_w = ui.available_width();
                    let cols = [0.22,0.16,0.16,0.14,0.18,0.14];
                    let headers = ["Identity","Address","MAC Address","Version","Board","Uptime"];
                    let (hrect,_) = ui.allocate_exact_size(egui::vec2(total_w,20.0), egui::Sense::hover());
                    let hp = ui.painter_at(hrect);
                    hp.rect_filled(hrect,0.0,egui::Color32::from_rgb(240,240,240));
                    let mut hx = hrect.left();
                    for (i,h) in headers.iter().enumerate() {
                        hp.text(egui::pos2(hx+4.0,hrect.center().y),egui::Align2::LEFT_CENTER,*h,
                            egui::FontId::proportional(12.0),egui::Color32::BLACK);
                        hx += total_w*cols[i];
                    }
                    let table_h = (ui.available_height()-28.0).max(80.0);
                    let mut pick: Option<neighbor::Neighbor> = None;
                    let mut connect_pick: Option<neighbor::Neighbor> = None;
                    egui::ScrollArea::vertical().id_salt("loader-neighbors")
                        .max_height(table_h).min_scrolled_height(table_h)
                        .auto_shrink([false,false]).show(ui, |ui| {
                        for (ri,n) in rows.iter().enumerate() {
                            let addr = n.ipv4.map(|ip| ip.to_string())
                                .or_else(|| n.ipv6.map(|ip| ip.to_string())).unwrap_or_default();
                            let cells = [n.display_name(), addr,
                                n.mac.as_ref().map(neighbor::format_mac).unwrap_or_default(),
                                n.version.clone(), n.board.clone(),
                                n.uptime_secs.map(|u| format!("{}d {}j", u/86400, (u%86400)/3600)).unwrap_or_default()];
                            let (rect,resp) = ui.allocate_exact_size(egui::vec2(total_w,19.0), egui::Sense::click());
                            let selected = self.neighbor_selected.as_deref() == Some(&n.key());
                            let rp = ui.painter_at(rect);
                            rp.rect_filled(rect,0.0,if selected { egui::Color32::from_rgb(0,120,215) }
                                else if ri%2==1 { egui::Color32::from_rgb(247,247,247) } else { egui::Color32::WHITE });
                            let fg = if selected { egui::Color32::WHITE } else { egui::Color32::BLACK };
                            let mut cx = rect.left();
                            for (ci,cell) in cells.iter().enumerate() {
                                rp.text(egui::pos2(cx+4.0,rect.center().y),egui::Align2::LEFT_CENTER,cell,
                                    egui::FontId::proportional(12.0),fg);
                                cx += total_w*cols[ci];
                            }
                            if resp.clicked() { pick = Some(n.clone()); }
                            if resp.double_clicked() { connect_pick = Some(n.clone()); }
                        }
                    });
                    if let Some(n) = pick {
                        self.neighbor_selected = Some(n.key());
                        if let Some(ip) = n.ipv4 { self.login_host = ip.to_string(); }
                        else if let Some(mac) = n.mac { self.login_host = neighbor::format_mac(&mac); }
                        self.loader_note = n.display_name();
                    }
                    if let Some(n) = connect_pick {
                        if let Some(ip) = n.ipv4 { self.login_host = ip.to_string(); }
                        else if let Some(mac) = n.mac { self.login_host = neighbor::format_mac(&mac); }
                        do_connect = true;
                    }
                    if !self.status.is_empty() { ui.weak(&self.status); }
                    // do_connect diproses di akhir loader_ui
                    if do_connect { self.loader_connect(ctx); }
                    return;
                }
                // Toolbar tabel: - | filter | Set Master Password ... Find | all
                ui.horizontal(|ui| {
                    let has_sel = self.loader_selected.is_some();
                    if ui.add_enabled(has_sel, egui::Button::new("−"))
                        .on_hover_text("Remove alamat terpilih").clicked() {
                        if let Some(i) = self.loader_selected.take() {
                            if i < self.entries.len() {
                                let removed = self.entries.remove(i);
                                self.save_entries();
                                self.status = format!("Alamat {} dihapus dari address book.", removed.host);
                            }
                        }
                    }
                    if ui.button("Refresh").on_hover_text("Refresh address book (F5)").clicked() {
                        self.reload_entries();
                        self.status = "Address book di-refresh.".into();
                    }
                    if ui.button("Filter").on_hover_text("Filter").clicked() {
                        self.status = "Filter: ketik di Find untuk menyaring alamat.".into();
                    }
                    if ui.button("Set Master Password").clicked() {
                        self.status = "Master password belum aktif — password tersimpan terenkripsi lokal per instalasi.".into();
                    }
                    let spacer = (ui.available_width() - 330.0).max(0.0);
                    ui.add_space(spacer);
                    ui.add_sized([120.0, 21.0],
                        egui::TextEdit::singleline(&mut self.loader_find).hint_text("Find"));
                    ui.add_sized([170.0, 21.0],
                        egui::TextEdit::singleline(&mut self.search).hint_text("all"));
                    ui.label("v");
                });
                ui.add_space(2.0);
                self.loader_table(ui);
                if !self.status.is_empty() {
                    ui.add_space(3.0);
                    ui.weak(&self.status);
                }
            });
        if do_connect {
            self.loader_connect(ctx);
        }
    }

    fn loader_table(&mut self, ui: &mut egui::Ui) {
        let find = self.loader_find.to_lowercase();
        let group_filter = self.search.to_lowercase();
        let rows: Vec<usize> = self.entries.iter().enumerate()
            .filter(|(_, e)| {
                (find.is_empty() || format!("{} {} {} {}", e.host, e.user, e.note, e.session)
                    .to_lowercase().contains(&find))
                && (group_filter.is_empty() || group_filter == "all"
                    || e.group_name.to_lowercase().contains(&group_filter))
            })
            .map(|(i, _)| i).collect();
        let total_w = ui.available_width();
        let cols = [0.36, 0.20, 0.22, 0.22];
        let headers = ["Address", "User", "Session", "Note"];
        let dark = self.dark_mode;
        let header_fill = if dark { egui::Color32::from_rgb(48,48,52) }
            else { egui::Color32::from_rgb(240,240,240) };
        let border = if dark { egui::Color32::from_rgb(80,80,84) }
            else { egui::Color32::from_rgb(200,200,200) };
        // Header kolom abu
        let (hrect, _) = ui.allocate_exact_size(egui::vec2(total_w, 20.0), egui::Sense::hover());
        let p = ui.painter_at(hrect);
        p.rect_filled(hrect, 0.0, header_fill);
        p.rect_stroke(hrect, 0.0, egui::Stroke::new(0.8_f32, border));
        let mut x = hrect.left();
        for (i, h) in headers.iter().enumerate() {
            let w = total_w * cols[i];
            p.text(egui::pos2(x + 4.0, hrect.center().y), egui::Align2::LEFT_CENTER,
                *h, egui::FontId::proportional(12.0), ui.visuals().text_color());
            if i > 0 {
                p.line_segment([egui::pos2(x, hrect.top()), egui::pos2(x, hrect.bottom())],
                    egui::Stroke::new(0.8_f32, border));
            }
            x += w;
        }
        let mut clicked: Option<usize> = None;
        let mut double: Option<usize> = None;
        let table_h = (ui.available_height() - 28.0).max(80.0);
        egui::Frame::none()
            .fill(if dark { egui::Color32::from_rgb(37,37,40) } else { egui::Color32::WHITE })
            .stroke(egui::Stroke::new(0.8_f32, border))
            .show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("loader-rows")
            .max_height(table_h)
            .min_scrolled_height(table_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (ri, &i) in rows.iter().enumerate() {
                    let e = &self.entries[i];
                    let addr = if e.port == 8291 || e.port == 0 { e.host.clone() }
                        else { format!("{}:{}", e.host, e.port) };
                    let cells = [addr, e.user.clone(), e.session.clone(), e.note.clone()];
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(total_w, 19.0), egui::Sense::click());
                    let selected = self.loader_selected == Some(i);
                    let p = ui.painter_at(rect);
                    let fill = if selected {
                        egui::Color32::from_rgb(0, 120, 215)
                    } else if ri % 2 == 1 {
                        if dark { egui::Color32::from_rgb(42,42,45) }
                        else { egui::Color32::from_rgb(247,247,247) }
                    } else if dark { egui::Color32::from_rgb(37,37,40) }
                    else { egui::Color32::WHITE };
                    p.rect_filled(rect, 0.0, fill);
                    let fg = if selected { egui::Color32::WHITE } else { ui.visuals().text_color() };
                    let mut cx = rect.left();
                    for (ci, cell) in cells.iter().enumerate() {
                        let w = total_w * cols[ci];
                        p.text(egui::pos2(cx + 4.0, rect.center().y),
                            egui::Align2::LEFT_CENTER, cell,
                            egui::FontId::proportional(12.0), fg);
                        cx += w;
                    }
                    if resp.double_clicked() { double = Some(i); }
                    else if resp.clicked() { clicked = Some(i); }
                }
                if rows.is_empty() {
                    ui.weak("Belum ada alamat tersimpan. Isi Connect To lalu Add/Set.");
                }
            });
            });
        if let Some(i) = clicked.or(double) {
            self.loader_selected = Some(i);
            let e = self.entries[i].clone();
            self.login_host = if e.port == 8291 || e.port == 0 { e.host.clone() }
                else { format!("{}:{}", e.host, e.port) };
            self.login_user = e.user.clone();
            self.loader_note = e.note.clone();
            self.loader_session = e.session.clone();
            self.loader_group = e.group_name.clone();
            self.loader_romon = e.romon.clone();
            self.login_password = e.password_enc.as_deref()
                .and_then(decrypt_password).unwrap_or_default();
        }
        if double.is_some() {
            self.status = "Klik Connect untuk membuka sesi (mock lokal).".into();
        }
    }

    fn loader_add_set(&mut self) {
        let host = self.login_host.trim().to_string();
        if host.is_empty() {
            self.status = "Connect To kosong — isi alamat dulu.".into();
            return;
        }
        let (addr, port) = match host.rsplit_once(':') {
            Some((h, p)) if p.parse::<u16>().is_ok() && !h.is_empty() =>
                (h.to_string(), p.parse::<u16>().unwrap()),
            _ => (host.clone(), 8291),
        };
        let entry = Entry {
            name: if self.loader_note.is_empty() { addr.clone() } else { self.loader_note.clone() },
            host: addr.clone(),
            port,
            user: self.login_user.clone(),
            note: self.loader_note.clone(),
            session: self.loader_session.clone(),
            group_name: self.loader_group.clone(),
            romon: self.loader_romon.clone(),
            password_enc: if self.keep_password && !self.login_password.is_empty() {
                Some(encrypt_password(&self.login_password))
            } else { None },
        };
        if let Some(i) = self.entries.iter().position(|e| e.host == addr && e.user == entry.user) {
            self.entries[i] = entry;
            self.loader_selected = Some(i);
            self.status = format!("Alamat {addr} diperbarui (Add/Set).");
        } else {
            self.entries.push(entry);
            self.loader_selected = Some(self.entries.len() - 1);
            self.status = format!("Alamat {addr} ditambahkan ke address book.");
        }
        self.save_entries();
    }

    /// New WinBox: proses/jendela baru, jendela lama tetap hidup
    /// persis WinBox 3 (multi-jendela multi-router bersamaan).
    fn spawn_new_window(&mut self) {
        match std::env::current_exe() {
            Ok(exe) => {
                match std::process::Command::new(exe).arg("--loader").spawn() {
                    Ok(_) => self.status = "Jendela SMI WinBox baru dibuka; jendela ini tetap hidup.".into(),
                    Err(e) => self.status = format!("Gagal membuka jendela baru: {e}"),
                }
            }
            Err(e) => self.status = format!("Gagal membuka jendela baru: {e}"),
        }
    }

    fn loader_connect(&mut self, ctx: &egui::Context) {
        if self.login_host.trim().is_empty() {
            self.status = "Connect To kosong — isi alamat router dulu.".into();
            return;
        }
        self.session.last_host = self.login_host.clone();
        save_session(&self.session);
        if self.open_new_window {
            // Open In New Window: proses baru, loader ini tetap.
            self.spawn_new_window();
            if !self.keep_password { self.login_password.clear(); }
            return;
        }
        if false {
            let n = self.router_tabs.len();
            self.router_tabs.push(RouterTab {
                name: self.login_host.clone(),
                host: self.login_host.clone(),
                color: TAB_COLORS[n % TAB_COLORS.len()],
            });
            self.active_tab = n;
        } else if let Some(tab) = self.router_tabs.get_mut(self.active_tab) {
            tab.name = self.login_host.clone();
            tab.host = self.login_host.clone();
        }
        self.connect_mock();
        if !self.keep_password {
            self.login_password.clear();
        }
        self.goto_main(ctx);
    }

    fn shortcuts_window(&mut self, ctx: &egui::Context) {
        let mut open = true;
        egui::Window::new("Pengaturan Shortcut").open(&mut open).show(ctx, |ui| {
            ui.label("Ubah kombinasi lalu klik Simpan. Format: Ctrl+Shift+K, F5, Ctrl+Tab.");
            let mut changed = false;
            for (label, value) in self.keymap.rows() {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(190.0, 20.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| { ui.label(label); });
                    if ui.text_edit_singleline(value).changed() { changed = true; }
                });
            }
            if ui.button("Simpan shortcut").clicked() || changed {
                self.keymap.save();
            }
            if ui.button("Reset bawaan").clicked() {
                self.keymap = Keymap::default();
                self.keymap.save();
            }
        });
        self.show_shortcuts = open;
    }

    fn gallery_ui(&mut self, ctx: &egui::Context) {
        // Galeri widget H-FIELD inti (Batch 5): tampil -> edit -> simpan,
        // kolom kanonik membuktikan nilai wire yang tersimpan.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Galeri Widget Field — 75 Tipe Inventaris SMI WinBox");
                if ui.button(if self.dark_mode { "Terang" } else { "Gelap" }).clicked() {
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
            self.goto_loader(ctx);
        }
        if combo_matches(ctx, &km.close_window) {
            if self.show_terminal {
                self.show_terminal = false;
            } else {
                self.children.pop();
            }
            self.status = "Jendela anak ditutup.".into();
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
            self.show_terminal = true;
        }
        if combo_matches(ctx, &km.address_book) {
            self.goto_loader(ctx);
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

        // Tanpa heading clutter: judul ada di titlebar jendela anak,
        // label mock jujur ada di status bar bawah.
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
                        .add_enabled(form.can_add(), egui::Button::new("+ Add"))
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
                        .add_enabled(has_sel && form.can_remove(), egui::Button::new("− Remove"))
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
                        .add_enabled(has_sel && form.can_edit_rows(), egui::Button::new("^ Move"))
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
                        .add_enabled(has_sel && form.can_edit_rows(), egui::Button::new("v Move"))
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
                    ui.label("Comment:");
                    ui.text_edit_singleline(&mut self.comment_draft);
                    if ui
                        .add_enabled(form.can_edit_rows(), egui::Button::new("Set"))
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
                // Tabel grid rapat WinBox: header abu, baris
                // selang-seling, seleksi biru sepenuh baris.
                let cols: Vec<&Field> = form.fields.iter()
                    .filter(|f| !f.nonpublic).take(6).collect();
                let total_w = ui.available_width();
                let ncols = cols.len() + 2; // # + field + Comment
                let first_w = 44.0;
                let rest_w = ((total_w - first_w) / (ncols - 1) as f32).max(70.0);
                let dark = self.dark_mode;
                let header_fill = if dark { egui::Color32::from_rgb(48,48,52) }
                    else { egui::Color32::from_rgb(237,237,237) };
                let border = if dark { egui::Color32::from_rgb(80,80,84) }
                    else { egui::Color32::from_rgb(200,200,200) };
                let (hrect, _) = ui.allocate_exact_size(
                    egui::vec2(total_w, 20.0), egui::Sense::hover());
                {
                    let p = ui.painter_at(hrect);
                    p.rect_filled(hrect, 0.0, header_fill);
                    p.rect_stroke(hrect, 0.0, egui::Stroke::new(0.8_f32, border));
                    let mut headers = vec!["#".to_string()];
                    headers.extend(cols.iter().map(|f| f.name.clone()));
                    headers.push("Comment".into());
                    let mut x = hrect.left();
                    for (i, h) in headers.iter().enumerate() {
                        let w = if i == 0 { first_w } else { rest_w };
                        p.text(egui::pos2(x + 4.0, hrect.center().y),
                            egui::Align2::LEFT_CENTER, h,
                            egui::FontId::proportional(12.0), ui.visuals().text_color());
                        if i > 0 {
                            p.line_segment(
                                [egui::pos2(x, hrect.top()), egui::pos2(x, hrect.bottom())],
                                egui::Stroke::new(0.8_f32, border));
                        }
                        x += w;
                    }
                }
                let mut picked: Option<(u64, String)> = None;
                let mut edit_row: Option<u64> = None;
                egui::Frame::none()
                    .fill(if dark { egui::Color32::from_rgb(37,37,40) } else { egui::Color32::WHITE })
                    .stroke(egui::Stroke::new(0.8_f32, border))
                    .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("map-rows")
                    .max_height(420.0)
                    .min_scrolled_height(300.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (ri, row) in rt.store.rows.clone().iter().enumerate() {
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(total_w, 19.0), egui::Sense::click());
                            let selected = rt.selected_row == Some(row.id);
                            let p = ui.painter_at(rect);
                            let fill = if selected {
                                egui::Color32::from_rgb(0, 120, 215)
                            } else if ri % 2 == 1 {
                                if dark { egui::Color32::from_rgb(42,42,45) }
                                else { egui::Color32::from_rgb(247,247,247) }
                            } else if dark { egui::Color32::from_rgb(37,37,40) }
                            else { egui::Color32::WHITE };
                            p.rect_filled(rect, 0.0, fill);
                            let fg = if selected { egui::Color32::WHITE }
                                else if row.disabled {
                                    egui::Color32::from_rgb(140,140,140)
                                } else { ui.visuals().text_color() };
                            let mut cells = vec![row.id.to_string()];
                            for f in &cols {
                                let v = row.values.get(&f.id).cloned().unwrap_or_default();
                                cells.push(field::display(&f.spec, &v));
                            }
                            cells.push(row.comment.clone());
                            let mut x = rect.left();
                            for (i, cell) in cells.iter().enumerate() {
                                let w = if i == 0 { first_w } else { rest_w };
                                p.text(egui::pos2(x + 4.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER, cell,
                                    egui::FontId::proportional(12.0), fg);
                                x += w;
                            }
                            if resp.double_clicked() {
                                edit_row = Some(row.id);
                                picked = Some((row.id, row.comment.clone()));
                            } else if resp.clicked() {
                                picked = Some((row.id, row.comment.clone()));
                            }
                        }
                        if rt.store.rows.is_empty() {
                            ui.weak("Tidak ada baris (mock).");
                        }
                    });
                    });
                if let Some((id, comment)) = picked {
                    rt.selected_row = Some(id);
                    self.comment_draft = comment;
                }
                if let Some(id) = edit_row {
                    if form.can_edit_rows() {
                        if let Some(row) = rt.store.rows.iter()
                            .find(|r| r.id == id).cloned() {
                            rt.dialog = Some(engine::EditDialog::edit(&row));
                        }
                    }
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

        // Dialog edit map floating bertab (apply/cancel), seperti
        // dialog WinBox: tab dari descriptor, OK/Cancel/Apply.
        if let Some(mut dialog) = rt.dialog.take() {
            for f in form.fields.iter() {
                let v = dialog.draft.entry(f.id.clone())
                    .or_insert_with(|| f.spec.default_canonical()).clone();
                self.values.insert(format!("dialog:{}", f.id), v);
            }
            let mut open = true;
            let mut apply = false;
            let mut cancel = false;
            let title = match dialog.mode {
                engine::DialogMode::Add => format!("New {} (mock)", form.title),
                engine::DialogMode::Edit(id) => format!("{} #{} (mock)", form.title, id),
            };
            egui::Window::new(title)
                .id(egui::Id::new(("edit-dialog", &runtime_key)))
                .open(&mut open)
                .default_width(560.0)
                .show(ui.ctx(), |ui| {
                    let mut rctx = cond::RenderCtx {
                        values: &mut self.values,
                        states: &mut self.field_states,
                        caps: &caps,
                        key_prefix: "dialog:".into(),
                        name_values: name_values.clone(),
                        read_only: false,
                        makero_conds: makero_conds.clone(),
                        aliases: aliases.clone(),
                        action: &mut cond_action,
                    };
                    egui::ScrollArea::vertical().id_salt("dialog-fields")
                        .max_height(440.0).show(ui, |ui| {
                            cond::render_tabbed(ui, &mut rctx, &mut self.cond_state,
                                &nodes, &conds, &format!("dialog:{runtime_key}"));
                        });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Comment");
                        ui.add_sized([220.0, 21.0],
                            egui::TextEdit::singleline(&mut dialog.comment));
                        ui.checkbox(&mut dialog.disabled, "Disabled");
                    });
                    ui.horizontal(|ui| {
                        let spacer = (ui.available_width() - 230.0).max(0.0);
                        ui.add_space(spacer);
                        if ui.add_sized([70.0, 23.0], egui::Button::new("OK")).clicked() {
                            apply = true;
                        }
                        if ui.add_sized([70.0, 23.0], egui::Button::new("Cancel")).clicked() {
                            cancel = true;
                        }
                        if ui.add_sized([70.0, 23.0], egui::Button::new("Apply")).clicked() {
                            apply = true;
                        }
                    });
                    if dialog.dirty() {
                        ui.weak("ada perubahan belum diterapkan");
                    }
                });
            for f in form.fields.iter() {
                if let Some(v) = self.values.get(&format!("dialog:{}", f.id)) {
                    dialog.draft.insert(f.id.clone(), v.clone());
                }
            }
            if apply {
                let result =
                    self.safe_mode
                        .dialog_apply(dialog, &runtime_key, &mut rt.store, &mut rt.item);
                if let Some(outcome) = self.report_submit("Baris dialog", result) {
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
                            self.show_neighbors = false;
                            self.goto_main(ctx);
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
                                    session: String::new(),
                                    group_name: String::new(),
                                    romon: String::new(),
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
            self.shortcuts_window(ctx);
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
                            let label = if m.group.is_empty() { m.name.clone() }
                                else { format!("{} > {}", m.group, m.name) };
                            if q.is_empty() || label.to_lowercase().contains(&q) {
                                if ui.selectable_label(false, label).clicked() { jump = Some(i); }
                            }
                        }
                        for (label, act) in [("Aksi: Safe Mode toggle", 1), ("Aksi: Reconnect", 2), ("Aksi: Grafik traffic", 3), ("Aksi: Pengaturan shortcut", 4), ("Aksi: New Terminal", 5), ("Aksi: Addresses (loader)", 6)] {
                            if q.is_empty() || label.to_lowercase().contains(&q) {
                                if ui.selectable_label(false, label).clicked() {
                                    match act {
                                        1 => self.toggle_safe_mode(),
                                        2 => self.session_dropped(),
                                        3 => self.show_graph = true,
                                        4 => self.show_shortcuts = true,
                                        5 => self.show_terminal = true,
                                        _ => self.goto_loader(ctx),
                                    }
                                    self.palette_open = false;
                                }
                            }
                        }
                    });
                    if let Some(i) = jump {
                        self.open_child(i, 0);
                        self.palette_open = false;
                    }
                });
            self.palette_open = open && self.palette_open;
        }

        // Toolbar atas ramping ala WinBox 3
        egui::TopBottomPanel::top("toolbar")
            .exact_height(30.0)
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(4.0, 3.0)))
            .show(ctx, |ui| {
                ui.visuals_mut().widgets.inactive.bg_fill = ui.visuals().panel_fill;
                ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
                ui.horizontal(|ui| {
                    if ui.button("Addresses").on_hover_text("Kembali ke loader/address book").clicked() {
                        self.goto_loader(ctx);
                    }
                    if ui.button("New WinBox").on_hover_text("Jendela baru, jendela ini tetap hidup").clicked() {
                        self.spawn_new_window();
                    }
                    if ui.button("New Terminal").clicked() {
                        self.show_terminal = true;
                    }
                    if ui.button("Refresh").on_hover_text("Refresh jendela aktif (F5)").clicked() {
                        self.status = "Jendela aktif di-refresh (mock).".into();
                    }
                    if ui.button("Neighbors").clicked() {
                        self.show_neighbors = !self.show_neighbors;
                    }
                    if ui.button("Grafik").clicked() {
                        self.show_graph = !self.show_graph;
                    }
                    // Tab multi-router ringkas
                    ui.separator();
                    let mut switch: Option<usize> = None;
                    let mut close: Option<usize> = None;
                    for (i, tab) in self.router_tabs.iter().enumerate() {
                        let c = egui::Color32::from_rgb(tab.color[0], tab.color[1], tab.color[2]);
                        ui.colored_label(c, "●");
                        if ui.selectable_label(i == self.active_tab, &tab.name).clicked() { switch = Some(i); }
                        if self.router_tabs.len() > 1 && ui.small_button("×").clicked() { close = Some(i); }
                    }
                    if ui.small_button("+").on_hover_text("Router baru (loader)").clicked() {
                        self.goto_loader(ctx);
                    }
                    if let Some(i) = switch {
                        self.active_tab = i;
                        self.login_host = self.router_tabs[i].host.clone();
                    }
                    if let Some(i) = close {
                        self.router_tabs.remove(i);
                        self.active_tab = self.active_tab.min(self.router_tabs.len() - 1);
                    }
                    // Kanan: Safe Mode + tema + WA
                    let right_w = 300.0;
                    let spacer = (ui.available_width() - right_w).max(0.0);
                    ui.add_space(spacer);
                    let fill = match self.safe_mode.state() {
                        safe_mode::SafeModeState::Off =>
                            if self.dark_mode { egui::Color32::from_rgb(70,70,74) }
                            else { egui::Color32::from_rgb(225,225,225) },
                        safe_mode::SafeModeState::On => egui::Color32::from_rgb(185, 28, 28),
                        safe_mode::SafeModeState::PendingCommit { .. } =>
                            egui::Color32::from_rgb(194, 65, 12),
                        safe_mode::SafeModeState::RolledBack { .. } =>
                            egui::Color32::from_rgb(109, 40, 217),
                    };
                    let fg = if self.safe_mode.is_on() || self.dark_mode {
                        egui::Color32::WHITE
                    } else { egui::Color32::from_rgb(30,30,30) };
                    let badge = if self.safe_mode.is_on() {
                        format!("Safe Mode ON — {} tertahan", self.safe_mode.queued_len())
                    } else {
                        "Safe Mode".to_string()
                    };
                    if ui.add(egui::Button::new(egui::RichText::new(badge).color(fg)).fill(fill))
                        .on_hover_text(format!(
                            "Toggle Safe Mode ({}) — ON menahan CRUD, lepas = commit, putus = rollback (mock)",
                            self.keymap.safe_mode))
                        .clicked() {
                        self.toggle_safe_mode();
                    }
                    if ui.button(if self.dark_mode { "Light" } else { "Dark" })
                        .on_hover_text("Mode terang/gelap").clicked() {
                        self.toggle_theme();
                    }
                    if ui.button("WhatsApp").on_hover_text("Order jasa setting MikroTik").clicked() {
                        let _ = open::that(WA_URL);
                    }
                });
            });

        // Banner Safe Mode ramping selama ON/commit/rollback
        if !matches!(self.safe_mode.state(), safe_mode::SafeModeState::Off) {
            egui::TopBottomPanel::top("safe-mode-banner")
                .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(8.0, 3.0)))
                .show(ctx, |ui| {
                    let fill = match self.safe_mode.state() {
                        safe_mode::SafeModeState::On => egui::Color32::from_rgb(185, 28, 28),
                        safe_mode::SafeModeState::PendingCommit { .. } =>
                            egui::Color32::from_rgb(194, 65, 12),
                        _ => egui::Color32::from_rgb(109, 40, 217),
                    };
                    egui::Frame::none().fill(fill)
                        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let text = match self.safe_mode.state() {
                                    safe_mode::SafeModeState::On => format!(
                                        "SAFE MODE ON (mock) — {} perubahan tertahan: {}. Lepas = commit, putus = rollback.",
                                        self.safe_mode.queued_len(),
                                        self.safe_mode.queue_labels().join("  •  ")),
                                    safe_mode::SafeModeState::PendingCommit { queued } =>
                                        format!("SAFE MODE COMMIT — menerapkan {queued} perubahan ke engine mock…"),
                                    safe_mode::SafeModeState::RolledBack { discarded } => format!(
                                        "SAFE MODE ROLLBACK — {discarded} perubahan tertahan dibuang; store mock tidak berubah."),
                                    safe_mode::SafeModeState::Off => String::new(),
                                };
                                ui.label(egui::RichText::new(text).strong()
                                    .color(egui::Color32::WHITE));
                                if self.safe_mode.is_on()
                                    && ui.button(format!("Lepas (commit {})", self.safe_mode.queued_len())).clicked() {
                                    self.toggle_safe_mode();
                                }
                                if matches!(self.safe_mode.state(),
                                    safe_mode::SafeModeState::RolledBack { .. })
                                    && ui.button("Tutup").clicked() {
                                    self.safe_mode.acknowledge_rollback();
                                }
                            });
                        });
                });
        }

        // Status bar bawah: status + label mock jujur + descriptor
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(22.0)
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(6.0, 2.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let conn = match &self.conn.state {
                        ConnState::Offline => "Offline".to_string(),
                        ConnState::Connecting => "Connecting…".to_string(),
                        ConnState::ConnectedMock => "Connected (mock lokal)".to_string(),
                        ConnState::Reconnecting { attempt } =>
                            format!("Reconnecting #{attempt} (mock)"),
                    };
                    ui.label(conn);
                    ui.separator();
                    ui.label(egui::RichText::new(&self.status).size(11.5));
                    let spacer = (ui.available_width() - 190.0).max(0.0);
                    ui.add_space(spacer);
                    ui.weak("mock — belum router nyata");
                });
            });

        // Menu kiri vertikal ikon+label urutan WinBox 3
        egui::SidePanel::left("menus")
            .exact_width(172.0)
            .resizable(false)
            .frame(egui::Frame::none().fill(ctx.style().visuals.panel_fill)
                .inner_margin(egui::Margin::symmetric(0.0, 2.0)))
            .show(ctx, |ui| {
                self.menu_tree_ui(ui);
            });

        // Area MDI
        let mdi_fill = if self.dark_mode { egui::Color32::from_rgb(43,43,46) }
            else { egui::Color32::from_rgb(217,217,217) };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(mdi_fill))
            .show(ctx, |_ui| {});

        // Jendela anak MDI bertitlebar
        let children = self.children.clone();
        let mut closed: Vec<usize> = Vec::new();
        for (ci, child) in children.iter().enumerate() {
            let Some(menu) = self.menus.get(child.menu).cloned() else { continue };
            let form = menu.forms.get(child.form).cloned();
            let title = match &form {
                Some(f) if f.title != menu.name => {
                    if menu.group.is_empty() { f.title.clone() }
                    else { format!("{} > {}", menu.group, f.title) }
                }
                _ => if menu.group.is_empty() { menu.name.clone() }
                     else { format!("{} > {}", menu.group, menu.name) },
            };
            let mut open = true;
            let default_pos = egui::pos2(190.0 + (ci % 4) as f32 * 28.0,
                                         48.0 + (ci % 4) as f32 * 28.0);
            let screen = ctx.screen_rect();
            egui::Window::new(title)
                .id(egui::Id::new(("mdi", child.menu)))
                .open(&mut open)
                .collapsible(false)
                .default_pos(default_pos)
                .default_width((screen.width() - 200.0).clamp(560.0, 1500.0))
                .default_height((screen.height() - 110.0).clamp(380.0, 900.0))
                .min_width(480.0)
                .min_height((screen.height() - 150.0).clamp(360.0, 860.0))
                .show(ctx, |ui| {
                    self.child_ui(ui, child.menu, child.form);
                });
            if !open { closed.push(child.menu); }
        }
        if !closed.is_empty() {
            self.children.retain(|c| !closed.contains(&c.menu));
        }
        if self.show_terminal {
            self.terminal_window(ctx);
        }
        if self.show_graph {
            self.graph_window(ctx);
        }
    }

    fn menu_tree_ui(&mut self, ui: &mut egui::Ui) {
        let tree = winbox_tree(&self.menus);
        let mut action: Option<MenuAction> = None;
        egui::ScrollArea::vertical().id_salt("menu-tree").show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            for item in &tree {
                match item {
                    TreeItem::Leaf { label, menu } => {
                        let selected = *menu == self.selected_menu;
                        if menu_row(ui, label, selected, 0, false, false) {
                            action = Some(MenuAction::Leaf(label.clone(), *menu));
                        }
                    }
                    TreeItem::Group { label, menus } => {
                        let expanded = self.expanded.contains(label);
                        let selected = menus.contains(&self.selected_menu) && !expanded;
                        if menu_row(ui, label, selected, 0, true, expanded) {
                            action = Some(MenuAction::Group(label.clone()));
                        }
                        if expanded {
                            for &mi in menus {
                                let m = &self.menus[mi];
                                if !m.tree_visible(mi == self.selected_menu) { continue; }
                                let sel = mi == self.selected_menu;
                                if menu_row(ui, &m.name, sel, 1, false, false) {
                                    action = Some(MenuAction::Leaf(m.name.clone(), mi));
                                }
                            }
                        }
                    }
                }
            }
        });
        match action {
            Some(MenuAction::Group(label)) => {
                if !self.expanded.remove(&label) {
                    self.expanded.insert(label);
                }
            }
            Some(MenuAction::Leaf(label, menu)) => {
                if label == "New Terminal" {
                    self.show_terminal = true;
                    if menu != usize::MAX { self.selected_menu = menu; }
                } else if menu == usize::MAX {
                    self.status = format!(
                        "Menu '{label}' tidak ada di descriptor saat ini (mock/offline).");
                } else {
                    self.open_child(menu, 0);
                    if label == "Make Supout.rif" {
                        self.status =
                            "Make Supout.rif: pembuatan file supout nyata menunggu login router (mock).".into();
                    }
                }
            }
            None => {}
        }
    }

    fn child_ui(&mut self, ui: &mut egui::Ui, menu_idx: usize, form_idx: usize) {
        let Some(menu) = self.menus.get(menu_idx).cloned() else {
            ui.label("Descriptor kosong.");
            return;
        };
        // Strip tab form (seperti tab di jendela anak WinBox)
        let visible: Vec<usize> = menu.forms.iter().enumerate()
            .filter(|(i, f)| f.tab_visible(*i == form_idx))
            .map(|(i, _)| i).collect();
        if visible.len() > 1 {
            ui.spacing_mut().button_padding = egui::vec2(6.0, 1.5);
            egui::ScrollArea::horizontal().id_salt(("form-tabs", menu_idx))
                .max_height(28.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                for &i in &visible {
                    let f = &menu.forms[i];
                    let sel = i == form_idx;
                    let fill = if sel {
                        if self.dark_mode { egui::Color32::from_rgb(55,55,58) }
                        else { egui::Color32::WHITE }
                    } else if self.dark_mode { egui::Color32::from_rgb(40,40,42) }
                    else { egui::Color32::from_rgb(232,232,232) };
                    if ui.add(egui::Button::new(&f.title).fill(fill)
                        .stroke(egui::Stroke::new(0.8_f32, egui::Color32::from_rgb(160,160,160))))
                        .clicked() {
                        self.open_child(menu_idx, i);
                    }
                }
            });
                });
            ui.add_space(2.0);
        }
        let Some(form) = menu.forms.get(form_idx).cloned() else {
            ui.label("Tidak ada form pada menu ini.");
            return;
        };
        self.selected_menu = menu_idx;
        self.selected_form = form_idx;
        self.engine_ui(ui, &menu, &form);
        ui.separator();
        egui::CollapsingHeader::new(format!(
            "Semua field descriptor ({} field, tipe {})", form.fields.len(), form.ty))
            .id_salt(("fields", menu_idx, form_idx))
            .show(ui, |ui| {
                self.field_table_ui(ui, &menu, &form);
            });
        if !self.warnings.is_empty() {
            ui.weak(format!(
                "Parser toleran: {} tipe asing ditampilkan generik/di-skip.",
                self.warnings.len()));
        }
    }

    fn field_table_ui(&mut self, ui: &mut egui::Ui, menu: &Menu, form: &Form) {
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.freeze_first_col, "Freeze kolom pertama");
            ui.weak("Geser: dua jari trackpad / Shift+scroll. Seret batas header = lebar kolom (tersimpan).");
        });
        let (shift, delta) = ui.input(|i| (i.modifiers.shift, i.smooth_scroll_delta));
        if shift && delta.y != 0.0 {
            self.table_scroll.x = (self.table_scroll.x - delta.y).max(0.0);
        }
        let menu_key = format!("{}>{}:{}", menu.group, menu.name, form.title);
        let mut widths = *self.col_widths.entry(menu_key.clone())
            .or_insert([220.0, 130.0, 90.0, 240.0]);
        let headers = ["Field", "Tipe", "ID", "Nilai"];
        let header_fill = if self.dark_mode { egui::Color32::from_rgb(48,48,52) }
            else { egui::Color32::from_rgb(237,237,237) };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for i in 0..4 {
                if self.freeze_first_col && i == 0 {
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(widths[0], 20.0), egui::Sense::hover());
                    let p = ui.painter_at(rect);
                    p.rect_filled(rect, 0.0, header_fill);
                    p.text(rect.left_center() + egui::vec2(4.0, 0.0),
                        egui::Align2::LEFT_CENTER, headers[0],
                        egui::FontId::proportional(12.0), ui.visuals().text_color());
                    continue;
                }
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(widths[i], 20.0), egui::Sense::hover());
                let p = ui.painter_at(rect);
                p.rect_filled(rect, 0.0, header_fill);
                p.text(rect.left_center() + egui::vec2(4.0, 0.0),
                    egui::Align2::LEFT_CENTER, headers[i],
                    egui::FontId::proportional(12.0), ui.visuals().text_color());
                let handle = egui::Rect::from_min_max(
                    egui::pos2(rect.right() - 4.0, rect.top()),
                    egui::pos2(rect.right() + 4.0, rect.bottom()));
                let hresp = ui.interact(handle, ui.id().with(("colw", i)), egui::Sense::drag());
                if hresp.dragged() {
                    widths[i] = (widths[i] + hresp.drag_delta().x).clamp(60.0, 600.0);
                }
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
                ui.allocate_ui_with_layout(
                    egui::vec2(widths[0], 300.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        egui::ScrollArea::vertical().id_salt("frozen-col")
                            .scroll_offset(egui::vec2(0.0, self.table_scroll.y))
                            .max_height(300.0)
                            .show(ui, |ui| {
                                ui.set_min_width(widths[0]);
                                ui.set_max_width(widths[0]);
                                for (ri, f) in form.fields.iter().enumerate() {
                                    let rh = if f.spec.ty == "multilinestring" { 54.0 } else { 21.0 };
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(widths[0], rh), egui::Sense::hover());
                                    let p = ui.painter_at(rect);
                                    if ri % 2 == 1 {
                                        p.rect_filled(rect, 0.0,
                                            if self.dark_mode { egui::Color32::from_rgb(42,42,45) }
                                            else { egui::Color32::from_rgb(247,247,247) });
                                    }
                                    p.text(rect.left_center() + egui::vec2(4.0, 0.0),
                                        egui::Align2::LEFT_CENTER, &f.name,
                                        egui::FontId::proportional(12.0),
                                        ui.visuals().text_color());
                                }
                            });
                    },
                );
            }
            let table_size = egui::vec2(ui.available_width(), 300.0);
            let out = ui.allocate_ui_with_layout(table_size,
                egui::Layout::top_down(egui::Align::LEFT), |ui| {
                egui::ScrollArea::both().id_salt("field-table")
                .scroll_offset(self.table_scroll)
                .max_height(300.0)
                .show(ui, |ui| {
                    for f in &form.fields {
                        let rh = if f.spec.ty == "multilinestring" { 54.0 } else { 21.0 };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            if !self.freeze_first_col {
                                ui.add_sized([widths[0], rh],
                                    egui::Label::new(&f.name).truncate());
                            }
                            ui.add_sized([widths[1], rh],
                                egui::Label::new(&f.ty).truncate());
                            ui.add_sized([widths[2], rh],
                                egui::Label::new(&f.id).truncate());
                            let key = format!("{}:{}", form.title, f.id);
                            ui.allocate_ui_with_layout(egui::vec2(widths[3], rh),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    let canon = self.values.entry(key.clone())
                                        .or_insert_with(|| f.spec.default_canonical());
                                    let state = self.field_states.entry(key.clone()).or_default();
                                    field::field_widget(ui, &key, &f.spec, canon, state,
                                        f.read_only, widths[3]);
                                });
                        });
                    }
                })
                }).inner;
            self.table_scroll = out.state.offset;
        });
    }

    fn terminal_window(&mut self, ctx: &egui::Context) {
        // Terminal persis WinBox 3: latar putih, teks hitam
        // monospace tajam, prompt [user@identity] >, scrollback,
        // history panah atas/bawah, teks bisa dipilih/copy.
        let mut open = true;
        egui::Window::new("Terminal")
            .open(&mut open)
            .default_pos(egui::pos2(220.0, 120.0))
            .default_width(780.0)
            .default_height(460.0)
            .resizable(true)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(160,160,160)))
                    .inner_margin(egui::Margin::same(6.0))
                    .show(ui, |ui| {
                        let avail = ui.available_height() - 26.0;
                        egui::ScrollArea::vertical().id_salt("terminal-lines")
                            .max_height(avail.max(120.0))
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                for line in &self.terminal {
                                    ui.add(egui::Label::new(
                                        egui::RichText::new(line).monospace().size(13.0)
                                            .color(egui::Color32::BLACK))
                                        .selectable(true));
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("[admin@SMI] >").monospace()
                                .size(13.0).color(egui::Color32::BLACK));
                            let resp = ui.add_sized(
                                [ui.available_width(), 22.0],
                                egui::TextEdit::singleline(&mut self.terminal_input)
                                    .font(egui::FontId::monospace(13.0))
                                    .text_color(egui::Color32::BLACK)
                                    .frame(false));
                            resp.request_focus();
                            // History panah atas/bawah.
                            if resp.has_focus() {
                                if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                                    if !self.terminal_history.is_empty() {
                                        let idx = match self.terminal_hist_idx {
                                            None => self.terminal_history.len() - 1,
                                            Some(0) => 0,
                                            Some(i) => i - 1,
                                        };
                                        self.terminal_hist_idx = Some(idx);
                                        self.terminal_input = self.terminal_history[idx].clone();
                                    }
                                }
                                if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                                    if let Some(i) = self.terminal_hist_idx {
                                        if i + 1 < self.terminal_history.len() {
                                            self.terminal_hist_idx = Some(i + 1);
                                            self.terminal_input = self.terminal_history[i + 1].clone();
                                        } else {
                                            self.terminal_hist_idx = None;
                                            self.terminal_input.clear();
                                        }
                                    }
                                }
                            }
                            if resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                let cmd = self.terminal_input.trim().to_string();
                                self.terminal.push(format!("[admin@SMI] > {cmd}"));
                                if !cmd.is_empty() {
                                    self.terminal_history.push(cmd.clone());
                                    self.terminal_hist_idx = None;
                                    let out = match cmd.as_str() {
                                        "help" => Some("  perintah mock: help, version, quit, clear".to_string()),
                                        "version" => Some("  SMI WinBox Rust 0.1.0 (mock terminal)".to_string()),
                                        "clear" => { self.terminal.clear(); None }
                                        "quit" => { self.show_terminal = false; None }
                                        _ => Some(format!("  (mock) '{cmd}' dikirim via terminal M2 sesudah login terbukti")),
                                    };
                                    if let Some(out) = out { self.terminal.push(out); }
                                }
                                if self.terminal.len() > 2000 {
                                    let excess = self.terminal.len() - 2000;
                                    self.terminal.drain(0..excess);
                                }
                                self.terminal_input.clear();
                            }
                        });
                    });
            });
        if !open { self.show_terminal = false; }
    }

    fn graph_window(&mut self, ctx: &egui::Context) {
        let mut open = true;
        egui::Window::new("Traffic — grafik (data contoh mock)")
            .open(&mut open)
            .default_pos(egui::pos2(240.0, 90.0))
            .default_width(820.0)
            .show(ctx, |ui| {
                let menu = self.menus.get(self.selected_menu).cloned();
                let prefs_key = format!("{}:{}",
                    self.router_tabs.get(self.active_tab)
                        .map(|t| t.name.clone()).unwrap_or_default(),
                    menu.as_ref().map(|m| interfaces::menu_key(m)).unwrap_or_default());
                let mut prefs = self.graph_prefs.get(&prefs_key).cloned().unwrap_or_default();
                ui.horizontal(|ui| {
                    ui.label("Rentang:");
                    for (label, secs) in [("1m",60),("5m",300),("15m",900),("1j",3600),("6j",21600),("24j",86400)] {
                        if ui.selectable_label(prefs.range_secs == secs, label).clicked() {
                            prefs.range_secs = secs;
                        }
                    }
                    ui.label("custom detik:");
                    ui.add(egui::DragValue::new(&mut prefs.range_secs).range(10..=604_800));
                });
                ui.horizontal(|ui| {
                    ui.label("Interval update:");
                    for secs in [1u64,2,5,10] {
                        if ui.selectable_label(prefs.interval_secs == secs, format!("{secs}d")).clicked() {
                            prefs.interval_secs = secs;
                        }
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
                draw_graph(ui, "Traffic Interface — RX/TX (data contoh mock, nyata sesudah login terbukti)",
                    &series, " Mbps");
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
            });
        self.show_graph = open;
    }
}

enum MenuAction {
    Leaf(String, usize),
    Group(String),
}

/// Satu baris menu kiri WinBox 3: ikon + label, seleksi biru penuh.
fn menu_row(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    indent: usize,
    is_group: bool,
    expanded: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 23.0), egui::Sense::click());
    let p = ui.painter_at(rect);
    let dark = ui.visuals().dark_mode;
    if selected {
        p.rect_filled(rect, 0.0, egui::Color32::from_rgb(0, 120, 215));
    } else if resp.hovered() {
        p.rect_filled(rect, 0.0, if dark {
            egui::Color32::from_rgb(55, 65, 80)
        } else {
            egui::Color32::from_rgb(229, 241, 251)
        });
    }
    let fg = if selected { egui::Color32::WHITE } else { ui.visuals().text_color() };
    let x0 = rect.left() + 6.0 + indent as f32 * 16.0;
    if is_group {
        p.text(egui::pos2(x0 + 3.0, rect.center().y), egui::Align2::CENTER_CENTER,
            if expanded { "v" } else { ">" },
            egui::FontId::proportional(10.0), fg);
    }
    let icon_x = if is_group { x0 + 20.0 } else { x0 + 16.0 };
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(icon_x, rect.center().y), egui::vec2(18.0, 18.0));
    icons::draw_menu_icon(&p, icon_rect, label, dark);
    p.text(egui::pos2(icon_x + 14.0, rect.center().y), egui::Align2::LEFT_CENTER,
        label, egui::FontId::proportional(12.5), fg);
    resp.clicked()
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    // Terang persis WinBox 3 (#F0F0F0, biru seleksi, font kecil
    // rapat) / gelap ala WinBox 4.
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    if dark {
        v.panel_fill = egui::Color32::from_rgb(43, 43, 46);
        v.window_fill = egui::Color32::from_rgb(43, 43, 46);
        v.extreme_bg_color = egui::Color32::from_rgb(30, 30, 32);
        v.faint_bg_color = egui::Color32::from_rgb(52, 52, 56);
        v.selection.bg_fill = egui::Color32::from_rgb(0, 90, 160);
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(43, 43, 46);
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(58, 58, 62);
        v.widgets.inactive.bg_stroke.color = egui::Color32::from_rgb(95, 95, 100);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(70, 85, 105);
        v.widgets.hovered.bg_stroke.color = egui::Color32::from_rgb(0, 120, 215);
        v.widgets.active.bg_fill = egui::Color32::from_rgb(0, 90, 160);
    } else {
        v.panel_fill = egui::Color32::from_rgb(240, 240, 240);
        v.window_fill = egui::Color32::from_rgb(240, 240, 240);
        v.extreme_bg_color = egui::Color32::WHITE;
        v.faint_bg_color = egui::Color32::from_rgb(247, 247, 247);
        v.selection.bg_fill = egui::Color32::from_rgb(0, 120, 215);
        v.override_text_color = Some(egui::Color32::from_rgb(20, 20, 20));
        v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(240, 240, 240);
        v.widgets.noninteractive.bg_stroke.color = egui::Color32::from_rgb(200, 200, 200);
        v.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(20, 20, 20);
        v.widgets.inactive.bg_fill = egui::Color32::from_rgb(240, 240, 240);
        v.widgets.inactive.bg_stroke.color = egui::Color32::from_rgb(173, 173, 173);
        v.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(20, 20, 20);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(229, 241, 251);
        v.widgets.hovered.bg_stroke.color = egui::Color32::from_rgb(0, 120, 215);
        v.widgets.hovered.fg_stroke.color = egui::Color32::from_rgb(20, 20, 20);
        v.widgets.active.bg_fill = egui::Color32::from_rgb(204, 228, 247);
        v.widgets.active.bg_stroke.color = egui::Color32::from_rgb(0, 84, 153);
        v.widgets.open.bg_fill = egui::Color32::WHITE;
        v.widgets.open.bg_stroke.color = egui::Color32::from_rgb(173, 173, 173);
    }
    v.selection.stroke.color = egui::Color32::WHITE;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive,
              &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = egui::Rounding::same(1.0);
        w.expansion = 0.0;
    }
    v.window_rounding = egui::Rounding::same(2.0);
    v.window_stroke = egui::Stroke::new(1.0_f32,
        if dark { egui::Color32::from_rgb(90,90,95) }
        else { egui::Color32::from_rgb(160,160,160) });
    v.menu_rounding = egui::Rounding::same(1.0);
    ctx.set_visuals(v);
    ctx.style_mut(|st| {
        st.spacing.item_spacing = egui::vec2(4.0, 3.0);
        st.spacing.button_padding = egui::vec2(8.0, 2.5);
        st.spacing.interact_size = egui::vec2(40.0, 21.0);
        st.spacing.menu_margin = egui::Margin::same(2.0);
        st.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(12.5));
        st.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(12.5));
        st.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        st.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(14.0));
        st.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_theme(ctx, self.dark_mode);
        self.frames += 1;
        if self.frames == 1 {
            // HD tajam: hormati scaling native Windows (per-monitor
            // DPI dari eframe/winit). Memaksa 1.0 membuat UI/teks
            // blur di display 125/150% — dilarang.
            let size = match self.screen {
                Screen::Loader => egui::vec2(940.0, 700.0),
                _ => egui::vec2(1280.0, 800.0),
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
        if let Some(path) = self.screenshot_path.clone() {
            ctx.request_repaint();
            if self.frames == 25 {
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
            Screen::Loader => self.loader_ui(ctx),
            Screen::Main => self.main_ui(ctx),
            Screen::Gallery => self.gallery_ui(ctx),
        }
        if matches!(self.conn.state, ConnState::Reconnecting { .. }) {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }
}

fn b64_decode(input: &str) -> Vec<u8> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for &c in input.as_bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = table[c as usize];
        if v == 255 {
            continue;
        }
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// Font sistem Windows (Tahoma/Segoe UI) dibaca runtime dari
/// folder Fonts — tajam setara WinBox, tanpa redistribusi font.
fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates: &[(&str, &[&str])] = &[
        ("tahoma", &["C:\\Windows\\Fonts\\tahoma.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]),
        ("tahoma-bold", &["C:\\Windows\\Fonts\\tahomabd.ttf"]),
        ("consolas", &["C:\\Windows\\Fonts\\consola.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]),
    ];
    for (name, paths) in candidates {
        for path in *paths {
            if let Ok(bytes) = std::fs::read(path) {
                fonts.font_data.insert(name.to_string(),
                    egui::FontData::from_owned(bytes));
                break;
            }
        }
    }
    if fonts.font_data.contains_key("tahoma") {
        fonts.families.entry(egui::FontFamily::Proportional)
            .or_default().insert(0, "tahoma".to_owned());
    }
    if fonts.font_data.contains_key("consolas") {
        fonts.families.entry(egui::FontFamily::Monospace)
            .or_default().insert(0, "consolas".to_owned());
    }
    ctx.set_fonts(fonts);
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
    let start = if gallery {
        Screen::Gallery
    } else if neighbors_qc || args.iter().any(|a| a == "--main" || a == "--graph") {
        Screen::Main
    } else if args.iter().any(|a| a == "--loader") {
        Screen::Loader
    } else {
        Screen::Splash
    };
    let show_graph = args.iter().any(|a| a == "--graph");
    let force_dark = args.iter().any(|a| a == "--dark");
    let icon = image::load_from_memory(&b64_decode(include_str!("../assets/icon-256.png.b64")))
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            }
        });
    let (init_size, init_title) = match start {
        Screen::Loader => ([940.0, 700.0], "SMI WinBox (Addresses) — settingmikrotikindonesia.com"),
        Screen::Main => ([1280.0, 800.0], "SMI WinBox (mock) — settingmikrotikindonesia.com"),
        _ => ([1280.0, 800.0], "SMI WinBox — settingmikrotikindonesia.com"),
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(init_size)
        .with_title(init_title);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "SMI WinBox",
        options,
        Box::new(move |cc| {
            install_system_fonts(&cc.egui_ctx);
            let mut app = App::new(screenshot, start);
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
                            app.children.clear();
                            app.open_child(mi, fi);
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
        let mut app = App::new(None, Screen::Main);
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
        let mut app = App::new(None, Screen::Main);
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
        let mut app = App::new(None, Screen::Main);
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

    #[test]
    fn pohon_menu_urutan_winbox3_dan_semua_menu_tampil() {
        let (menus, _w, _src) = load_descriptors();
        let tree = winbox_tree(&menus);
        let labels: Vec<String> = tree.iter().map(|t| match t {
            TreeItem::Leaf { label, .. } => label.clone(),
            TreeItem::Group { label, .. } => label.clone(),
        }).collect();
        // 19 item inti WinBox 3 persis di depan, urutan tidak berubah.
        assert_eq!(&labels[..WINBOX_TREE.len()],
            WINBOX_TREE.iter().map(|s| s.to_string()).collect::<Vec<_>>().as_slice());
        // Setiap menu descriptor muncul tepat sekali di pohon.
        let mut seen: Vec<usize> = Vec::new();
        for t in &tree {
            match t {
                TreeItem::Leaf { menu, .. } if *menu != usize::MAX => seen.push(*menu),
                TreeItem::Group { menus, .. } => seen.extend(menus.iter().copied()),
                _ => {}
            }
        }
        seen.sort();
        assert_eq!(seen, (0..menus.len()).collect::<Vec<_>>());
        // Submenu IP memuat Addresses; System memuat Identity.
        let ip = tree.iter().find_map(|t| match t {
            TreeItem::Group { label, menus } if label == "IP" => Some(menus),
            _ => None,
        }).expect("grup IP");
        assert!(ip.iter().any(|&i| menus[i].name == "Addresses"));
    }

    #[test]
    fn address_book_lama_tetap_terbaca_dan_loader_roundtrip() {
        // JSON lama tanpa session/group/romon tetap terbaca.
        let old = r#"[{"name":"a","host":"192.168.88.1","port":8291,"user":"admin","note":"n","password_enc":null}]"#;
        let entries: Vec<Entry> = serde_json::from_str(old).unwrap();
        assert_eq!(entries[0].session, "");
        assert_eq!(entries[0].group_name, "");
        // Roundtrip kolom loader WinBox 3.
        let e = Entry {
            name: "x".into(), host: "10.0.0.1".into(), port: 8291,
            user: "admin".into(), note: "catatan".into(),
            session: "ALL".into(), group_name: "Grup".into(),
            romon: "10.0.0.2".into(), password_enc: None,
        };
        let back: Entry = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(back.session, "ALL");
        assert_eq!(back.group_name, "Grup");
        assert_eq!(back.romon, "10.0.0.2");
    }

    #[test]
    fn loader_dan_main_render_tanpa_panic() {
        let mut app = App::new(None, Screen::Loader);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.loader_ui(ctx));
        app.screen = Screen::Main;
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.main_ui(ctx));
        app.show_terminal = true;
        app.show_graph = true;
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.main_ui(ctx));
    }
}
