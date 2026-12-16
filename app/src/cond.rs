//! H-COND (Batch 6): renderer node struktural & kondisional generik
//! dari descriptor .jg nyata 7.25.2 — tab, tuple, separator, slot,
//! cond, dynamic, static, opt, union, deck, graph/graphbox, statusbar,
//! toolbar, contextmenu, plus panes/request/views/model/status.
//!
//! Semantik terobservasi di descriptor nyata:
//! - `cond {name, c:[{on, pred}]}` mendefinisikan kondisi bernama;
//!   field ber-atribut `on:'<nama>'` tampil hanya bila kondisi benar.
//!   `hide:1`/`hidedynamicly:1` TIDAK membalik pred (Batch 7: bukti
//!   pasangan cond `dyn`/`stat`, `newfileman`/`oldfileman`, dan
//!   Ethernet `poe`/`sfp` — pred adalah syarat tampil; hide vs
//!   hidedynamicly hanya beda statis/dinamis). `makero:1` berarti
//!   field tampil tapi read-only bila pred salah. `oron:'<nama>'`
//!   (9 kemunculan, mis. Modem `antennaswitchauto` oron
//!   `antennaswitch`) = cond ini ATAU cond bernama itu [ASUMSI
//!   dari nama + pasangan contohnya]. Definisi cond bernama sama
//!   dalam satu form (LTE `roaming` ×2 beda pred) digabung ATAU
//!   agar field tidak hilang karena definisi terakhir menimpa.
//! - `slot {slot, pred}` mengevaluasi pred atas nilai slot bernama
//!   (bitmap/number/bool/string dari objek router).
//! - `deck {panes:[{on|vals, c}]}` memilih satu pane aktif.
//! - `alias {name}` (Batch 16: Passthrough Mangle di 9 pane deck,
//!   Secret/Certificate/Username/Password IPsec Identities)
//!   adalah rujukan ke field bernama sama di form yang sama —
//!   satu nilai wire yang sama, dirender di pane mana pun alias
//!   itu muncul. Target dikumpulkan `collect_alias_targets`;
//!   alias tanpa target tampil berlabel, tidak hilang diam-diam.
//! - `union {c:[varian]}` satu nilai dari beberapa tipe alternatif.
//! - `dynamic {path, pred}` / `static {map}` sumber pilihan enum:
//!   dinamis dari router (mock berlabel sampai login nyata), statis
//!   sudah menjadi options field.
//! Nilai belum diketahui = tampil (jangan sembunyikan diam-diam),
//! tipe masa depan = label generik + isi tetap dirender, tidak crash.

use crate::desc::{self, DeviceCaps};
use crate::field::{self, FieldState};
use eframe::egui;
use smi_winbox_poc::jg::Jg;
use std::collections::{HashMap, HashSet};

/// Node struktural/kondisional yang dirender H-COND.
pub const STRUCT_TYPES: &[&str] = &[
    "tab", "tuple", "separator", "slot", "cond", "dynamic", "static", "opt",
    "union", "deck", "graph", "graphbox", "statusbar", "toolbar",
    "contextmenu", "panes", "request", "views", "model", "status", "group",
    "object", "not", "multituple", "label", "about", "enable", "comment",
    "active", "doit", "buttonsep", "autoset", "invalid", "preset",
    "filter", "lookup", "concat", "pair", "enumfilter", "table", "gridcell",
    "enmbools", "tristate", "columnalias", "tag", "alias",
];

#[derive(Debug, Default)]
pub struct CondState {
    pub tabs: HashMap<String, usize>,
    pub unions: HashMap<String, usize>,
    pub decks: HashMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CondAction {
    /// contextmenu/toolbar: buka menu/tab lain.
    OpenMenu { group: String, name: String, tab: String },
    /// Tombol doit di dalam form.
    Doit(String),
    Status(String),
}

pub struct RenderCtx<'a> {
    pub values: &'a mut HashMap<String, String>,
    pub states: &'a mut HashMap<String, FieldState>,
    pub caps: &'a DeviceCaps,
    /// Awalan kunci nilai, mis. "JudulForm:" agar id antar form beda.
    pub key_prefix: String,
    /// Nilai kanonik per nama field (untuk cond/slot/deck).
    pub name_values: HashMap<String, String>,
    pub read_only: bool,
    /// Nama cond `makero`: pred salah = tampil read-only, bukan sembunyi.
    pub makero_conds: HashSet<String>,
    /// Target node `alias` per nama (Batch 16, dari
    /// `collect_alias_targets` atas node form utuh).
    pub aliases: HashMap<String, Jg>,
    pub action: &'a mut Option<CondAction>,
}

fn ty(node: &Jg) -> &str {
    node.get("type").and_then(|t| t.as_str()).unwrap_or("")
}
fn name(node: &Jg) -> &str {
    node.get("name").and_then(|t| t.as_str()).unwrap_or("")
}
fn children<'a>(node: &'a Jg, key: &str) -> &'a [Jg] {
    node.get(key).and_then(|c| c.as_array()).unwrap_or(&[])
}

