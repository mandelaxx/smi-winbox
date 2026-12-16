//! Ikon menu & toolbar SMI WinBox — vektor murni egui, clean-room.
//!
//! Semua ikon digambar dari primitif `egui::Painter` (rect, circle, line,
//! polygon/mesh) di atas grid desain 16x16, lalu diskalakan ke `rect`
//! berapa pun ukurannya: ikon selalu persegi, terpusat, dan tajam di
//! ukuran kecil maupun besar. Tidak ada aset gambar/font dan tidak ada
//! aset MikroTik — bentuknya digambar ulang dari nol dengan gaya ikon
//! kecil berwarna khas WinBox 3.
//!
//! Integrasi (di `main.rs`):
//! ```ignore
//! mod icons;
//! icons::draw_menu_icon(&painter, icon_rect, "Interfaces", dark_mode);
//! icons::draw_toolbar_icon(&painter, icon_rect, "add", dark_mode);
//! ```
//! Nama tidak peka huruf besar/kecil; alias umum diterima
//! (mis. `"WiFi"` -> Wireless, `"safe mode"` -> safe-mode).
//! Nama menu tak dikenal digambar sebagai ikon generik, nama toolbar
//! tak dikenal juga generik — fungsi ini tidak pernah panik.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke};

// ---------------------------------------------------------------------------
// Palet
// ---------------------------------------------------------------------------

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const BLUE: Color32 = rgb(37, 99, 235);
const SKY: Color32 = rgb(14, 165, 233);
const CYAN: Color32 = rgb(8, 145, 178);
const TEAL: Color32 = rgb(13, 148, 136);
const GREEN: Color32 = rgb(22, 163, 74);
const LIME: Color32 = rgb(101, 163, 13);
const YELLOW: Color32 = rgb(234, 179, 8);
const AMBER: Color32 = rgb(217, 119, 6);
const ORANGE: Color32 = rgb(234, 88, 12);
const RED: Color32 = rgb(220, 38, 38);
const PINK: Color32 = rgb(219, 39, 119);
const PURPLE: Color32 = rgb(124, 58, 237);
const VIOLET: Color32 = rgb(139, 92, 246);
const INDIGO: Color32 = rgb(79, 70, 229);
const SLATE: Color32 = rgb(71, 85, 105);
const STEEL: Color32 = rgb(100, 116, 139);
const BROWN: Color32 = rgb(146, 64, 14);
const WHITE: Color32 = rgb(255, 255, 255);

/// Campur dua warna, `t` 0..=1 (0 = `a`, 1 = `b`).
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

/// Di mode gelap warna jenuh dicerahkan sedikit supaya tetap terbaca
/// di atas latar gelap tanpa kehilangan identitas warnanya.
fn tone(c: Color32, dark: bool) -> Color32 {
    if dark {
        mix(c, WHITE, 0.18)
    } else {
        c
    }
}

// ---------------------------------------------------------------------------
// Kanvas grid 16x16
// ---------------------------------------------------------------------------

/// Konteks gambar satu ikon: memetakan koordinat desain 0..16 ke `rect`.
struct C<'a> {
    p: &'a egui::Painter,
    /// Sudut kiri-atas area persegi ikon di layar.
    o: Pos2,
    /// Skala: piksel layar per satuan grid (sisi persegi / 16).
    s: f32,
    dark: bool,
    /// Warna garis utama (hampir hitam di terang, hampir putih di gelap).
    ink: Color32,
    /// Warna "kertas"/isian terang (putih di terang, abu gelap di gelap).
    paper: Color32,
    /// Abu sedang untuk detail sekunder.
    muted: Color32,
    /// Abu sangat muda untuk garis bantu/grid.
    faint: Color32,
}

impl<'a> C<'a> {
    /// `None` bila rect kosong/tidak valid — pemanggil cukup berhenti.
    fn new(p: &'a egui::Painter, rect: Rect, dark: bool) -> Option<Self> {
        let side = rect.width().min(rect.height());
        if !side.is_finite() || side <= 0.0 {
            return None;
        }
        let center = rect.center();
        Some(Self {
            p,
            o: Pos2::new(center.x - side / 2.0, center.y - side / 2.0),
            s: side / 16.0,
            dark,
            ink: if dark {
                rgb(226, 232, 240)
            } else {
                rgb(30, 41, 59)
            },
            paper: if dark { rgb(51, 65, 85) } else { WHITE },
            muted: if dark {
                rgb(148, 163, 184)
            } else {
                rgb(100, 116, 139)
            },
            faint: if dark {
                rgb(71, 85, 105)
            } else {
                rgb(203, 213, 225)
            },
        })
    }

    /// Warna khas yang sudah disesuaikan tema.
    fn t(&self, c: Color32) -> Color32 {
        tone(c, self.dark)
    }

