//! H-DESC: loader descriptor + evaluasi pred + pohon menu (Batch 1).
//! Descriptor .jg dikirim router per versi RouterOS; menu/form/field
//! tidak di-hardcode. Pred menentukan menu/form tampil untuk board,
//! arsitektur, dan capability perangkat tertentu. Tipe pred asing
//! (RouterOS masa depan) dianggap tampil + dicatat peringatan —
//! degradasi anggun, tidak pernah crash/relog.

use smi_winbox_poc::jg::Jg;
use std::collections::BTreeSet;

/// Capability perangkat hasil handshake/login router.
/// Nilai kosong = belum diketahui; pred yang butuh nilai itu
/// dianggap tampil agar menu tidak hilang diam-diam.
#[derive(Debug, Clone)]
pub struct DeviceCaps {
    pub arch: String,
    pub board: String,
    pub syscaps: BTreeSet<i64>,
    pub addons: BTreeSet<String>,
    pub quickset_bits: Option<i64>,
    pub support_msgs_known: bool,
}

impl Default for DeviceCaps {
    fn default() -> Self {
        Self {
            arch: String::new(),
            board: String::new(),
            syscaps: BTreeSet::new(),
            addons: BTreeSet::new(),
            quickset_bits: None,
            // Belum diketahui = tampil, jangan sembunyikan menu diam-diam.
            support_msgs_known: true,
        }
    }
}

fn num(v: Option<&Jg>) -> Option<i64> {
    match v {
        Some(Jg::Num(n)) => Some(*n as i64),
        _ => None,
    }
}

/// Evaluasi satu node pred terhadap capability perangkat.
/// Bentuk terobservasi di descriptor 7.25.2: not, or, arch, board,
/// syscap, addon, quickset, supportmsgid, winbox, message, plus
/// pred nilai (slot/bitmap/number/bool/string/numarrayany) yang
/// dipakai filter nilai dinamis, bukan visibilitas menu.
pub fn eval_pred(pred: &Jg, caps: &DeviceCaps, warnings: &mut Vec<String>) -> bool {
    let ty = pred.get("type").and_then(|t| t.as_str()).unwrap_or("");
    match ty {
        "not" => match pred.get("pred") {
            Some(inner) => !eval_pred(inner, caps, warnings),
            None => true,
        },
        // Bentuk nyata: {type:'or',pred:[...]} (list di bawah pred).
        "or" => match pred.get("pred").and_then(|c| c.as_array()) {
            Some(items) => items.iter().any(|i| eval_pred(i, caps, warnings)),
            None => match pred.get("c").and_then(|c| c.as_array()) {
                Some(items) => items.iter().any(|i| eval_pred(i, caps, warnings)),
                None => true,
            },
        },
        "and" => match pred.get("c").and_then(|c| c.as_array()) {
            Some(items) => items.iter().all(|i| eval_pred(i, caps, warnings)),
            None => true,
        },
        "arch" => {
            let want = pred.get("value").and_then(|v| v.as_str()).unwrap_or("");
            caps.arch.is_empty() || caps.arch == want
        }
        "board" => {
            let want = pred.get("value").and_then(|v| v.as_str()).unwrap_or("");
            // re:1 = pola regex; tanpa mesin regex, cocokkan substring
            // pola sederhana. Board belum diketahui = tampil.
            caps.board.is_empty() || caps.board.contains(want)
        }
        "syscap" => match num(pred.get("value")) {
            Some(v) => caps.syscaps.is_empty() || caps.syscaps.contains(&v),
            None => true,
        },
        "addon" => {
            let want = pred.get("value").and_then(|v| v.as_str()).unwrap_or("");
            caps.addons.is_empty() || caps.addons.contains(want)
        }
        // Bentuk nyata: {type:'quickset',bit:1} bitmask mode Quick Set.
        "quickset" => match (caps.quickset_bits, num(pred.get("bit"))) {
            (Some(bits), Some(bit)) if bit >= 0 && bit < 63 => bits & (1i64 << bit) != 0,
            _ => true,
        },
        // Bentuk nyata tanpa value: router mendukung pesan support.
        "supportmsgid" => caps.support_msgs_known,
        "daughterboard" => {
            let want = pred.get("value").and_then(|v| v.as_str()).unwrap_or("");
            caps.board.is_empty() || caps.board.contains(want)
        }
        // Pred nilai dinamis & penanda client: bukan visibilitas menu.
        "slot" | "bitmap" | "number" | "bool" | "string" | "numarrayany" | "winbox"
        | "message" | "object" => true,
        "" => true,
        other => {
            warnings.push(format!("pred tipe asing '{other}' dianggap tampil"));
            true
        }
    }
}