/// Target node `alias {name}` di satu form (Batch 16): field
/// ber-id pertama yang namanya sama dengan alias-nya (Passthrough
/// bool b3f1 Mangle, dirujuk 9 pane deck lain). Alias ber-`open`
/// (form Terminal) bukan rujukan field dan dilewati. Hanya nama
/// yang benar-benar dialias yang dikumpulkan, jadi form tanpa
/// alias menghasilkan peta kosong.
pub fn collect_alias_targets(root: &Jg) -> HashMap<String, Jg> {
    fn walk(node: &Jg, f: &mut impl FnMut(&Jg)) {
        match node {
            Jg::Array(items) => items.iter().for_each(|i| walk(i, f)),
            Jg::Object(pairs) => {
                f(node);
                pairs.iter().for_each(|(_, v)| walk(v, f));
            }
            _ => {}
        }
    }
    let mut wanted: HashSet<String> = HashSet::new();
    walk(root, &mut |node| {
        if ty(node) == "alias"
            && node.get("open").is_none()
            && !name(node).is_empty()
        {
            wanted.insert(name(node).to_string());
        }
    });
    let mut out: HashMap<String, Jg> = HashMap::new();
    if wanted.is_empty() {
        return out;
    }
    walk(root, &mut |node| {
        if ty(node) != "alias"
            && wanted.contains(name(node))
            && desc::node_id(node).is_some()
        {
            out.entry(name(node).to_string())
                .or_insert_with(|| node.clone());
        }
    });
    out
}

/// Evaluasi pred nilai (cond/slot/dynamic) atas nilai saat ini.
/// `current` = nilai field/slot yang sedang diuji.
pub fn eval_value_pred(
    pred: &Jg,
    name_values: &HashMap<String, String>,
    caps: &DeviceCaps,
    current: Option<&str>,
) -> bool {
    match ty(pred) {
        "not" => match pred.get("pred") {
            Some(inner) => !eval_value_pred(inner, name_values, caps, current),
            None => true,
        },
        "or" => match pred.get("pred").and_then(|c| c.as_array()) {
            Some(items) => items
                .iter()
                .any(|i| eval_value_pred(i, name_values, caps, current)),
            None => true,
        },
        "and" => match pred.get("c").and_then(|c| c.as_array()) {
            Some(items) => items
                .iter()
                .all(|i| eval_value_pred(i, name_values, caps, current)),
            None => true,
        },
        "slot" => {
            let slot = pred.get("slot").and_then(|s| s.as_str()).unwrap_or("");
            match (name_values.get(slot), pred.get("pred")) {
                (Some(v), Some(inner)) => {
                    eval_value_pred(inner, name_values, caps, Some(v.as_str()))
                }
                // Slot belum diketahui: tampil, jangan sembunyikan diam-diam.
                _ => true,
            }
        }
        "number" => {
            let Some(cur) = current.and_then(|c| c.parse::<i128>().ok()) else {
                return true;
            };
            match pred.get("value") {
                Some(Jg::Array(vals)) => vals
                    .iter()
                    .any(|v| matches!(v, Jg::Num(n) if *n as i128 == cur)),
                Some(Jg::Num(n)) => *n as i128 == cur,
                _ => true,
            }
        }
        "bool" => {
            let Some(cur) = current else { return true };
            let want = matches!(pred.get("value"), Some(Jg::Num(n)) if *n != 0.0);
            (cur == "yes" || cur == "1" || cur == "true") == want
        }
        "string" => {
            let Some(cur) = current else { return true };
            match pred.get("value") {
                Some(Jg::Str(s)) => cur == s,
                Some(Jg::Array(vals)) => vals.iter().any(|v| v.as_str() == Some(cur)),
                _ => true,
            }
        }
        "bitmap" => {
            let Some(cur) = current.and_then(|c| c.parse::<i128>().ok()) else {
                return true;
            };
            let mask = match pred.get("mask") {
                Some(Jg::Num(n)) => *n as i128,
                _ => 0,
            };
            let value = match pred.get("value") {
                Some(Jg::Num(n)) => *n as i128,
                _ => 0,
            };
            cur & mask == value
        }
        "numarrayany" => {
            let Some(cur) = current else { return true };
            cur.split(',').any(|item| {
                eval_value_pred(
                    &Jg::Object(vec![
                        ("type".into(), Jg::Str("number".into())),
                        (
                            "value".into(),
                            pred.get("value").cloned().unwrap_or(Jg::Null),
                        ),
                    ]),
                    name_values,
                    caps,
                    Some(item.trim()),
                )
            })
        }
        // Pred capability perangkat (syscap/arch/board/...) via H-DESC.
        _ => {
            let mut warnings = Vec::new();
            desc::eval_pred(pred, caps, &mut warnings)
        }
    }
}

/// Satu definisi cond -> bool. c[] berisi {on, pred} / {pred}.
pub fn eval_cond(
    node: &Jg,
    name_values: &HashMap<String, String>,
    caps: &DeviceCaps,
) -> bool {
    let items = children(node, "c");
    if items.is_empty() {
        return true;
    }
    let oron = matches!(node.get("oron"), Some(Jg::Num(n)) if *n != 0.0);
    let results: Vec<bool> = items
        .iter()
        .map(|item| {
            let on = item.get("on").and_then(|o| o.as_str());
            let current = on.and_then(|o| name_values.get(o)).map(|s| s.as_str());
            // Field penentu belum ada nilainya: tampil.
            if on.is_some() && current.is_none() && item.get("pred").is_some() {
                // Kecuali pred capability murni (syscap dsb tanpa slot).
                let pred_ty = item.get("pred").map(ty).unwrap_or("");
                if matches!(pred_ty, "number" | "bool" | "string" | "bitmap") {
                    return true;
                }
            }
            match item.get("pred") {
                Some(pred) => eval_value_pred(pred, name_values, caps, current),
                None => true,
            }
        })
        .collect();
    // hide/hidedynamicly/makero tidak membalik pred (lihat header).
    if oron {
        results.iter().any(|r| *r)
    } else {
        results.iter().all(|r| *r)
    }
}