    fn pt(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.o.x + x * self.s, self.o.y + y * self.s)
    }

    fn pts(&self, pts: &[(f32, f32)]) -> Vec<Pos2> {
        pts.iter().map(|&(x, y)| self.pt(x, y)).collect()
    }

    /// Lebar garis dalam satuan grid -> piksel; minimum supaya ikon
    /// mungil (<12px) tetap terbaca, selebihnya proporsional.
    fn sw(&self, w: f32) -> f32 {
        (w * self.s).max(0.65)
    }

    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color32) {
        self.p.line_segment(
            [self.pt(x1, y1), self.pt(x2, y2)],
            Stroke::new(self.sw(w), c),
        );
    }

    fn path(&self, pts: &[(f32, f32)], w: f32, c: Color32, closed: bool) {
        let stroke = Stroke::new(self.sw(w), c);
        let shape = if closed {
            Shape::closed_line(self.pts(pts), stroke)
        } else {
            Shape::line(self.pts(pts), stroke)
        };
        self.p.add(shape);
    }

    /// Rect terisi; `r` = radius sudut dalam satuan grid.
    fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color32) {
        self.p.rect_filled(
            Rect::from_min_max(self.pt(x, y), self.pt(x + w, y + h)),
            r * self.s,
            c,
        );
    }

    /// Rect berbingkai (garis tepi saja).
    fn frame(&self, x: f32, y: f32, w: f32, h: f32, r: f32, lw: f32, c: Color32) {
        self.p.rect_stroke(
            Rect::from_min_max(self.pt(x, y), self.pt(x + w, y + h)),
            r * self.s,
            Stroke::new(self.sw(lw), c),
        );
    }

    fn dot(&self, cx: f32, cy: f32, r: f32, c: Color32) {
        self.p.circle_filled(self.pt(cx, cy), r * self.s, c);
    }

    fn ring(&self, cx: f32, cy: f32, r: f32, w: f32, c: Color32) {
        self.p
            .circle_stroke(self.pt(cx, cy), r * self.s, Stroke::new(self.sw(w), c));
    }

    /// Node jaringan: lingkaran berwarna bertepi kertas.
    fn node(&self, cx: f32, cy: f32, r: f32, c: Color32) {
        self.dot(cx, cy, r, self.paper);
        self.dot(cx, cy, r * 0.78, c);
    }

    /// Polygon terisi (boleh non-convex: ditriangulasi sendiri, karena
    /// fill bawaan egui hanya benar untuk polygon convex).
    /// `edge` = (lebar garis, warna) untuk outline opsional.
    fn poly(&self, pts: &[(f32, f32)], fill: Color32, edge: Option<(f32, Color32)>) {
        if pts.len() >= 3 {
            let mut mesh = egui::Mesh::default();
            for &(x, y) in pts {
                mesh.colored_vertex(self.pt(x, y), fill);
            }
            for tri in triangulate(pts) {
                mesh.add_triangle(tri[0] as u32, tri[1] as u32, tri[2] as u32);
            }
            self.p.add(Shape::mesh(mesh));
        }
        if let Some((w, c)) = edge {
            self.path(pts, w, c, true);
        }
    }

    /// Busur lingkaran; sudut derajat, 0 = timur, positif searah jarum jam
    /// (sumbu y ke bawah), mis. -135..=-45 = busur di atas titik pusat.
    fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, c: Color32) {
        let steps = ((r * self.s).clamp(6.0, 48.0)) as usize;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / steps as f32).to_radians();
                self.pt(cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        self.p.add(Shape::line(pts, Stroke::new(self.sw(w), c)));
    }

    /// Kepala panah terisi di (x, y) menunjuk ke arah `deg`.
    fn head(&self, x: f32, y: f32, deg: f32, size: f32, c: Color32) {
        let a = deg.to_radians();
        let (dx, dy) = (a.cos(), a.sin());
        let (px, py) = (-dy, dx);
        let back = size * 0.85;
        let half = size * 0.52;
        self.poly(
            &[
                (x, y),
                (x - dx * back + px * half, y - dy * back + py * half),
                (x - dx * back - px * half, y - dy * back - py * half),
            ],
            c,
            None,
        );
    }

    /// Garis berpanah dari (x1,y1) ke (x2,y2).
    fn arrow(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color32) {
        let deg = (y2 - y1).atan2(x2 - x1).to_degrees();
        let a = deg.to_radians();
        // Garis berhenti sedikit sebelum ujung supaya kepala panah bersih.
        self.line(x1, y1, x2 - 1.1 * a.cos(), y2 - 1.1 * a.sin(), w, c);
        self.head(x2, y2, deg, 2.6, c);
    }

    /// Roda gigi: gigi trapesium + badan lingkaran + lubang hub.
    fn gear(&self, cx: f32, cy: f32, r_out: f32, r_body: f32, teeth: usize, c: Color32) {
        for i in 0..teeth {
            let a = i as f32 * std::f32::consts::TAU / teeth as f32;
            let rot = |r: f32, da: f32| {
                let t = a + da;
                (cx + r * t.cos(), cy + r * t.sin())
            };
            let w_out = 0.16;
            let w_in = 0.26;
            self.poly(
                &[
                    rot(r_body * 0.82, -w_in),
                    rot(r_out, -w_out),
                    rot(r_out, w_out),
                    rot(r_body * 0.82, w_in),
                ],
                c,
                None,
            );
        }
        self.dot(cx, cy, r_body, c);
        self.dot(cx, cy, r_body * 0.42, self.paper);
        self.ring(cx, cy, r_body * 0.42, 0.7, mix(c, self.ink, 0.35));
    }

    /// Bintang kilau 4 titik (sparkle).
    fn sparkle(&self, cx: f32, cy: f32, r: f32, c: Color32) {
        let k = r * 0.28;
        self.poly(
            &[
                (cx, cy - r),
                (cx + k, cy - k),
                (cx + r, cy),
                (cx + k, cy + k),
                (cx, cy + r),
                (cx - k, cy + k),
                (cx - r, cy),
                (cx - k, cy - k),
            ],
            c,
            None,
        );
    }

    /// Gelombang sinyal wifi dari titik (cx, cy) ke atas.
    fn waves(&self, cx: f32, cy: f32, c: Color32) {
        for (r, w) in [(2.6, 1.3), (4.6, 1.3), (6.6, 1.3)] {
            self.arc(cx, cy, r, -140.0, -40.0, w, c);
        }
        self.dot(cx, cy, 1.15, c);
    }
}

// ---------------------------------------------------------------------------
// Nama -> jenis ikon
// ---------------------------------------------------------------------------

/// Normalisasi nama: huruf kecil, `_`/`-` jadi spasi, spasi diringkas.
fn normalize(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_space = true; // sekaligus memangkas spasi awal
    for ch in name.chars() {
        let ch = if ch == '_' || ch == '-' { ' ' } else { ch };
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.extend(ch.to_lowercase());
            last_space = false;
        }
    }
    out.trim_end().to_string()
}

/// Nama menu kanonis yang punya ikon khusus (urutan pohon menu WinBox).
pub const MENU_ICON_NAMES: &[&str] = &[
    "Quick Set",
    "CAPsMAN",
    "Interfaces",
    "Wireless",
    "Bridge",
    "PPP",
    "Switch",
    "Mesh",
    "IP",
    "MPLS",
    "Routing",
    "System",
    "Queues",
    "Files",
    "Log",
    "RADIUS",
    "Tools",
    "New Terminal",
    "Make Supout.rif",
    "Dude",
    "IPv6",
    "IoT",
    "Container",
    "LCD",
    "OpenFlow",
];

