//! SMI WinBox Rust — client WinBox clean-room murni Rust.
//! Brand: settingmikrotikindonesia.com (Muhammad Mandela).
//! Splash branding + WhatsApp tiap dibuka, renderer generik descriptor .jg,
//! sesi ringan anti-relog, parser toleran lintas RouterOS.

mod desc;

use eframe::egui;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use smi_winbox_poc::jg::{analyze, parse_jg, Jg, KNOWN_TYPES};
use std::collections::HashMap;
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

// ---------- Model descriptor generik ----------
#[derive(Debug, Clone, Default)]
struct Field {
    name: String,
    ty: String,
    id: String,
    read_only: bool,
    options: Vec<String>,
}
#[derive(Debug, Clone, Default)]
struct Form {
    title: String,
    ty: String,
    fields: Vec<Field>,
}
#[derive(Debug, Clone, Default)]
struct Menu {
    group: String,
    name: String,
    forms: Vec<Form>,
}

fn collect_fields(node: &Jg, out: &mut Vec<Field>, warnings: &mut Vec<String>) {
    match node {
        Jg::Array(items) => items.iter().for_each(|i| collect_fields(i, out, warnings)),
        Jg::Object(_) => {
            let ty = node.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if !ty.is_empty() && !KNOWN_TYPES.contains(&ty) {
                warnings.push(format!("tipe asing '{ty}' ditampilkan generik"));
            }
            if let (Some(id), true) = (node.get("id").and_then(|v| v.as_str()), !ty.is_empty()) {
                let mut options = Vec::new();
                if let Some(map) = node.get("values").and_then(|v| v.get("map")) {
                    match map {
                        Jg::Array(a) => options = a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
                        Jg::Object(p) => options = p.iter().filter_map(|(_, v)| v.as_str().map(String::from)).collect(),
                        _ => {}
                    }
                }
                out.push(Field {
                    name: node.get("name").and_then(|v| v.as_str()).unwrap_or(id).into(),
                    ty: ty.into(),
                    id: id.into(),
                    read_only: matches!(node.get("ro"), Some(Jg::Num(n)) if *n != 0.0),
                    options,
                });
            }
            for key in ["c", "panes", "request", "views", "model", "status"] {
                if let Some(child) = node.get(key) {
                    collect_fields(child, out, warnings);
                }
            }
        }
        _ => {}
    }
}