/// Kumpulkan semua definisi cond di pohon form: nama -> tampil?
/// Definisi bernama sama digabung ATAU (Batch 9: LTE `roaming`);
/// `oron:'<nama>'` meng-ATAU-kan cond ini dengan cond bernama itu.
pub fn collect_conds(
    node: &Jg,
    name_values: &HashMap<String, String>,
    caps: &DeviceCaps,
) -> HashMap<String, bool> {
    let mut out: HashMap<String, bool> = HashMap::new();
    let mut oron: Vec<(String, String)> = Vec::new();
    fn walk(
        node: &Jg,
        name_values: &HashMap<String, String>,
        caps: &DeviceCaps,
        out: &mut HashMap<String, bool>,
        oron: &mut Vec<(String, String)>,
        depth: usize,
    ) {
        if depth > 64 {
            return;
        }
        match node {
            Jg::Array(items) => items
                .iter()
                .for_each(|i| walk(i, name_values, caps, out, oron, depth + 1)),
            Jg::Object(pairs) => {
                if ty(node) == "cond" && !name(node).is_empty() {
                    let value = eval_cond(node, name_values, caps);
                    let entry = out.entry(name(node).to_string()).or_insert(false);
                    *entry = *entry || value;
                    if let Some(other) = node.get("oron").and_then(|o| o.as_str()) {
                        oron.push((name(node).to_string(), other.to_string()));
                    }
                }
                for (_, v) in pairs {
                    walk(v, name_values, caps, out, oron, depth + 1);
                }
            }
            _ => {}
        }
    }
    walk(node, name_values, caps, &mut out, &mut oron, 0);
    // oron bisa berantai; ulangi sampai stabil (siklus berhenti
    // karena nilai hanya bergerak false -> true).
    loop {
        let mut changed = false;
        for (cond_name, other) in &oron {
            if out.get(other).copied().unwrap_or(false)
                && !out.get(cond_name).copied().unwrap_or(false)
            {
                out.insert(cond_name.clone(), true);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    out
}

/// Kumpulkan nama cond `makero:1` di pohon form.
pub fn collect_makero_conds(node: &Jg) -> HashSet<String> {
    let mut out = HashSet::new();
    fn walk(node: &Jg, out: &mut HashSet<String>, depth: usize) {
        if depth > 64 {
            return;
        }
        match node {
            Jg::Array(items) => items.iter().for_each(|i| walk(i, out, depth + 1)),
            Jg::Object(pairs) => {
                if ty(node) == "cond"
                    && !name(node).is_empty()
                    && desc::node_flag(node, "makero")
                {
                    out.insert(name(node).to_string());
                }
                for (_, v) in pairs {
                    walk(v, out, depth + 1);
                }
            }
            _ => {}
        }
    }
    walk(node, &mut out, 0);
    out
}

/// Node ber-`on` tampil bila cond bernama itu benar; tanpa definisi
/// cond (flag status router seperti new/dyn) = tampil berlabel jujur
/// di pemanggil, bukan disembunyikan.
pub fn on_visible(node: &Jg, conds: &HashMap<String, bool>) -> bool {
    match node.get("on").and_then(|o| o.as_str()) {
        Some(on) => conds.get(on).copied().unwrap_or(true),
        None => true,
    }
}

/// Pecah anak form per node `tab` (wizard setup + tab form kompleks).
/// Tanpa tab: satu langkah "Umum".
pub fn split_tabs(nodes: &[Jg]) -> Vec<(String, Vec<Jg>)> {
    let mut steps: Vec<(String, Vec<Jg>)> = Vec::new();
    for node in nodes {
        if ty(node) == "tab" {
            steps.push((name(node).to_string(), Vec::new()));
        } else {
            if steps.is_empty() {
                steps.push(("Umum".to_string(), Vec::new()));
            }
            steps.last_mut().unwrap().1.push(node.clone());
        }
    }
    if steps.is_empty() {
        steps.push(("Umum".to_string(), Vec::new()));
    }
    steps
}

/// Seperti `split_tabs`, tapi langkah yang tab-nya ber-`on` cond
/// salah dibuang (tab PoE/SFP/PON Ethernet hanya tampil bila mampu).
/// Tab makero tetap tampil (isinya read-only, bukan sembunyi).
pub fn split_tabs_visible(
    nodes: &[Jg],
    conds: &HashMap<String, bool>,
    makero_conds: &HashSet<String>,
) -> Vec<(String, Vec<Jg>)> {
    let mut steps: Vec<(String, Vec<Jg>)> = Vec::new();
    let mut current_visible = true;
    for node in nodes {
        if ty(node) == "tab" {
            current_visible = match node.get("on").and_then(|o| o.as_str()) {
                Some(on) => {
                    conds.get(on).copied().unwrap_or(true) || makero_conds.contains(on)
                }
                None => true,
            };
            if current_visible {
                steps.push((name(node).to_string(), Vec::new()));
            }
        } else if current_visible {
            if steps.is_empty() {
                steps.push(("Umum".to_string(), Vec::new()));
            }
            steps.last_mut().unwrap().1.push(node.clone());
        }
    }
    if steps.is_empty() {
        steps.push(("Umum".to_string(), Vec::new()));
    }
    steps
}

/// Indeks pane deck aktif: vals cocok nilai selon, atau on-cond benar,
/// selain itu pilihan manual/pane pertama.
pub fn deck_active(
    node: &Jg,
    name_values: &HashMap<String, String>,
    conds: &HashMap<String, bool>,
    manual: usize,
) -> usize {
    let panes = children(node, "panes");
    if panes.is_empty() {
        return 0;
    }
    let selon = node.get("selon").and_then(|s| s.as_str());
    if let Some(sel) = selon.and_then(|s| name_values.get(s)) {
        if let Ok(sel_num) = sel.parse::<i128>() {
            for (i, pane) in panes.iter().enumerate() {
                if let Some(vals) = pane.get("vals").and_then(|v| v.as_array()) {
                    if vals.iter().any(|v| matches!(v, Jg::Num(n) if *n as i128 == sel_num)) {
                        return i;
                    }
                }
            }
        }
    }
    for (i, pane) in panes.iter().enumerate() {
        if let Some(on) = pane.get("on").and_then(|o| o.as_str()) {
            if conds.get(on).copied() == Some(true) {
                return i;
            }
        }
    }
    manual.min(panes.len() - 1)
}

fn field_row(ui: &mut egui::Ui, ctx: &mut RenderCtx, node: &Jg, path: &str) {
    // opt ber-id sendiri = bool pengaktif; opt tanpa id = wrapper
    // satu field anak (id ada di anak).
    let (id, spec) = if ty(node) == "opt"
        && desc::node_id(node).is_some()
    {
        let mut spec = field::FieldSpec::simple("bool");
        spec.def = match node.get("def") {
            Some(Jg::Num(n)) if *n != 0.0 => Some("yes".into()),
            Some(Jg::Num(_)) => Some("no".into()),
            _ => None,
        };
        (desc::node_id(node).unwrap_or_default(), spec)
    } else if ty(node) == "opt" {
        let child_id = children(node, "c")
            .iter()
            .find_map(desc::node_id)
            .unwrap_or_default();
        (child_id, field::spec_from_node(node, false))
    } else {
        // Batch 19: id bisa numerik (toggle umode id:1001 PPP
        // Client) — desc::node_id menormalkannya, widget toggle
        // Simple/Advanced Mode tetap dirender.
        (
            desc::node_id(node).unwrap_or_default(),
            field::spec_from_node(node, false),
        )
    };
    if id.is_empty() {
        return;
    }
    let ro = ctx.read_only || matches!(node.get("ro"), Some(Jg::Num(n)) if *n != 0.0);
    let key = format!("{}{}", ctx.key_prefix, id);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(190.0, 20.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(if !name(node).is_empty() {
                        name(node)
                    } else if ty(node) == "not" {
                        "!"
                    } else {
                        &id
                    })
                    .truncate(),
                );
            },
        );
        let canon = ctx
            .values
            .entry(key.clone())
            .or_insert_with(|| spec.default_canonical());
        let state = ctx.states.entry(key.clone()).or_default();
        field::field_widget(ui, &format!("{path}:{key}"), &spec, canon, state, ro, 300.0);
        // Batch 10: inversi matcher ditandai "!" seperti referensi,
        // bukan nama field yang sama dengan grupnya.
        if ty(node) == "not" {
            ui.weak("(!)");
        }
    });
}