/// Nama aksi toolbar kanonis yang punya ikon khusus.
pub const TOOLBAR_ICON_NAMES: &[&str] = &[
    "add",
    "remove",
    "edit",
    "enable",
    "disable",
    "comment",
    "find",
    "filter",
    "refresh",
    "terminal",
    "graph",
    "safe-mode",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Menu {
    QuickSet,
    Capsman,
    Interfaces,
    Wireless,
    Bridge,
    Ppp,
    Switch,
    Mesh,
    Ip,
    Mpls,
    Routing,
    System,
    Queues,
    Files,
    Log,
    Radius,
    Tools,
    Terminal,
    Supout,
    Dude,
    Ipv6,
    Iot,
    Container,
    Lcd,
    OpenFlow,
    Generic,
}

fn menu_kind(name: &str) -> Menu {
    match normalize(name).as_str() {
        "quick set" | "quickset" => Menu::QuickSet,
        "capsman" | "caps man" => Menu::Capsman,
        "interfaces" | "interface" => Menu::Interfaces,
        "wireless" | "wifi" | "wi fi" | "wlan" => Menu::Wireless,
        "bridge" => Menu::Bridge,
        "ppp" => Menu::Ppp,
        "switch" => Menu::Switch,
        "mesh" => Menu::Mesh,
        "ip" => Menu::Ip,
        "mpls" => Menu::Mpls,
        "routing" => Menu::Routing,
        "system" => Menu::System,
        "queues" | "queue" => Menu::Queues,
        "files" | "file" => Menu::Files,
        "log" | "logs" => Menu::Log,
        "radius" => Menu::Radius,
        "tools" | "tool" => Menu::Tools,
        "new terminal" | "terminal" => Menu::Terminal,
        "make supout.rif" | "supout" | "supout.rif" | "make supout" => Menu::Supout,
        "dude" | "the dude" => Menu::Dude,
        "ipv6" => Menu::Ipv6,
        "iot" => Menu::Iot,
        "container" | "containers" => Menu::Container,
        "lcd" => Menu::Lcd,
        "openflow" | "open flow" => Menu::OpenFlow,
        _ => Menu::Generic,
    }
}

/// Apakah `name` punya ikon menu khusus (bukan generik)?
pub fn has_menu_icon(name: &str) -> bool {
    menu_kind(name) != Menu::Generic
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tool {
    Add,
    Remove,
    Edit,
    Enable,
    Disable,
    Comment,
    Find,
    Filter,
    Refresh,
    Terminal,
    Graph,
    SafeMode,
    Generic,
}

fn tool_kind(name: &str) -> Tool {
    match normalize(name).as_str() {
        "add" | "+" | "new" | "plus" => Tool::Add,
        "remove" | "-" | "delete" | "minus" => Tool::Remove,
        "edit" | "pencil" => Tool::Edit,
        "enable" | "check" | "ok" => Tool::Enable,
        "disable" | "cross" | "x" => Tool::Disable,
        "comment" | "comments" => Tool::Comment,
        "find" | "search" => Tool::Find,
        "filter" | "funnel" => Tool::Filter,
        "refresh" | "reload" => Tool::Refresh,
        "terminal" | "new terminal" | "console" => Tool::Terminal,
        "graph" | "graphs" | "traffic graph" | "chart" => Tool::Graph,
        "safe mode" | "safemode" => Tool::SafeMode,
        _ => Tool::Generic,
    }
}

/// Apakah `name` punya ikon toolbar khusus (bukan generik)?
pub fn has_toolbar_icon(name: &str) -> bool {
    tool_kind(name) != Tool::Generic
}

// ---------------------------------------------------------------------------
// API publik
// ---------------------------------------------------------------------------

/// Gambar ikon menu WinBox berwarna di dalam `rect` (ideal 16x16,
/// ukuran lain diskalakan proporsional dan terpusat).
/// `dark` = tema gelap aktif. Nama tak dikenal -> ikon generik.
pub fn draw_menu_icon(painter: &egui::Painter, rect: egui::Rect, name: &str, dark: bool) {
    let Some(c) = C::new(painter, rect, dark) else {
        return;
    };
    match menu_kind(name) {
        Menu::QuickSet => icon_quick_set(&c),
        Menu::Capsman => icon_capsman(&c),
        Menu::Interfaces => icon_interfaces(&c),
        Menu::Wireless => icon_wireless(&c),
        Menu::Bridge => icon_bridge(&c),
        Menu::Ppp => icon_ppp(&c),
        Menu::Switch => icon_switch(&c),
        Menu::Mesh => icon_mesh(&c),
        Menu::Ip => icon_ip(&c),
        Menu::Mpls => icon_mpls(&c),
        Menu::Routing => icon_routing(&c),
        Menu::System => icon_system(&c),
        Menu::Queues => icon_queues(&c),
        Menu::Files => icon_files(&c),
        Menu::Log => icon_log(&c),
        Menu::Radius => icon_radius(&c),
        Menu::Tools => icon_tools(&c),
        Menu::Terminal => icon_terminal(&c),
        Menu::Supout => icon_supout(&c),
        Menu::Dude => icon_dude(&c),
        Menu::Ipv6 => icon_ipv6(&c),
        Menu::Iot => icon_iot(&c),
        Menu::Container => icon_container(&c),
        Menu::Lcd => icon_lcd(&c),
        Menu::OpenFlow => icon_openflow(&c),
        Menu::Generic => icon_generic(&c),
    }
}

/// Gambar ikon toolbar (add/remove/edit/...) di dalam `rect`.
/// `dark` = tema gelap aktif. Nama tak dikenal -> ikon generik.
pub fn draw_toolbar_icon(painter: &egui::Painter, rect: egui::Rect, name: &str, dark: bool) {
    let Some(c) = C::new(painter, rect, dark) else {
        return;
    };
    match tool_kind(name) {
        Tool::Add => tool_add(&c),
        Tool::Remove => tool_remove(&c),
        Tool::Edit => tool_edit(&c),
        Tool::Enable => tool_enable(&c),
        Tool::Disable => tool_disable(&c),
        Tool::Comment => tool_comment(&c),
        Tool::Find => tool_find(&c),
        Tool::Filter => tool_filter(&c),
        Tool::Refresh => tool_refresh(&c),
        Tool::Terminal => icon_terminal(&c),
        Tool::Graph => tool_graph(&c),
        Tool::SafeMode => tool_safe_mode(&c),
        Tool::Generic => icon_generic(&c),
    }
}

// ---------------------------------------------------------------------------
// Ikon menu (grid 16x16, margin ~1)
// ---------------------------------------------------------------------------

/// Petir kuning bertepi oranye + kilau biru: "atur cepat".
fn icon_quick_set(c: &C) {
    c.sparkle(13.2, 3.0, 1.9, c.t(SKY));
    c.sparkle(2.8, 12.6, 1.5, c.t(SKY));
    c.poly(
        &[
            (9.4, 1.2),
            (3.8, 9.2),
            (6.9, 9.2),
            (5.6, 14.8),
            (12.2, 6.6),
            (9.0, 6.6),
        ],
        c.t(YELLOW),
        Some((0.9, c.t(AMBER))),
    );
}

/// AP pusat mengelola satelit: router tengah + 3 node AP terhubung.
fn icon_capsman(c: &C) {
    for (x, y) in [(3.0, 3.4), (13.0, 3.4), (8.0, 2.6)] {
        c.line(8.0, 9.0, x, y, 1.0, c.faint);
    }
    // Badan router pusat.
    c.fill(3.4, 9.2, 9.2, 4.6, 1.2, c.t(BLUE));
    c.fill(3.4, 9.2, 9.2, 1.5, 1.2, mix(c.t(BLUE), WHITE, 0.35));
    c.dot(5.6, 12.2, 0.85, c.t(GREEN));
    c.dot(8.0, 12.2, 0.85, c.t(YELLOW));
    c.line(9.8, 12.2, 11.6, 12.2, 1.1, WHITE);
    // Antena tengah + satelit AP.
    c.line(8.0, 9.2, 8.0, 6.4, 1.4, c.ink);
    c.node(3.0, 3.4, 2.0, c.t(TEAL));
    c.node(13.0, 3.4, 2.0, c.t(TEAL));
    c.node(8.0, 4.6, 2.1, c.t(ORANGE));
}

/// Kartu jaringan: sasis biru, 3 port RJ45, LED hijau/kuning.
fn icon_interfaces(c: &C) {
    c.fill(1.2, 4.4, 13.6, 7.6, 1.4, c.t(BLUE));
    c.fill(1.2, 4.4, 13.6, 2.0, 1.4, mix(c.t(BLUE), WHITE, 0.35));
    for (i, x) in [2.6, 6.4, 10.2].iter().enumerate() {
        c.fill(*x, 7.6, 3.2, 3.4, 0.5, rgb(15, 23, 42));
        // Pin emas di dalam port.
        for k in 0..3 {
            let px = x + 0.7 + k as f32 * 0.9;
            c.line(px, 7.9, px, 9.0, 0.55, c.t(YELLOW));
        }
        c.dot(x + 1.6, 5.9, 0.75, c.t(if i == 1 { YELLOW } else { GREEN }));
    }
    // Kaki kabel di bawah.
    for x in [4.2, 8.0, 11.8] {
        c.line(x, 12.0, x, 14.2, 1.3, c.muted);
    }
}

/// Menara antena ungu + gelombang sinyal cyan.
fn icon_wireless(c: &C) {
    c.waves(8.0, 8.6, c.t(CYAN));
    // Tiang + kaki tripod.
    c.line(8.0, 8.6, 8.0, 13.4, 1.6, c.t(PURPLE));
    c.line(8.0, 11.2, 5.2, 14.6, 1.4, c.t(PURPLE));
    c.line(8.0, 11.2, 10.8, 14.6, 1.4, c.t(PURPLE));
    c.line(6.4, 12.9, 9.6, 12.9, 1.0, c.t(VIOLET));
    c.line(4.2, 14.8, 11.8, 14.8, 1.4, c.ink);
}

/// Jembatan melengkung teal di atas gelombang air biru.
fn icon_bridge(c: &C) {
    // Dek + lengkung bawah.
    c.line(1.2, 6.4, 14.8, 6.4, 1.9, c.t(TEAL));
    c.arc(8.0, 6.4, 5.4, 15.0, 165.0, 1.6, c.t(TEAL));
    // Tiang gantung.
    for x in [3.4, 5.8, 8.0, 10.2, 12.6] {
        let dx = x - 8.0;
        let y = 6.4 + (5.4f32.powi(2) - dx * dx).sqrt();
        c.line(x, 6.4, x, y, 0.9, c.t(CYAN));
    }
    // Pilar tepi + lampu.
    c.fill(1.4, 6.4, 1.7, 5.6, 0.4, c.t(SLATE));
    c.fill(12.9, 6.4, 1.7, 5.6, 0.4, c.t(SLATE));
    c.dot(2.25, 4.6, 1.0, c.t(YELLOW));
    c.dot(13.75, 4.6, 1.0, c.t(YELLOW));
    // Air.
    for (y, x0) in [(13.4, 2.0), (14.9, 4.4)] {
        let pts: Vec<(f32, f32)> = (0..=16)
            .map(|i| {
                let x = x0 + i as f32 * 0.62;
                (x, y + 0.45 * ((x - x0) * 1.9).sin())
            })
            .collect();
        c.path(&pts, 1.1, c.t(SKY), false);
    }
}

/// Terowongan PPP: dua ujung terhubung pipa, panah dua arah.
fn icon_ppp(c: &C) {
    // Pipa terowongan.
    c.fill(3.2, 4.9, 9.6, 6.2, 3.1, mix(c.t(PURPLE), c.paper, 0.55));
    c.frame(3.2, 4.9, 9.6, 6.2, 3.1, 1.1, c.t(PURPLE));
    // Arus dua arah di dalam pipa.
    c.arrow(5.0, 6.9, 11.0, 6.9, 1.4, c.t(GREEN));
    c.arrow(11.0, 9.1, 5.0, 9.1, 1.4, c.t(ORANGE));
    // Ujung-ujung sesi.
    c.node(3.0, 8.0, 2.6, c.t(PURPLE));
    c.node(13.0, 8.0, 2.6, c.t(PINK));
    c.dot(3.0, 8.0, 0.7, WHITE);
    c.dot(13.0, 8.0, 0.7, WHITE);
}

/// Switch: kotak port dengan panah silang (switching) di atasnya.
fn icon_switch(c: &C) {
    c.arrow(3.2, 3.6, 12.4, 3.6, 1.4, c.t(GREEN));
    c.arrow(12.8, 6.0, 3.6, 6.0, 1.4, c.t(ORANGE));
    c.fill(1.4, 8.2, 13.2, 5.4, 1.2, c.t(SLATE));
    c.fill(1.4, 8.2, 13.2, 1.6, 1.2, mix(c.t(SLATE), WHITE, 0.35));
    for x in [3.4, 6.2, 9.0, 11.8] {
        c.fill(x - 1.0, 10.6, 2.0, 1.9, 0.4, rgb(15, 23, 42));
        c.dot(x, 9.4, 0.6, c.t(GREEN));
    }
}

/// Jaring mesh: node warna-warni saling terhubung penuh.
fn icon_mesh(c: &C) {
    let nodes: [(f32, f32, Color32); 6] = [
        (3.2, 4.2, BLUE),
        (8.0, 2.8, ORANGE),
        (12.8, 4.6, TEAL),
        (4.6, 10.6, PURPLE),
        (11.4, 11.0, PINK),
        (8.0, 13.4, GREEN),
    ];
    for i in 0..nodes.len() {
        for j in (i + 1)..nodes.len() {
            // Hubungkan yang berdekatan saja supaya tidak jadi benang kusut.
            let (x1, y1, _) = nodes[i];
            let (x2, y2, _) = nodes[j];
            if (x2 - x1).hypot(y2 - y1) < 8.6 {
                c.line(x1, y1, x2, y2, 0.85, c.faint);
            }
        }
    }
    for (x, y, col) in nodes {
        c.node(x, y, 1.9, c.t(col));
    }
}

/// Globe IP: bola biru, meridian, daratan hijau.
fn icon_ip(c: &C) {
    c.dot(8.0, 8.0, 6.6, c.t(SKY));
    // Daratan.
    c.poly(
        &[(4.2, 5.4), (6.8, 4.2), (7.6, 6.4), (5.8, 8.0), (4.0, 7.4)],
        c.t(GREEN),
        None,
    );
    c.poly(
        &[
            (9.6, 9.4),
            (12.2, 9.0),
            (12.6, 11.4),
            (10.2, 12.4),
            (9.2, 11.0),
        ],
        c.t(LIME),
        None,
    );
    // Meridian & paralel.
    c.ring(8.0, 8.0, 6.6, 1.1, c.t(BLUE));
    c.arc(8.0, 8.0, 6.6, 90.0, 270.0, 0.9, c.t(BLUE));
    // Elips meridian tengah digambar sebagai dua busur sempit.
    let pts: Vec<(f32, f32)> = (0..=24)
        .map(|i| {
            let a = i as f32 / 24.0 * std::f32::consts::TAU;
            (8.0 + 3.0 * a.sin(), 8.0 - 6.6 * a.cos())
        })
        .collect();
    c.path(&pts, 0.85, c.t(BLUE), true);
    c.line(1.7, 8.0, 14.3, 8.0, 0.85, c.t(BLUE));
}

/// Label MPLS bertumpuk dengan panah tembus.
fn icon_mpls(c: &C) {
    // Label belakang.
    c.poly(
        &[(2.6, 3.0), (9.4, 3.0), (12.2, 5.8), (9.4, 8.6), (2.6, 8.6)],
        mix(c.t(BLUE), c.paper, 0.45),
        Some((0.9, c.t(BLUE))),
    );
    // Label depan.
    c.poly(
        &[
            (2.6, 7.6),
            (9.4, 7.6),
            (12.2, 10.4),
            (9.4, 13.2),
            (2.6, 13.2),
        ],
        c.t(ORANGE),
        Some((0.9, c.t(BROWN))),
    );
    c.dot(4.6, 10.4, 1.0, WHITE);
    c.line(6.6, 9.6, 9.2, 9.6, 1.1, WHITE);
    c.line(6.6, 11.3, 8.4, 11.3, 1.1, WHITE);
    // Panah label-switching.
    c.arrow(10.6, 13.8, 14.4, 13.8, 1.4, c.t(GREEN));
}

/// Rute routing: jalur putus-putus dari titik awal ke bendera tujuan.
fn icon_routing(c: &C) {
    // Peta samar.
    c.fill(1.6, 2.4, 12.8, 11.2, 1.4, mix(c.t(GREEN), c.paper, 0.82));
    c.frame(1.6, 2.4, 12.8, 11.2, 1.4, 1.0, c.t(TEAL));
    c.path(&[(5.8, 2.4), (5.8, 13.6)], 0.8, c.faint, false);
    c.path(&[(10.4, 2.4), (10.4, 13.6)], 0.8, c.faint, false);
    // Jalur rute melengkung (segmen putus-putus).
    let route: Vec<(f32, f32)> = (0..=28)
        .map(|i| {
            let t = i as f32 / 28.0;
            let x = 3.6 + 8.6 * t;
            let y = 11.6 - 6.8 * t + 1.5 * (t * std::f32::consts::PI).sin();
            (x, y)
        })
        .collect();
    for seg in route.chunks(4) {
        if seg.len() > 1 {
            c.path(seg, 1.5, c.t(ORANGE), false);
        }
    }
    c.node(3.6, 11.6, 1.8, c.t(BLUE));
    // Bendera tujuan.
    c.line(12.2, 3.2, 12.2, 7.4, 1.3, c.ink);
    c.poly(&[(12.2, 3.2), (14.6, 4.1), (12.2, 5.1)], c.t(RED), None);
}

/// Roda gigi sistem biru-abu.
fn icon_system(c: &C) {
    c.gear(8.0, 8.0, 6.9, 5.1, 8, c.t(SLATE));
    c.dot(8.0, 8.0, 1.35, c.t(BLUE));
}

/// Antrean: corong + batang antrean dengan garis batas merah.
fn icon_queues(c: &C) {
    // Batang-batang antrean.
    for (x, h, col) in [(2.2, 4.6, SKY), (5.6, 7.4, BLUE), (9.0, 10.2, PURPLE)] {
        c.fill(x, 14.2 - h, 2.7, h, 0.6, c.t(col));
    }
    // Garis batas (limit) merah putus-putus.
    for x in [1.6, 4.6, 7.6, 10.6] {
        c.line(x, 3.4, x + 2.0, 3.4, 1.2, c.t(RED));
    }
    // Corong di kanan atas.
    c.poly(
        &[
            (11.2, 5.2),
            (15.0, 5.2),
            (13.7, 8.6),
            (13.7, 12.6),
            (12.5, 13.6),
            (12.5, 8.6),
        ],
        c.t(AMBER),
        Some((0.8, c.t(BROWN))),
    );
    c.line(1.4, 14.4, 14.6, 14.4, 1.3, c.ink);
}

/// Folder kuning dengan dokumen biru menyembul di belakangnya.
fn icon_files(c: &C) {
    // Dokumen di belakang, menjulang di atas folder.
    c.fill(5.0, 1.6, 6.6, 8.0, 0.7, c.paper);
    c.frame(5.0, 1.6, 6.6, 8.0, 0.7, 0.9, c.t(BLUE));
    c.line(6.2, 3.8, 10.4, 3.8, 1.0, c.t(SKY));
    c.line(6.2, 5.8, 10.4, 5.8, 1.0, c.faint);
    // Badan folder.
    c.poly(
        &[
            (1.6, 6.6),
            (6.2, 6.6),
            (7.6, 8.2),
            (14.4, 8.2),
            (14.4, 13.8),
            (1.6, 13.8),
        ],
        c.t(YELLOW),
        Some((0.9, c.t(AMBER))),
    );
    c.fill(1.6, 8.2, 12.8, 1.7, 0.0, mix(c.t(YELLOW), WHITE, 0.38));
}

/// Halaman log: baris-baris dengan titik severity warna-warni.
fn icon_log(c: &C) {
    c.fill(3.0, 1.6, 10.0, 12.8, 1.0, c.paper);
    c.frame(3.0, 1.6, 10.0, 12.8, 1.0, 1.1, c.t(SLATE));
    // Lipatan sudut kanan atas.
    c.poly(&[(10.4, 1.6), (13.0, 4.2), (10.4, 4.2)], c.faint, None);
    for (y, col, w) in [
        (5.6, GREEN, 5.6),
        (8.2, YELLOW, 6.4),
        (10.8, RED, 4.6),
        (13.0, SKY, 5.8),
    ] {
        c.dot(5.0, y, 0.95, c.t(col));
        c.line(7.0, y, 7.0 + w * 0.78, y, 1.05, c.muted);
    }
}

/// Server RADIUS ungu + kunci emas (autentikasi).
fn icon_radius(c: &C) {
    for y in [2.6, 6.6] {
        c.fill(2.0, y, 9.6, 3.4, 1.0, c.t(PURPLE));
        c.dot(4.0, y + 1.7, 0.8, c.t(GREEN));
        c.line(
            6.0,
            y + 1.7,
            10.0,
            y + 1.7,
            1.1,
            mix(c.t(PURPLE), WHITE, 0.55),
        );
    }
    // Kunci emas diagonal di kanan bawah.
    c.ring(11.6, 11.0, 2.5, 1.7, c.t(AMBER));
    c.line(9.9, 12.7, 6.4, 14.6, 1.9, c.t(AMBER));
    c.line(7.6, 13.9, 7.6, 15.2, 1.6, c.t(AMBER));
    c.line(6.4, 14.6, 6.4, 15.6, 1.6, c.t(AMBER));
}

/// Kunci pas besar diagonal + roda gigi kecil di belakang.
fn icon_tools(c: &C) {
    // Roda gigi kecil kiri atas.
    c.gear(4.6, 4.6, 3.4, 2.5, 6, c.t(AMBER));
    // Gagang kunci pas.
    c.line(9.8, 6.8, 4.2, 12.4, 3.0, c.t(SLATE));
    c.dot(4.2, 12.4, 1.7, c.t(SLATE));
    c.dot(4.2, 12.4, 0.8, c.paper);
    // Kepala kunci pas (cincin berahang terbuka ke kanan atas).
    c.ring(11.4, 5.2, 3.1, 2.1, c.t(SLATE));
    // Takik rahang: irisan warna kertas (latar pohon menu nyaris sama
    // dengan paper di tema terang maupun gelap).
    c.poly(&[(11.4, 5.2), (15.0, 2.2), (15.2, 6.4)], c.paper, None);
    c.line(11.4, 5.2, 14.6, 2.8, 1.0, c.t(SLATE));
    c.line(11.4, 5.2, 14.8, 6.2, 1.0, c.t(SLATE));
}

/// Jendela terminal gelap dengan prompt hijau `>_`.
fn icon_terminal(c: &C) {
    c.fill(1.4, 2.6, 13.2, 10.8, 1.6, rgb(15, 23, 42));
    c.frame(1.4, 2.6, 13.2, 10.8, 1.6, 1.0, c.t(SLATE));
    // Bilah judul + lampu jendela.
    c.fill(1.4, 2.6, 13.2, 2.7, 1.6, rgb(51, 65, 85));
    c.fill(1.4, 4.2, 13.2, 1.1, 0.0, rgb(51, 65, 85));
    c.dot(3.6, 4.0, 0.8, c.t(RED));
    c.dot(6.0, 4.0, 0.8, c.t(YELLOW));
    c.dot(8.4, 4.0, 0.8, c.t(GREEN));
    // Prompt >_ digambar vektor.
    c.path(
        &[(4.0, 7.6), (6.6, 9.6), (4.0, 11.6)],
        1.7,
        rgb(74, 222, 128),
        false,
    );
    c.line(8.0, 11.6, 11.6, 11.6, 1.7, rgb(74, 222, 128));
}

/// Paket supout: kardus cokelat + panah unggah merah (kirim ke support).
fn icon_supout(c: &C) {
    // Kardus.
    c.fill(2.2, 6.2, 11.6, 7.8, 0.8, c.t(rgb(217, 164, 65)));
    c.frame(2.2, 6.2, 11.6, 7.8, 0.8, 1.0, c.t(BROWN));
    // Tutup kardus + lakban.
    c.poly(
        &[(2.2, 6.2), (4.4, 3.8), (11.6, 3.8), (13.8, 6.2)],
        mix(c.t(rgb(217, 164, 65)), WHITE, 0.30),
        Some((0.9, c.t(BROWN))),
    );
    c.line(8.0, 3.8, 8.0, 14.0, 1.6, mix(c.t(BROWN), c.paper, 0.25));
    // Lencana panah unggah.
    c.node(12.6, 12.4, 2.9, c.t(RED));
    c.arrow(12.6, 13.9, 12.6, 10.9, 1.5, WHITE);
}

/// The Dude: monitor peta jaringan (node + tautan di layar).
fn icon_dude(c: &C) {
    c.fill(1.6, 2.4, 12.8, 9.6, 1.4, rgb(15, 23, 42));
    c.fill(
        2.6,
        3.4,
        10.8,
        7.6,
        0.8,
        mix(c.t(BLUE), rgb(15, 23, 42), 0.45),
    );
    let nodes = [(5.0, 5.6), (8.2, 4.8), (11.2, 6.2), (6.4, 9.2), (10.4, 9.4)];
    for (a, b) in [(0, 1), (1, 2), (0, 3), (3, 4), (4, 2), (1, 4)] {
        c.line(
            nodes[a].0,
            nodes[a].1,
            nodes[b].0,
            nodes[b].1,
            0.8,
            c.t(SKY),
        );
    }
    for (i, (x, y)) in nodes.iter().enumerate() {
        c.dot(*x, *y, 1.05, c.t(if i == 2 { RED } else { GREEN }));
    }
    // Leher + kaki monitor.
    c.fill(7.2, 12.0, 1.6, 1.8, 0.0, c.t(SLATE));
    c.line(4.6, 14.4, 11.4, 14.4, 1.7, c.t(SLATE));
}

/// IPv6: heksagon (hex) teal-ungu dengan node di sudutnya.
fn icon_ipv6(c: &C) {
    let hex: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = (i as f32 * 60.0 - 90.0).to_radians();
            (8.0 + 6.4 * a.cos(), 8.0 + 6.4 * a.sin())
        })
        .collect();
    c.poly(&hex, mix(c.t(TEAL), c.paper, 0.72), Some((1.3, c.t(TEAL))));
    // Node sudut + hub tengah.
    for &(x, y) in &hex {
        c.line(8.0, 8.0, x, y, 0.8, c.faint);
    }
    for (i, &(x, y)) in hex.iter().enumerate() {
        c.node(x, y, 1.55, c.t(if i % 2 == 0 { TEAL } else { PURPLE }));
    }
    c.node(8.0, 8.0, 2.0, c.t(PURPLE));
    c.dot(8.0, 8.0, 0.75, WHITE);
}

