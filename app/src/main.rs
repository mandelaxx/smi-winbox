//! SMI WinBox Rust — client WinBox clean-room murni Rust.
//! Brand: settingmikrotikindonesia.com (Muhammad Mandela).
//! Splash branding + WhatsApp tiap dibuka, renderer generik descriptor .jg,
//! sesi ringan anti-relog, parser toleran lintas RouterOS.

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
                warnings.push(format!("tipe asing '{ty}' di-skip"));
                return; // degradasi anggun, bukan crash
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

fn menus_from_descriptor(root: &Jg, warnings: &mut Vec<String>) -> Vec<Menu> {
    let mut menus = Vec::new();
    let Some(items) = root.as_array() else { return menus };
    for item in items {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let mut forms = Vec::new();
        if let Some(children) = item.get("c").and_then(|v| v.as_array()) {
            for child in children {
                let ty = child.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if !ty.is_empty() && !KNOWN_TYPES.contains(&ty.as_str()) {
                    warnings.push(format!("form tipe asing '{ty}' di-skip"));
                    continue;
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
                                menus.extend(menus_from_descriptor(&root, &mut warnings));
                                files += 1;
                            }
                            Err(err) => warnings.push(format!("{}: {err}", e.path().display())),
                        }
                    }
                }
            }
            if files > 0 {
                menus.sort_by(|a, b| (a.group.clone(), a.name.clone()).cmp(&(b.group.clone(), b.name.clone())));
                return (menus, warnings, format!("descriptor {} ({files} file .jg)", cand.display()));
            }
        }
    }
    let text = include_str!("../../poc/fixtures/gps-7.25.2.jg");
    match parse_jg(text) {
        Ok(root) => (menus_from_descriptor(&root, &mut warnings), warnings, "fixture tertanam GPS 7.25.2".into()),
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
                    rect.center() + egui::vec2(-8.0, 6.0),
                    egui::Align2::CENTER_CENTER,
                    "SMI",
                    egui::FontId::proportional(40.0),
                    egui::Color32::WHITE,
                );
                for i in 0..3 {
                    let r = 10.0 + i as f32 * 9.0;
                    p.circle_stroke(
                        rect.center() + egui::vec2(34.0, 18.0),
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
                    egui::RichText::new("MTCINE #1905001  •  Cisco CCNA Enterprise  •  NOC 24/7")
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

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let km = self.keymap.clone();
        if combo_matches(ctx, &km.menu_search) { self.focus_search = true; }
        if combo_matches(ctx, &km.new_connection) || combo_matches(ctx, &km.quick_connect) {
            self.status = "Koneksi baru: isi host di panel Login Router lalu Connect.".into();
        }
        if combo_matches(ctx, &km.close_window) {
            self.selected_form = 0;
            self.status = "Form ditutup.".into();
        }
        if combo_matches(ctx, &km.next_tab) {
            if let Some(m) = self.menus.get(self.selected_menu) {
                if !m.forms.is_empty() { self.selected_form = (self.selected_form + 1) % m.forms.len(); }
            }
        }
        if combo_matches(ctx, &km.prev_tab) {
            if let Some(m) = self.menus.get(self.selected_menu) {
                if !m.forms.is_empty() {
                    self.selected_form = (self.selected_form + m.forms.len() - 1) % m.forms.len();
                }
            }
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
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("SMI WinBox").strong().size(18.0));
                ui.label("settingmikrotikindonesia.com");
                ui.separator();
                ui.label(format!("Status: {:?}", self.conn.state));
                ui.label(&self.descriptor_src);
                if ui.button("Shortcut (Ctrl+,)").clicked() { self.show_shortcuts = true; }
                ui.label(if self.safe_mode { "Safe Mode ON" } else { "Safe Mode OFF" });
                if ui.button("Chat WhatsApp").clicked() {
                    let _ = open::that(WA_URL);
                }
            });
            ui.label(&self.status);
        });

        egui::SidePanel::left("menus").default_width(270.0).show(ctx, |ui| {
            ui.heading("Menu (dari descriptor router)");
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
                        ui.label(egui::RichText::new(&menu.group).strong().color(egui::Color32::GRAY));
                        last_group = menu.group.clone();
                    }
                    if ui.selectable_label(i == self.selected_menu, &menu.name).clicked() {
                        self.selected_menu = i;
                        self.selected_form = 0;
                        self.session.selected_menu = format!("{}>{}", menu.group, menu.name);
                        save_session(&self.session);
                    }
                }
            });
        });

        egui::SidePanel::right("addr").default_width(300.0).show(ctx, |ui| {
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
                            ui.set_width(widths[0]);
                            for f in &form.fields {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(widths[0], 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| { ui.label(&f.name); },
                                );
                            }
                        });
                }
                let out = egui::ScrollArea::both().id_salt("field-table")
                    .scroll_offset(self.table_scroll)
                    .show(ui, |ui| {
                        for f in &form.fields {
                            ui.horizontal(|ui| {
                                if !self.freeze_first_col {
                                    ui.allocate_ui_with_layout(egui::vec2(widths[0], 22.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| { ui.label(&f.name); });
                                }
                                ui.allocate_ui_with_layout(egui::vec2(widths[1], 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| { ui.label(&f.ty); });
                                ui.allocate_ui_with_layout(egui::vec2(widths[2], 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| { ui.label(&f.id); });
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

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::light());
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
    let skip_splash = args.iter().any(|a| a == "--main");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("SMI WinBox — settingmikrotikindonesia.com"),
        ..Default::default()
    };
    eframe::run_native(
        "SMI WinBox",
        options,
        Box::new(move |_cc| Ok(Box::new(App::new(screenshot, skip_splash)))),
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
        let menus = menus_from_descriptor(&root, &mut warnings);
        assert_eq!(menus.len(), 1);
        assert_eq!(menus[0].forms.len(), 1);
        assert_eq!(menus[0].forms[0].fields.len(), 1);
        assert_eq!(warnings.len(), 2);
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
    fn auto_reconnect_backoff() {
        let mut r = Reconnect::new();
        r.dropped();
        assert!(matches!(r.state, ConnState::Reconnecting { attempt: 1 }));
        assert!(!r.tick());
    }
}