fn draw_mock_graph(ui: &mut egui::Ui, title: &str, curves: &[String]) {
    ui.label(egui::RichText::new(format!("{title} (grafik data mock)")).strong());
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(280.0), 110.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, ui.visuals().extreme_bg_color);
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
    );
    let colors = [
        egui::Color32::from_rgb(22, 163, 74),
        egui::Color32::from_rgb(37, 99, 235),
        egui::Color32::from_rgb(220, 38, 38),
    ];
    for (ci, curve) in curves.iter().enumerate() {
        let pts: Vec<egui::Pos2> = (0..60)
            .map(|i| {
                let v = 0.45
                    + 0.3 * ((i as f32) / (7.0 + ci as f32 * 3.0)).sin().abs()
                    + 0.05 * ((i + ci * 3) % 5) as f32;
                egui::pos2(
                    rect.left() + rect.width() * i as f32 / 59.0,
                    rect.bottom() - rect.height() * v.clamp(0.0, 1.0),
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            pts,
            egui::Stroke::new(2.0_f32, colors[ci % colors.len()]),
        ));
        ui.colored_label(colors[ci % colors.len()], format!("■ {curve}"));
    }
}

/// Render daftar node anak (satu level form/pane/grup).
pub fn render_children(
    ui: &mut egui::Ui,
    ctx: &mut RenderCtx,
    state: &mut CondState,
    nodes: &[Jg],
    conds: &HashMap<String, bool>,
    path: &str,
) {
    for (i, node) in nodes.iter().enumerate() {
        render_node(ui, ctx, state, node, conds, &format!("{path}/{i}"));
    }
}

/// Render satu node descriptor apa pun secara generik.
pub fn render_node(
    ui: &mut egui::Ui,
    ctx: &mut RenderCtx,
    state: &mut CondState,
    node: &Jg,
    conds: &HashMap<String, bool>,
    path: &str,
) {
    // Cond makero salah: tetap tampil, tapi read-only selama render
    // node ini (mis. L2 MTU Ethernet tanpa caps bit-nya).
    let makero_ro = match node.get("on").and_then(|o| o.as_str()) {
        Some(on) if ctx.makero_conds.contains(on) => {
            !conds.get(on).copied().unwrap_or(true)
        }
        _ => false,
    };
    if !on_visible(node, conds) && !makero_ro {
        return;
    }
    let was_ro = ctx.read_only;
    if makero_ro {
        ctx.read_only = true;
    }
    render_node_inner(ui, ctx, state, node, conds, path);
    ctx.read_only = was_ro;
}