/// IoT: chip dengan pin + gelombang sinyal kecil.
fn icon_iot(c: &C) {
    // Pin chip.
    for t in [5.2, 8.0, 10.8] {
        c.line(t, 3.4, t, 5.0, 1.3, c.muted);
        c.line(t, 11.0, t, 12.6, 1.3, c.muted);
        c.line(3.4, t, 5.0, t, 1.3, c.muted);
        c.line(11.0, t, 12.6, t, 1.3, c.muted);
    }
    c.fill(4.6, 4.6, 6.8, 6.8, 1.4, c.t(INDIGO));
    c.frame(4.6, 4.6, 6.8, 6.8, 1.4, 1.0, mix(c.t(INDIGO), c.ink, 0.3));
    c.fill(6.4, 6.4, 3.2, 3.2, 0.8, mix(c.t(INDIGO), WHITE, 0.45));
    // Sinyal nirkabel dari sudut kanan atas chip.
    c.arc(12.2, 3.8, 1.9, -80.0, 10.0, 1.3, c.t(TEAL));
    c.arc(12.2, 3.8, 3.3, -80.0, 10.0, 1.3, c.t(TEAL));
    c.dot(12.2, 3.8, 1.0, c.t(TEAL));
}

/// Container: peti kemas biru bergelombang + kait crane.
fn icon_container(c: &C) {
    // Kait crane.
    c.line(8.0, 1.2, 8.0, 3.2, 1.4, c.ink);
    c.line(4.6, 5.4, 8.0, 3.2, 1.1, c.muted);
    c.line(11.4, 5.4, 8.0, 3.2, 1.1, c.muted);
    // Badan peti.
    c.fill(1.8, 5.4, 12.4, 8.2, 0.7, c.t(BLUE));
    c.frame(1.8, 5.4, 12.4, 8.2, 0.7, 1.1, mix(c.t(BLUE), c.ink, 0.35));
    // Gelombang vertikal peti kemas.
    for x in [4.2, 6.6, 9.0, 11.4] {
        c.line(x, 6.2, x, 12.8, 1.5, mix(c.t(BLUE), WHITE, 0.35));
    }
    c.line(1.8, 7.4, 14.2, 7.4, 1.0, mix(c.t(BLUE), c.ink, 0.25));
}