fn menus_from_descriptor(root: &Jg, caps: &desc::DeviceCaps, warnings: &mut Vec<String>) -> Vec<Menu> {
    let mut menus = Vec::new();
    let Some(items) = root.as_array() else { return menus };
    for item in items {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() || !desc::visible(item, caps, warnings) {
            continue;
        }
        let mut forms = Vec::new();
        if let Some(children) = item.get("c").and_then(|v| v.as_array()) {
            for child in children {
                if !desc::visible(child, caps, warnings) {
                    continue;
                }
                let ty = child.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if !ty.is_empty() && !KNOWN_TYPES.contains(&ty.as_str()) {
                    warnings.push(format!("form tipe asing '{ty}' ditampilkan generik"));
                }
                let mut fields = Vec::new();
                collect_fields(child, &mut fields, warnings);
                forms.push(Form {
                    title: child
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&name)
                        .to_string(),
                    ty,
                    fields,
                });
            }
        }
        menus.push(Menu {
            group: item.get("group").and_then(|v| v.as_str()).unwrap_or("").into(),
            name,
            forms,
        });
    }
    menus
}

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
    checks: HashMap<String, bool>,
    search: String,
    terminal: Vec<String>,
    terminal_input: String,
    conn: Reconnect,
    session: Session,
    screenshot_path: Option<String>,
    frames: u32,
    keymap: Keymap,
    show_shortcuts: bool,
    safe_mode: bool,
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
            status: "Belum terhubung. Login nyata menunggu target CHR/router uji (belum terbukti).".into(),
            menus,
            warnings,
            descriptor_src,
            selected_menu,
            selected_form: 0,
            values: HashMap::new(),
            checks: HashMap::new(),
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
            safe_mode: false,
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

    fn toggle_theme(&mut self) {
        self.dark_mode = !self.dark_mode;
        let dir = data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("theme.txt"), if self.dark_mode { "dark" } else { "light" });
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
            self.safe_mode = !self.safe_mode;
            self.status = format!("Safe Mode {} (mock — aktif nyata sesudah login CHR).", if self.safe_mode { "ON" } else { "OFF" });
        }
        if combo_matches(ctx, &km.reconnect) {
            self.conn.dropped();
            self.status = "Reconnect manual: auto-reconnect terjadwal.".into();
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

    fn main_ui(&mut self, ctx: &egui::Context) {
        self.handle_shortcuts(ctx);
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
            self.status = "Tersambung ulang otomatis (mock).".into();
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
                                        1 => self.safe_mode = !self.safe_mode,
                                        2 => self.conn.dropped(),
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
                ui.label(if self.safe_mode { "Safe Mode ON" } else { "Safe Mode OFF" });
                if ui.button(if self.dark_mode { "☀ Terang" } else { "☾ Gelap" }).clicked() {
                    self.toggle_theme();
                }
                if ui.button("Chat WhatsApp").clicked() {
                    let _ = open::that(WA_URL);
                }
            });
            ui.label(&self.status);
        });

        egui::SidePanel::left("menus").default_width(205.0).show(ctx, |ui| {
            ui.label(egui::RichText::new("Menu").strong().size(13.0));
            let search_resp = ui.text_edit_singleline(&mut self.search);
            if self.focus_search { search_resp.request_focus(); self.focus_search = false; }
            let search = self.search.to_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut last_group = String::new();
                for (i, menu) in self.menus.iter().enumerate() {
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
            if ui.button("Connect (mock — CHR belum tersedia)").clicked() {
                self.conn.state = ConnState::ConnectedMock;
                self.session.last_host = self.login_host.clone();
                save_session(&self.session);
                self.status = format!(
                    "Mock terhubung ke {} sebagai {}. Login M2 nyata BELUM terbukti (menunggu CHR).",
                    self.login_host, self.login_user
                );
                self.login_password.clear();
            }
            if ui.button("Simulasikan putus (uji auto-reconnect)").clicked() {
                self.conn.dropped();
                self.status = "Koneksi putus — auto-reconnect terjadwal, tanpa relog manual.".into();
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
                    if ui
                        .selectable_label(i == self.selected_form, format!("{} [{}]", form.title, form.ty))
                        .clicked()
                    {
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
                    egui::ScrollArea::vertical().id_salt("frozen-col")
                        .scroll_offset(egui::vec2(0.0, self.table_scroll.y))
                        .show(ui, |ui| {
                            ui.set_min_width(widths[0]);
                            ui.set_max_width(widths[0]);
                            for f in &form.fields {
                                ui.add_sized([widths[0], 22.0], egui::Label::new(&f.name).truncate());
                            }
                        });
                }
                let out = egui::ScrollArea::both().id_salt("field-table")
                    .scroll_offset(self.table_scroll)
                    .show(ui, |ui| {
                        for f in &form.fields {
                            ui.horizontal(|ui| {
                                if !self.freeze_first_col {
                                    ui.add_sized([widths[0], 22.0], egui::Label::new(&f.name).truncate());
                                }
                                ui.add_sized([widths[1], 22.0], egui::Label::new(&f.ty).truncate());
                                ui.add_sized([widths[2], 22.0], egui::Label::new(&f.id).truncate());
                                let key = format!("{}:{}", form.title, f.id);
                                ui.allocate_ui_with_layout(egui::vec2(widths[3], 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        if f.ty == "bool" {
                                            let v = self.checks.entry(key.clone()).or_insert(false);
                                            ui.add_enabled(!f.read_only, egui::Checkbox::new(v, ""));
                                        } else if !f.options.is_empty() {
                                            let v = self.values.entry(key.clone()).or_insert_with(|| f.options[0].clone());
                                            egui::ComboBox::from_id_salt(&f.id)
                                                .selected_text(v.clone())
                                                .show_ui(ui, |ui| {
                                                    for opt in &f.options {
                                                        ui.selectable_value(v, opt.clone(), opt);
                                                    }
                                                });
                                        } else {
                                            let v = self.values.entry(key.clone()).or_default();
                                            ui.add_enabled(!f.read_only, egui::TextEdit::singleline(v).desired_width(widths[3] - 8.0));
                                        }
                                    });
                            });
                        }
                        let _ = render_row;
                    });
                self.table_scroll = out.state.offset;
            });
                if self.show_graph {
                    ui.separator();
                    let prefs_key = format!("{}:{}", self.router_tabs.get(self.active_tab).map(|t| t.name.clone()).unwrap_or_default(), menu.name);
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
    let skip_splash = args.iter().any(|a| a == "--main" || a == "--graph");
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
        Box::new(move |_cc| { let mut app = App::new(screenshot, skip_splash); app.show_graph = show_graph; if force_dark { app.dark_mode = true; } Ok(Box::new(app)) }),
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
}