fn render_node_inner(
    ui: &mut egui::Ui,
    ctx: &mut RenderCtx,
    state: &mut CondState,
    node: &Jg,
    conds: &HashMap<String, bool>,
    path: &str,
) {
    let mut warnings = Vec::new();
    if !desc::visible(node, ctx.caps, &mut warnings) {
        return;
    }
    match ty(node) {
        "cond" => {} // definisi saja, sudah dievaluasi collect_conds
        "alias" => {
            // Batch 16: rujukan field bernama sama di form ini —
            // render field targetnya (nilai wire yang sama persis,
            // kunci nilai id target), bukan baris kosong.
            match ctx.aliases.get(name(node)).cloned() {
                Some(target) => field_row(ui, ctx, &target, path),
                None => {
                    ui.weak(format!("(alias {} — target tidak ditemukan)", name(node)));
                }
            }
        }
        "tab" => {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(name(node)).strong().size(14.0));
            ui.separator();
        }
        "separator" | "buttonsep" => {
            ui.separator();
        }
        "label" | "about" => {
            ui.label(name(node));
        }
        "enable" | "comment" | "active" => {
            ui.weak(format!("[{}]", ty(node)));
        }
        "tuple" | "multituple" => {
            let sep = node.get("sep").and_then(|s| s.as_str()).unwrap_or("");
            ui.horizontal(|ui| {
                if !name(node).is_empty() {
                    ui.label(egui::RichText::new(name(node)).strong());
                }
                for (i, child) in children(node, "c").iter().enumerate() {
                    if i > 0 && !sep.is_empty() {
                        ui.label(sep);
                    }
                    render_node(ui, ctx, state, child, conds, &format!("{path}/t{i}"));
                }
            });
        }
        "group" | "object" | "not" | "autoset" => {
            // Batch 10: group/not ber-id adalah bool wire (pengaktif
            // grup matcher / inversi "!" Bridge Filters) — checkbox-nya
            // wajib dirender dan bisa diubah, bukan hanya judul lipat;
            // anaknya field nilai tetap dirender di bawahnya.
            if matches!(ty(node), "group" | "not")
                && desc::node_id(node).is_some()
            {
                field_row(ui, ctx, node, path);
                render_children(ui, ctx, state, children(node, "c"), conds, path);
            } else {
                let title = if name(node).is_empty() {
                    ty(node).to_string()
                } else {
                    name(node).to_string()
                };
                egui::CollapsingHeader::new(title)
                    .id_salt(format!("grp{path}"))
                    .default_open(true)
                    .show(ui, |ui| {
                        render_children(ui, ctx, state, children(node, "c"), conds, path);
                    });
            }
        }
        "slot" => {
            let pred_ok = match node.get("pred") {
                Some(pred) => {
                    eval_value_pred(pred, &ctx.name_values, ctx.caps, None)
                }
                None => true,
            };
            if pred_ok {
                render_children(ui, ctx, state, children(node, "c"), conds, path);
            }
        }
        "dynamic" => {
            let path_desc = match node.get("path") {
                Some(Jg::Array(a)) => a
                    .iter()
                    .map(|v| match v {
                        Jg::Num(n) => format!("{}", *n as i64),
                        _ => "?".into(),
                    })
                    .collect::<Vec<_>>()
                    .join(","),
                _ => String::new(),
            };
            ui.weak(format!(
                "(pilihan dinamis dari router path [{path_desc}] — mock sampai login nyata)"
            ));
        }
        "static" | "pair" | "enumfilter" => {
            ui.weak("(pilihan statis descriptor)");
        }
        "lookup" => {
            ui.weak(format!(
                "(lookup {} dari router — mock)",
                node.get("src").and_then(|s| s.as_str()).unwrap_or("")
            ));
        }
        "concat" => {
            ui.weak("(gabungan nilai descriptor)");
        }
        "union" => {
            let variants = children(node, "c");
            if variants.is_empty() {
                return;
            }
            let key = format!("union{path}");
            let sel = state.unions.entry(key.clone()).or_insert(0);
            *sel = (*sel).min(variants.len() - 1);
            ui.horizontal(|ui| {
                if !name(node).is_empty() {
                    ui.label(egui::RichText::new(name(node)).strong());
                }
                for (i, v) in variants.iter().enumerate() {
                    let label = if name(v).is_empty() { ty(v) } else { name(v) };
                    if ui.selectable_label(*sel == i, label).clicked() {
                        *sel = i;
                    }
                }
            });
            let chosen = variants[*sel].clone();
            // Batch 8: ro:1 pada union (FDB Remote Ip) merambat ke
            // field varian terpilih; pemilih varian tetap bisa diklik
            // untuk melihat nilai, isinya yang read-only.
            let was_ro = ctx.read_only;
            if desc::node_flag(node, "ro") {
                ctx.read_only = true;
            }
            render_node(ui, ctx, state, &chosen, conds, &format!("{path}/u"));
            ctx.read_only = was_ro;
        }
        "deck" => {
            let panes = children(node, "panes");
            if panes.is_empty() {
                return;
            }
            let key = format!("deck{path}");
            let manual = state.decks.get(&key).copied().unwrap_or(0);
            let active = deck_active(node, &ctx.name_values, conds, manual);
            if panes.len() > 1 {
                ui.horizontal(|ui| {
                    ui.weak("Pane:");
                    for (i, pane) in panes.iter().enumerate() {
                        let label = pane
                            .get("on")
                            .and_then(|o| o.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("pane {}", i + 1));
                        if ui.selectable_label(active == i, label).clicked() {
                            state.decks.insert(key.clone(), i);
                        }
                    }
                });
            }
            let pane = panes[active].clone();
            render_children(ui, ctx, state, children(&pane, "c"), conds, path);
        }
        "graph" => {
            let curves: Vec<String> = children(node, "curves")
                .iter()
                .map(|c| {
                    c.get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or("kurva")
                        .to_string()
                })
                .collect();
            draw_mock_graph(
                ui,
                if name(node).is_empty() { "Grafik" } else { name(node) },
                &curves,
            );
            // model: field sumber grafik tetap dirender.
            if let Some(model) = node.get("model") {
                if let Some(arr) = model.as_array() {
                    render_children(ui, ctx, state, arr, conds, path);
                }
            }
        }
        "graphbox" => {
            for g in children(node, "graphs") {
                render_node(ui, ctx, state, g, conds, path);
            }
        }
        "statusbar" => {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.weak("Status:");
                    let was_ro = ctx.read_only;
                    ctx.read_only = true;
                    render_children(ui, ctx, state, children(node, "c"), conds, path);
                    ctx.read_only = was_ro;
                });
            });
        }
        "toolbar" => {
            ui.horizontal_wrapped(|ui| {
                for child in children(node, "c") {
                    render_node(ui, ctx, state, child, conds, path);
                }
            });
        }
        "contextmenu" => {
            let label = if name(node).is_empty() { "…" } else { name(node) };
            if ui.button(label).clicked() {
                *ctx.action = Some(CondAction::OpenMenu {
                    group: node
                        .get("group")
                        .and_then(|g| g.as_str())
                        .unwrap_or("")
                        .to_string(),
                    name: node
                        .get("open")
                        .and_then(|o| o.as_str())
                        .unwrap_or(label)
                        .to_string(),
                    tab: node
                        .get("tab")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
        "doit" => {
            // Tombol aksi di dalam form (cmd descriptor).
            let label = if name(node).is_empty() { "Jalankan" } else { name(node) };
            if ui.button(label).clicked() {
                *ctx.action = Some(CondAction::Doit(label.to_string()));
            }
            render_children(ui, ctx, state, children(node, "c"), conds, path);
        }
        "opt" => {
            if desc::node_id(node).is_some() {
                // opt ber-id (EoIP IPsec Secret/Keepalive): bool
                // pengaktif + anak field nilai dirender terpisah.
                field_row(ui, ctx, node, path);
                render_children(ui, ctx, state, children(node, "c"), conds, path);
            } else {
                field_row(ui, ctx, node, path);
            }
        }
        _ => {
            if desc::node_id(node).is_some() && !ty(node).is_empty() {
                field_row(ui, ctx, node, path);
            }
            // Kontainer generik + tipe masa depan: isi tetap dirender.
            for key in ["c", "panes", "request", "views", "model", "status", "graphs"] {
                let kids = children(node, key);
                if !kids.is_empty() && ty(node) != "opt" {
                    // Field berkomposisi (multi/group/dll) anaknya adalah
                    // spec elemen, bukan baris form terpisah.
                    if field::is_core(ty(node)) || field::is_advanced(ty(node)) {
                        continue;
                    }
                    render_children(ui, ctx, state, kids, conds, path);
                }
            }
            if ty(node).is_empty() {
                if let Some(arr) = node.as_array() {
                    render_children(ui, ctx, state, arr, conds, path);
                }
            }
        }
    }
}

/// Render form bertab: tab descriptor menjadi tab UI yang bisa dipilih.
pub fn render_tabbed(
    ui: &mut egui::Ui,
    ctx: &mut RenderCtx,
    state: &mut CondState,
    nodes: &[Jg],
    conds: &HashMap<String, bool>,
    path: &str,
) {
    let steps = split_tabs_visible(nodes, conds, &ctx.makero_conds);
    if steps.len() <= 1 {
        render_children(ui, ctx, state, nodes, conds, path);
        return;
    }
    let key = format!("tabs{path}");
    let sel = state.tabs.entry(key).or_insert(0);
    *sel = (*sel).min(steps.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (i, (title, _)) in steps.iter().enumerate() {
            if ui
                .selectable_label(*sel == i, if title.is_empty() { "Umum" } else { title })
                .clicked()
            {
                *sel = i;
            }
        }
    });
    ui.separator();
    let current = steps[*sel].1.clone();
    render_children(ui, ctx, state, &current, conds, path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smi_winbox_poc::jg::parse_jg;

    fn nv(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn cond_show_hide_dari_nilai_field() {
        // Bentuk nyata SMS doit: port tampil bila Modem Type=0.
        let form = parse_jg(
            "[{name:'Modem Type',type:'enm',id:'b10'},{name:'port',type:'cond',hidedynamicly:1,c:[{on:'Modem Type',pred:{type:'number',value:[0]}}]},{name:'iface',type:'cond',hidedynamicly:1,c:[{on:'Modem Type',pred:{type:'number',value:[1]}}]},{name:'Port',type:'enm',id:'u4',on:'port'},{name:'Interface',type:'enm',id:'u5',on:'iface'}]",
        )
        .unwrap();
        let conds = collect_conds(&form, &nv(&[("Modem Type", "0")]), &DeviceCaps::default());
        assert_eq!(conds.get("port"), Some(&true));
        assert_eq!(conds.get("iface"), Some(&false));
        let conds = collect_conds(&form, &nv(&[("Modem Type", "1")]), &DeviceCaps::default());
        assert_eq!(conds.get("port"), Some(&false));
        assert_eq!(conds.get("iface"), Some(&true));
        // Nilai belum diketahui: tampil semua.
        let conds = collect_conds(&form, &nv(&[]), &DeviceCaps::default());
        assert_eq!(conds.get("port"), Some(&true));
        // Batch 7: hide:1 TIDAK membalik — pred adalah syarat tampil
        // (bukti dyn/stat, newfileman/oldfileman, Ethernet poe/sfp).
        let node = parse_jg("{name:'optionpckg',type:'cond',hide:1,c:[{pred:{type:'syscap',value:18}}]}").unwrap();
        let mut caps = DeviceCaps::default();
        caps.syscaps.insert(18);
        assert!(eval_cond(&node, &nv(&[]), &caps));
        caps.syscaps.clear();
        caps.syscaps.insert(58);
        assert!(!eval_cond(&node, &nv(&[]), &caps));
        // Pasangan dyn/stat: tepat satu yang tampil per nilai.
        let form = parse_jg(
            "[{name:'stat',type:'cond',hide:1,c:[{on:'dynamic',pred:{type:'bool',value:0}}]},{name:'dyn',type:'cond',hide:1,c:[{on:'dynamic',pred:{type:'bool',value:1}}]}]",
        )
        .unwrap();
        let conds = collect_conds(&form, &nv(&[("dynamic", "yes")]), &DeviceCaps::default());
        assert_eq!(conds.get("dyn"), Some(&true));
        assert_eq!(conds.get("stat"), Some(&false));
        // makero terkumpul terpisah dari cond hide biasa.
        let form = parse_jg(
            "[{name:'l2mtu',type:'cond',makero:1,c:[{on:'caps',pred:{type:'bitmap',mask:131072,value:131072}}]},{name:'poe',type:'cond',hide:1,c:[{on:'caps',pred:{type:'bitmap',mask:524288,value:524288}}]}]",
        )
        .unwrap();
        let makero = collect_makero_conds(&form);
        assert!(makero.contains("l2mtu"));
        assert!(!makero.contains("poe"));
    }

    #[test]
    fn slot_bitmap_number_bool_string() {
        let caps = DeviceCaps::default();
        let pred = parse_jg("{type:'slot',slot:'caps',pred:{type:'bitmap',mask:2,value:2}}").unwrap();
        assert!(eval_value_pred(&pred, &nv(&[("caps", "3")]), &caps, None));
        assert!(!eval_value_pred(&pred, &nv(&[("caps", "1")]), &caps, None));
        assert!(eval_value_pred(&pred, &nv(&[]), &caps, None)); // belum tahu = tampil
        let pred = parse_jg("{type:'not',pred:{type:'slot',slot:'mounted',pred:{type:'bool',value:1}}}").unwrap();
        assert!(eval_value_pred(&pred, &nv(&[("mounted", "no")]), &caps, None));
        assert!(!eval_value_pred(&pred, &nv(&[("mounted", "yes")]), &caps, None));
        let pred = parse_jg("{type:'or',pred:[{type:'slot',slot:'FS',pred:{type:'number',value:[1]}},{type:'slot',slot:'FS',pred:{type:'number',value:[15]}}]}").unwrap();
        assert!(eval_value_pred(&pred, &nv(&[("FS", "15")]), &caps, None));
        assert!(!eval_value_pred(&pred, &nv(&[("FS", "2")]), &caps, None));
    }

    #[test]
    fn split_tabs_wizard_setup() {
        // Bentuk nyata DHCP Setup: tab = langkah wizard.
        let nodes = parse_jg(
            "[{name:'Pilih interface',type:'tab'},{name:'Interface',type:'enm',id:'ub'},{name:'Pilih jaringan',type:'tab'},{name:'Address Space',type:'network',id:'u15'},{name:'Gateway',type:'ipaddr',id:'u1f'}]",
        )
        .unwrap();
        let steps = split_tabs(nodes.as_array().unwrap());
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].0, "Pilih interface");
        assert_eq!(steps[0].1.len(), 1);
        assert_eq!(steps[1].1.len(), 2);
        // Tanpa tab: satu langkah.
        let nodes = parse_jg("[{name:'A',type:'string',id:'s1'}]").unwrap();
        assert_eq!(split_tabs(nodes.as_array().unwrap()).len(), 1);
    }

    #[test]
    fn deck_memilih_pane() {
        let deck = parse_jg(
            "{type:'deck',selon:'mode',panes:[{vals:[0],c:[{name:'A',type:'string',id:'s1'}]},{vals:[1],c:[{name:'B',type:'string',id:'s2'}]}]}",
        )
        .unwrap();
        assert_eq!(deck_active(&deck, &nv(&[("mode", "1")]), &HashMap::new(), 0), 1);
        assert_eq!(deck_active(&deck, &nv(&[("mode", "0")]), &HashMap::new(), 1), 0);
        let deck2 = parse_jg(
            "{type:'deck',panes:[{on:'oldfileman',c:[]},{on:'newfileman',c:[]}]}",
        )
        .unwrap();
        let conds: HashMap<String, bool> =
            [("newfileman".to_string(), true)].into_iter().collect();
        assert_eq!(deck_active(&deck2, &nv(&[]), &conds, 0), 1);
    }

    #[test]
    fn render_semua_node_struktural_tidak_panic() {
        // Satu pohon berisi semua tipe H-COND + tipe masa depan.
        let tree = parse_jg(
            "[{name:'Umum',type:'tab'},{name:'Host',type:'tuple',sep:':',c:[{name:'Nama',type:'string',id:'s1'},{name:'Addr',type:'addr',id:'m1',allow:'46'}]},{type:'separator'},{name:'Grup',type:'group',c:[{name:'Aktif',type:'bool',id:'b1'}]},{name:'Src',type:'union',single:1,c:[{type:'ipaddr',id:'u1'},{type:'ip6addr',id:'aa'}]},{type:'deck',panes:[{on:'a',c:[{name:'A',type:'string',id:'s2'}]},{on:'b',c:[{name:'B',type:'string',id:'s3'}]}]},{type:'graphbox',graphs:[{name:'CPU',type:'graph',curves:[{name:'CPU Usage',value:'CPU Usage'}]}]},{type:'statusbar',c:[{name:'Status',type:'enm',id:'u9',values:{type:'static',map:['stopped','bound']}}]},{type:'toolbar',c:[{name:'Reboot',type:'contextmenu',group:'System',open:'Reboot',tab:'Reboot'}]},{name:'optfield',type:'opt',c:[{type:'interval',id:'u12'}]},{type:'dynamic',path:[20,0]},{type:'static',map:['a']},{name:'Masa Depan',type:'hologram2099',c:[{name:'Q',type:'quantumfield',id:'q1'}]}]",
        )
        .unwrap();
        let caps = DeviceCaps::default();
        let conds = collect_conds(&tree, &nv(&[]), &caps);
        let mut values = HashMap::new();
        let mut states = HashMap::new();
        let mut action = None;
        let mut state = CondState::default();
        let egui_ctx = egui::Context::default();
        let _ = egui_ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut rctx = RenderCtx {
                    values: &mut values,
                    states: &mut states,
                    caps: &caps,
                    key_prefix: "uji:".into(),
                    name_values: nv(&[]),
                    read_only: false,
                    makero_conds: Default::default(),
                    aliases: Default::default(),
                    action: &mut action,
                };
                render_tabbed(ui, &mut rctx, &mut state, tree.as_array().unwrap(), &conds, "uji");
            });
        });
        // Field di dalam tuple/group/union/deck/opt terdaftar nilainya.
        assert!(values.contains_key("uji:s1"));
        assert!(values.contains_key("uji:b1"));
        assert!(values.contains_key("uji:u1"));
    }

    #[test]
    fn alias_merender_field_target_bernilai_sama() {
        // Bentuk nyata Mangle: Passthrough bool asli di satu pane
        // deck, alias-nya di pane lain — satu nilai wire b3f1.
        let tree = parse_jg(
            "[{type:'deck',selon:'Action',panes:[{vals:[30],c:[{name:'Passthrough',type:'bool',id:'b3f1',def:1}]},{vals:[31],c:[{name:'Passthrough',type:'alias'}]}]}]",
        )
        .unwrap();
        let aliases = collect_alias_targets(&tree);
        assert_eq!(aliases.len(), 1);
        assert_eq!(
            aliases["Passthrough"].get("id").and_then(|v| v.as_str()),
            Some("b3f1")
        );
        // Alias ber-open (form Terminal) bukan rujukan field.
        let term = parse_jg("{title:'Terminal',type:'alias',open:'Telnet'}").unwrap();
        assert!(collect_alias_targets(&term).is_empty());
        let caps = DeviceCaps::default();
        let conds = collect_conds(&tree, &nv(&[]), &caps);
        let mut values = HashMap::new();
        let mut states = HashMap::new();
        let mut action = None;
        let mut state = CondState::default();
        // Pane alias aktif (Action=31): field target tetap terdaftar.
        let egui_ctx = egui::Context::default();
        let _ = egui_ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut rctx = RenderCtx {
                    values: &mut values,
                    states: &mut states,
                    caps: &caps,
                    key_prefix: "Mangle:".into(),
                    name_values: nv(&[("Action", "31")]),
                    read_only: false,
                    makero_conds: Default::default(),
                    aliases: aliases.clone(),
                    action: &mut action,
                };
                render_tabbed(ui, &mut rctx, &mut state, tree.as_array().unwrap(), &conds, "uji");
            });
        });
        assert_eq!(values.get("Mangle:b3f1").map(String::as_str), Some("yes"));
    }

    #[test]
    fn conds_dari_descriptor_nyata_7252() {
        let dir = ["inventaris/jg/7.25.2", "../inventaris/jg/7.25.2"]
            .iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.is_dir());
        let Some(dir) = dir else { return };
        let caps = DeviceCaps::default();
        let mut total_conds = 0usize;
        let mut struct_seen = std::collections::BTreeSet::new();
        fn walk(node: &Jg, seen: &mut std::collections::BTreeSet<String>) {
            match node {
                Jg::Array(a) => a.iter().for_each(|i| walk(i, seen)),
                Jg::Object(pairs) => {
                    let t = ty(node);
                    if STRUCT_TYPES.contains(&t) {
                        seen.insert(t.to_string());
                    }
                    for (_, v) in pairs {
                        walk(v, seen);
                    }
                }
                _ => {}
            }
        }
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            if e.path().extension().map(|x| x == "jg").unwrap_or(false) {
                let text = std::fs::read_to_string(e.path()).unwrap();
                let root = parse_jg(&text).unwrap();
                total_conds += collect_conds(&root, &nv(&[]), &caps).len();
                walk(&root, &mut struct_seen);
                // split_tabs atas semua form tidak panic.
                if let Some(menus) = root.as_array() {
                    for menu in menus {
                        for form in children(menu, "c") {
                            let _ = split_tabs(children(form, "c"));
                        }
                    }
                }
            }
        }
        assert!(total_conds > 100, "cond nyata: {total_conds}");
        for t in ["tab", "tuple", "separator", "slot", "cond", "dynamic", "static",
                  "opt", "union", "deck", "graph", "graphbox", "statusbar",
                  "toolbar", "contextmenu"] {
            assert!(struct_seen.contains(t), "node {t} tidak ditemukan di descriptor nyata");
        }
    }
}