/// Panel LCD cyan dengan segmen tampilan + tombol.
fn icon_lcd(c: &C) {
    c.fill(1.8, 3.0, 12.4, 8.6, 1.4, c.t(SLATE));
    c.fill(3.0, 4.2, 10.0, 6.2, 0.8, mix(c.t(CYAN), WHITE, 0.55));
    // Segmen angka stilasi di layar.
    for x in [4.6, 7.6, 10.6] {
        c.frame(x - 1.0, 5.4, 2.0, 3.8, 0.5, 1.15, c.t(CYAN));
        c.line(x - 1.0, 7.3, x + 1.0, 7.3, 1.0, c.t(CYAN));
    }
    // Tombol bawah panel.
    for (x, col) in [(5.0, GREEN), (8.0, YELLOW), (11.0, RED)] {
        c.dot(x, 13.4, 1.15, c.t(col));
    }
}

/// OpenFlow: alur bercabang dari satu node ke dua tujuan.
fn icon_openflow(c: &C) {
    c.node(3.2, 8.0, 2.4, c.t(ORANGE));
    c.dot(3.2, 8.0, 0.8, WHITE);
    // Cabang atas & bawah.
    c.path(
        &[(5.4, 7.0), (8.4, 7.0), (10.6, 4.2)],
        1.5,
        c.t(BLUE),
        false,
    );
    c.head(11.4, 3.6, -52.0, 2.6, c.t(BLUE));
    c.path(
        &[(5.4, 9.0), (8.4, 9.0), (10.6, 11.8)],
        1.5,
        c.t(TEAL),
        false,
    );
    c.head(11.4, 12.4, 52.0, 2.6, c.t(TEAL));
    c.node(13.2, 3.4, 2.1, c.t(BLUE));
    c.node(13.2, 12.6, 2.1, c.t(TEAL));
    c.dot(13.2, 3.4, 0.7, WHITE);
    c.dot(13.2, 12.6, 0.7, WHITE);
}