/// Menu/form tampil bila tidak ada pred atau pred-nya lulus.
pub fn visible(node: &Jg, caps: &DeviceCaps, warnings: &mut Vec<String>) -> bool {
    match node.get("pred") {
        Some(p) => eval_pred(p, caps, warnings),
        None => true,
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DescCounts {
    pub menus: usize,
    pub forms: usize,
    pub fields: usize,
    pub groups: BTreeSet<String>,
}

fn count_fields(node: &Jg, is_form: bool) -> usize {
    let mut n = 0;
    if let Jg::Object(pairs) = node {
        if !is_form
            && node.get("id").is_some()
            && matches!(node.get("type"), Some(Jg::Str(_)))
        {
            n += 1;
        }
        for (_, v) in pairs {
            n += count_fields(v, false);
        }
    } else if let Jg::Array(items) = node {
        for i in items {
            n += count_fields(i, false);
        }
    }
    n
}

/// Hitung menu/form/field satu file descriptor, definisi sama dengan
/// inventaris paritas: menu = item tingkat atas, form = anak `c`
/// menu, field = turunan form ber-id+type.
pub fn count_descriptor(root: &Jg) -> DescCounts {
    let mut out = DescCounts::default();
    let Some(items) = root.as_array() else { return out };
    for item in items {
        if !matches!(item, Jg::Object(_)) {
            continue;
        }
        out.menus += 1;
        out.groups.insert(
            item.get("group")
                .and_then(|g| g.as_str())
                .unwrap_or("")
                .to_string(),
        );
        if let Some(children) = item.get("c").and_then(|c| c.as_array()) {
            for form in children {
                if matches!(form, Jg::Object(_)) {
                    out.forms += 1;
                    out.fields += count_fields(form, true);
                }
            }
        }
    }
    out
}

impl DescCounts {
    pub fn add(&mut self, other: DescCounts) {
        self.menus += other.menus;
        self.forms += other.forms;
        self.fields += other.fields;
        self.groups.extend(other.groups);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smi_winbox_poc::jg::parse_jg;

    fn caps() -> DeviceCaps {
        DeviceCaps {
            arch: "arm64".into(),
            board: "RB5009UG+S+".into(),
            syscaps: [18, 58].into_iter().collect(),
            ..Default::default()
        }
    }

    #[test]
    fn pred_arch_not_or() {
        let mut w = Vec::new();
        let p = parse_jg("{type:'not',pred:{type:'arch',value:'smips'}}").unwrap();
        assert!(eval_pred(&p, &caps(), &mut w));
        let p = parse_jg("{type:'arch',value:'smips'}").unwrap();
        assert!(!eval_pred(&p, &caps(), &mut w));
        let p = parse_jg("{type:'or',pred:[{type:'arch',value:'smips'},{type:'arch',value:'arm64'}]}")
            .unwrap();
        assert!(eval_pred(&p, &caps(), &mut w));
    }

    #[test]
    fn pred_syscap_board_unknown() {
        let mut w = Vec::new();
        assert!(eval_pred(&parse_jg("{type:'syscap',value:18}").unwrap(), &caps(), &mut w));
        assert!(!eval_pred(&parse_jg("{type:'syscap',value:112}").unwrap(), &caps(), &mut w));
        assert!(eval_pred(
            &parse_jg("{type:'board',re:0,value:'RB5009'}").unwrap(),
            &caps(),
            &mut w
        ));
        // Tipe masa depan: tampil + peringatan, bukan crash.
        assert!(eval_pred(&parse_jg("{type:'hologram2099',value:1}").unwrap(), &caps(), &mut w));
        assert_eq!(w.len(), 1);
        // Caps belum diketahui: menu tidak hilang diam-diam.
        assert!(eval_pred(
            &parse_jg("{type:'arch',value:'smips'}").unwrap(),
            &DeviceCaps::default(),
            &mut w
        ));
    }

    #[test]
    fn counts_match_inventory_7252() {
        // Descriptor nyata hanya ada di checkout dev; di tempat lain
        // test ini melewati diri secara jujur.
        let dir = ["inventaris/jg/7.25.2", "../inventaris/jg/7.25.2"]
            .iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.is_dir());
        let Some(dir) = dir else { return };
        let mut total = DescCounts::default();
        let mut files = 0;
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            if e.path().extension().map(|x| x == "jg").unwrap_or(false) {
                let text = std::fs::read_to_string(e.path()).unwrap();
                let root = parse_jg(&text).unwrap();
                total.add(count_descriptor(&root));
                files += 1;
            }
        }
        assert_eq!(files, 20);
        assert_eq!(total.menus, 187);
        assert_eq!(total.forms, 838);
        assert_eq!(total.fields, 13256);
    }
}