/// Generik: jendela aplikasi abu-biru dengan titik-titik menu.
fn icon_generic(c: &C) {
    c.fill(2.4, 2.4, 11.2, 11.2, 1.8, mix(c.t(STEEL), c.paper, 0.55));
    c.frame(2.4, 2.4, 11.2, 11.2, 1.8, 1.1, c.t(STEEL));
    c.line(2.4, 5.6, 13.6, 5.6, 1.0, c.t(STEEL));
    c.dot(4.4, 4.0, 0.8, c.t(STEEL));
    for (x, y, col) in [
        (5.6, 8.2, BLUE),
        (10.4, 8.2, TEAL),
        (5.6, 11.4, ORANGE),
        (10.4, 11.4, PURPLE),
    ] {
        c.dot(x, y, 1.35, c.t(col));
    }
}

// ---------------------------------------------------------------------------
// Ikon toolbar
// ---------------------------------------------------------------------------

/// Lingkaran berwarna + simbol putih di tengah (gaya tombol WinBox).
fn badge(c: &C, col: Color32) {
    c.dot(8.0, 8.0, 6.7, c.t(col));
    c.ring(8.0, 8.0, 6.7, 1.0, mix(c.t(col), c.ink, 0.30));
    // Sorot kaca di kiri atas.
    c.arc(
        8.0,
        8.0,
        5.5,
        -165.0,
        -95.0,
        1.5,
        mix(c.t(col), WHITE, 0.55),
    );
}

fn tool_add(c: &C) {
    badge(c, GREEN);
    c.line(8.0, 4.6, 8.0, 11.4, 2.2, WHITE);
    c.line(4.6, 8.0, 11.4, 8.0, 2.2, WHITE);
}

fn tool_remove(c: &C) {
    badge(c, RED);
    c.line(4.6, 8.0, 11.4, 8.0, 2.2, WHITE);
}

fn tool_enable(c: &C) {
    badge(c, GREEN);
    c.path(&[(4.8, 8.4), (7.0, 10.8), (11.4, 5.4)], 2.2, WHITE, false);
}

fn tool_disable(c: &C) {
    badge(c, SLATE);
    c.line(5.4, 5.4, 10.6, 10.6, 2.1, WHITE);
    c.line(10.6, 5.4, 5.4, 10.6, 2.1, c.t(RED));
}

/// Pensil kuning diagonal dengan ujung grafit.
fn tool_edit(c: &C) {
    // Badan pensil.
    c.poly(
        &[(11.8, 2.4), (13.6, 4.2), (6.4, 11.4), (4.6, 9.6)],
        c.t(YELLOW),
        Some((0.9, c.t(AMBER))),
    );
    // Penghapus merah muda.
    c.poly(
        &[(11.8, 2.4), (13.0, 1.4), (14.6, 3.0), (13.6, 4.2)],
        c.t(PINK),
        Some((0.8, mix(c.t(PINK), c.ink, 0.3))),
    );
    // Kayu + grafit.
    c.poly(
        &[(4.6, 9.6), (6.4, 11.4), (2.6, 13.4)],
        mix(c.t(BROWN), WHITE, 0.45),
        None,
    );
    c.poly(&[(3.8, 11.4), (4.8, 12.4), (2.6, 13.4)], c.ink, None);
    // Garis tulisan.
    c.line(3.0, 15.0, 11.0, 15.0, 1.4, c.t(BLUE));
}

/// Balon komentar biru dengan garis teks.
fn tool_comment(c: &C) {
    c.poly(
        &[
            (2.6, 3.0),
            (13.4, 3.0),
            (13.4, 10.6),
            (8.6, 10.6),
            (5.0, 14.2),
            (5.0, 10.6),
            (2.6, 10.6),
        ],
        c.t(BLUE),
        Some((1.0, mix(c.t(BLUE), c.ink, 0.30))),
    );
    c.line(5.0, 5.8, 11.0, 5.8, 1.5, WHITE);
    c.line(5.0, 8.4, 9.2, 8.4, 1.5, mix(c.t(BLUE), WHITE, 0.65));
}

/// Kaca pembesar: lensa cyan + gagang cokelat.
fn tool_find(c: &C) {
    c.line(10.4, 10.4, 14.2, 14.2, 2.6, c.t(BROWN));
    c.dot(6.8, 6.8, 4.9, mix(c.t(CYAN), c.paper, 0.55));
    c.ring(6.8, 6.8, 4.9, 1.7, c.t(BLUE));
    // Kilau lensa.
    c.arc(6.8, 6.8, 3.5, -160.0, -100.0, 1.5, WHITE);
    c.dot(6.8, 6.8, 1.1, c.t(BLUE));
}

/// Corong filter teal dengan tetesan hasil saringan.
fn tool_filter(c: &C) {
    c.poly(
        &[
            (2.4, 3.0),
            (13.6, 3.0),
            (9.8, 8.6),
            (9.8, 13.4),
            (6.2, 14.8),
            (6.2, 8.6),
        ],
        c.t(TEAL),
        Some((1.0, mix(c.t(TEAL), c.ink, 0.30))),
    );
    c.fill(2.4, 3.0, 11.2, 1.8, 0.6, mix(c.t(TEAL), WHITE, 0.35));
    c.dot(12.6, 12.8, 1.5, c.t(SKY));
    c.dot(14.0, 10.2, 1.0, c.t(SKY));
}

/// Dua panah melingkar biru/hijau (muat ulang).
fn tool_refresh(c: &C) {
    c.arc(8.0, 8.0, 5.6, -95.0, 55.0, 2.0, c.t(BLUE));
    c.head(11.6, 12.3, 118.0, 3.4, c.t(BLUE));
    c.arc(8.0, 8.0, 5.6, 85.0, 235.0, 2.0, c.t(GREEN));
    c.head(4.4, 3.7, -62.0, 3.4, c.t(GREEN));
}

/// Grafik traffic: sumbu + batang samar + garis RX/TX.
fn tool_graph(c: &C) {
    // Batang latar.
    for (x, h) in [(3.6, 4.0), (6.4, 6.4), (9.2, 5.0), (12.0, 8.6)] {
        c.fill(x, 13.6 - h, 2.2, h, 0.5, mix(c.t(SKY), c.paper, 0.55));
    }
    // Garis RX hijau & TX merah.
    c.path(
        &[
            (2.8, 11.4),
            (5.6, 8.6),
            (8.4, 10.0),
            (11.2, 5.8),
            (13.8, 4.2),
        ],
        1.7,
        c.t(GREEN),
        false,
    );
    c.path(
        &[
            (2.8, 12.8),
            (5.6, 11.6),
            (8.4, 12.4),
            (11.2, 9.4),
            (13.8, 7.8),
        ],
        1.7,
        c.t(RED),
        false,
    );
    // Sumbu.
    c.line(2.2, 2.6, 2.2, 13.8, 1.4, c.ink);
    c.line(2.2, 13.8, 14.4, 13.8, 1.4, c.ink);
}

/// Perisai safe-mode hijau + gembok emas.
fn tool_safe_mode(c: &C) {
    c.poly(
        &[
            (8.0, 1.6),
            (13.4, 3.6),
            (13.4, 8.2),
            (11.6, 12.6),
            (8.0, 14.8),
            (4.4, 12.6),
            (2.6, 8.2),
            (2.6, 3.6),
        ],
        c.t(GREEN),
        Some((1.1, mix(c.t(GREEN), c.ink, 0.35))),
    );
    // Belahan perisai lebih terang.
    c.poly(
        &[
            (8.0, 1.6),
            (13.4, 3.6),
            (13.4, 8.2),
            (11.6, 12.6),
            (8.0, 14.8),
        ],
        mix(c.t(GREEN), WHITE, 0.28),
        None,
    );
    // Gembok.
    c.arc(8.0, 8.2, 2.0, 180.0, 360.0, 1.5, c.t(YELLOW));
    c.fill(5.4, 8.2, 5.2, 4.2, 0.9, c.t(YELLOW));
    c.frame(5.4, 8.2, 5.2, 4.2, 0.9, 0.9, c.t(AMBER));
    c.dot(8.0, 9.9, 0.95, c.t(BROWN));
    c.line(8.0, 10.4, 8.0, 11.6, 1.1, c.t(BROWN));
}

// ---------------------------------------------------------------------------
// Triangulasi polygon sederhana (ear clipping)
// ---------------------------------------------------------------------------

/// Luas bertanda polygon (shoelace).
fn signed_area(pts: &[(f32, f32)]) -> f32 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % pts.len()];
        a += x1 * y2 - x2 * y1;
    }
    a / 2.0
}

fn cross(o: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

fn point_in_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let d1 = cross(a, b, p);
    let d2 = cross(b, c, p);
    let d3 = cross(c, a, p);
    let has_neg = d1 < -1e-6 || d2 < -1e-6 || d3 < -1e-6;
    let has_pos = d1 > 1e-6 || d2 > 1e-6 || d3 > 1e-6;
    !(has_neg && has_pos)
}

/// Triangulasi polygon sederhana (convex maupun non-convex) menjadi
/// segitiga-segitiga indeks ke `pts`. Polygon degenerat -> kosong/fan.
fn triangulate(pts: &[(f32, f32)]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }
    let orient = if signed_area(pts) >= 0.0 { 1.0 } else { -1.0 };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0usize;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n * 4 {
            break; // polygon aneh: berhenti, sisa di-fan di bawah
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, cc) = (pts[ia], pts[ib], pts[ic]);
            // Sudut harus convex terhadap orientasi polygon.
            if cross(a, b, cc) * orient <= 1e-9 {
                continue;
            }
            // Tidak boleh ada titik lain di dalam segitiga telinga.
            let occupied = idx
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && point_in_tri(pts[j], a, b, cc));
            if occupied {
                continue;
            }
            tris.push([ia, ib, ic]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    } else {
        // Cadangan fan untuk sisa yang gagal di-clip (seharusnya tak terjadi
        // untuk bentuk ikon di file ini; lebih baik tergambar daripada kosong).
        for i in 1..idx.len().saturating_sub(1) {
            tris.push([idx[0], idx[i], idx[i + 1]]);
        }
    }
    tris
}

// ---------------------------------------------------------------------------
// Tes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semua_nama_kanonis_punya_ikon() {
        assert_eq!(MENU_ICON_NAMES.len(), 25);
        assert_eq!(TOOLBAR_ICON_NAMES.len(), 12);
        for name in MENU_ICON_NAMES {
            assert!(has_menu_icon(name), "menu {name} harus punya ikon khusus");
        }
        for name in TOOLBAR_ICON_NAMES {
            assert!(
                has_toolbar_icon(name),
                "toolbar {name} harus punya ikon khusus"
            );
        }
    }

    #[test]
    fn alias_dan_normalisasi() {
        assert_eq!(menu_kind("  WiFi "), Menu::Wireless);
        assert_eq!(menu_kind("CAPSMAN"), Menu::Capsman);
        assert_eq!(menu_kind("make   supout.rif"), Menu::Supout);
        assert_eq!(menu_kind("The Dude"), Menu::Dude);
        assert_eq!(menu_kind("Menu Antah Berantah"), Menu::Generic);
        assert_eq!(tool_kind("safe-mode"), Tool::SafeMode);
        assert_eq!(tool_kind("Safe Mode"), Tool::SafeMode);
        assert_eq!(tool_kind("+"), Tool::Add);
        assert_eq!(tool_kind("search"), Tool::Find);
        assert!(!has_menu_icon(""));
        assert!(!has_toolbar_icon("entah"));
    }

    #[test]
    fn triangulasi_polygon_non_convex() {
        // Petir Quick Set: non-convex, luas segitiga harus = luas polygon.
        let bolt = [
            (9.4, 1.2),
            (3.8, 9.2),
            (6.9, 9.2),
            (5.6, 14.8),
            (12.2, 6.6),
            (9.0, 6.6),
        ];
        let tris = triangulate(&bolt);
        assert_eq!(tris.len(), bolt.len() - 2);
        let tri_area: f32 = tris
            .iter()
            .map(|t| cross(bolt[t[0]], bolt[t[1]], bolt[t[2]]).abs() / 2.0)
            .sum();
        assert!((tri_area - signed_area(&bolt).abs()).abs() < 0.01);
        assert!(triangulate(&[(0.0, 0.0), (1.0, 1.0)]).is_empty());
    }

    #[test]
    fn tone_gelap_lebih_terang() {
        let terang = tone(BLUE, false);
        let gelap = tone(BLUE, true);
        assert_eq!(terang, BLUE);
        assert!(gelap.r() > terang.r() && gelap.g() > terang.g());
    }

    #[test]
    fn gambar_semua_ikon_tanpa_panik() {
        let ctx = egui::Context::default();
        let painter = ctx.layer_painter(egui::LayerId::background());
        // Berbagai ukuran termasuk mungil, besar, non-persegi, dan kosong.
        let rects = [
            Rect::from_min_size(Pos2::new(0.0, 0.0), egui::vec2(16.0, 16.0)),
            Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(8.0, 8.0)),
            Rect::from_min_size(Pos2::new(0.0, 0.0), egui::vec2(64.0, 32.0)),
            Rect::from_min_size(Pos2::new(5.0, 5.0), egui::vec2(0.0, 0.0)),
        ];
        for rect in rects {
            for dark in [false, true] {
                for name in MENU_ICON_NAMES {
                    draw_menu_icon(&painter, rect, name, dark);
                }
                draw_menu_icon(&painter, rect, "Tidak Dikenal", dark);
                for name in TOOLBAR_ICON_NAMES {
                    draw_toolbar_icon(&painter, rect, name, dark);
                }
                draw_toolbar_icon(&painter, rect, "tidak-dikenal", dark);
            }
        }
    }
}
