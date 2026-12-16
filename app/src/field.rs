//! H-FIELD inti (Batch 5): widget + validasi + round-trip tipe field inti.
//!
//! Model nilai: satu string *kanonik* per field (nilai wire yang akan
//! dikirim/dibaca router). `display()` mengubah kanonik -> teks tampil,
//! `parse()` mengubah teks edit pengguna -> kanonik. Invarian round-trip:
//! `parse(display(c)) == c` untuk setiap kanonik valid, dibuktikan test
//! per tipe di bawah (tampil -> edit -> simpan -> baca balik identik).
//!
//! Atribut spec diambil dari descriptor .jg nyata (min/max/low/high,
//! scale, def, postfix, radix, opt, zeroinvalid, lines, mono, hint,
//! values.static.map, defenum defid/defname, numflag c) — nol hardcode
//! per menu.
//!
//! Batch 6 (H-FIELD lanjutan): 49 tipe sisanya dari 75 tipe field
//! inventaris 7.25.2 — keluarga big*/multi*, range, set, script, raw,
//! addr, clock, numbar, tags, toggle, version, dan struktural
//! group/object/not/buttonsep. Bersama 26 tipe inti Batch 5, seluruh
//! 75 tipe field punya widget + validasi + round-trip teruji. Tipe
//! masa depan di luar 75 tetap generik string (tidak crash).

use eframe::egui;
use smi_winbox_poc::jg::Jg;
use std::net::{Ipv4Addr, Ipv6Addr};

pub const CORE_TYPES: &[&str] = &[
    "number", "integer", "decimal", "fixedpoint", "string", "multilinestring",
    "bool", "flag", "numflag", "enm", "defenum", "opt", "ipaddr", "ip6addr",
    "network", "network6", "netmask", "macaddr", "interval", "age",
    "dateandtime", "secret", "password", "unit", "bitrate", "bytes",
];

/// 49 tipe lanjutan Batch 6. `defenum` di CORE_TYPES adalah bentuk
/// values, bukan tipe field ber-id, jadi 26 + 49 - 1 = 75 tipe field
/// inventaris 7.25.2 (dibuktikan test `semua_75_tipe_field_tercakup`).
pub const ADVANCED_TYPES: &[&str] = &[
    "addr", "as", "bigbitrate", "bigbytes", "bigdecimal", "bigfixedpoint",
    "biginterval", "bignumber", "bignumberrange", "bigunit", "buttonsep",
    "clockdate", "clocktime", "gridmultinumber", "group", "hyperlink",
    "integerrange", "ipaddrandport", "kbytes", "macnetwork", "message",
    "multi", "multibignumber", "multibits", "multiip6addr", "multiipaddr",
    "multimacnetwork", "multinetwork", "multinetwork6", "multinumber",
    "multinumberrange", "multiraw", "multistring", "multitristate",
    "multitristatearray", "not", "numbar", "numberrange", "numberrangelist",
    "numbertable", "object", "packet", "raw", "script", "set",
    "stringarray", "tags", "timezone", "toggle", "version",
];

pub fn is_advanced(ty: &str) -> bool {
    ADVANCED_TYPES.contains(&ty)
}

#[allow(dead_code)]
pub fn is_core(ty: &str) -> bool {
    CORE_TYPES.contains(&ty)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FieldSpec {
    pub ty: String,
    pub min: Option<i128>,
    pub max: Option<i128>,
    pub scale: i128, // 0/1 = tanpa skala; fixedpoint & interval berskala
    pub def: Option<String>,
    pub postfix: String,
    pub radix: u32, // 0/10 desimal, 16 hex (number)
    pub optional: bool,
    pub zero_invalid: bool,
    /// network `range:1` (Batch 12 IP Pool Addresses): elemen
    /// boleh rentang IPv4 a-b selain notasi network/prefix.
    pub range_pair: bool,
    pub lines: usize,
    pub mono: bool,
    pub hint: String,
    /// Pilihan statis: (nilai wire kanonik, label tampil).
    pub options: Vec<(String, String)>,
    /// Label khusus nilai tertentu (values.static.map pada tipe numerik,
    /// mis. interval 4294967295 -> "forever", age -> "never").
    pub specials: Vec<(String, String)>,
    /// defenum: (defid kanonik, defname tampil), mis. (4294967295, "none").
    pub def_option: Option<(String, String)>,
    /// Batch 18: pohon `values` enm/defenum memuat sumber
    /// `dynamic` (daftar dari router) di samping pilihan statis
    /// pair/defenum — nilai dinamis sah walau tidak ada di
    /// options statis (Parent Queue Tree global + antrean
    /// dinamis, Group Authority VRRP Batch 8).
    pub dynamic_values: bool,
    /// opt: tipe anak di dalam wrapper.
    pub inner: Option<Box<FieldSpec>>,
    /// Anak `c[]` descriptor (multi*/group/object/not/tuple/numbertable):
    /// spec elemen/isi, rekursif dari descriptor nyata.
    pub children: Vec<FieldSpec>,
    /// addr: kelas alamat yang diizinkan descriptor (mis. "46viD").
    pub allow: String,
    /// toggle: label mode dari descriptor.
    pub modes: Vec<String>,
    /// numbar/fixedpoint: offset tampil (nilai tampil = kanonik - offset).
    pub offset: i128,
    /// gridmultinumber: jumlah elemen maksimal (maxsize).
    pub max_size: usize,
    /// numbar: (level, label, warna hex) dari descriptor.
    pub colors: Vec<(i128, String, String)>,
}

fn jnum(node: &Jg, key: &str) -> Option<i128> {
    match node.get(key) {
        Some(Jg::Num(n)) => Some(*n as i128),
        _ => None,
    }
}
fn jstr(node: &Jg, key: &str) -> String {
    node.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}
fn jflag(node: &Jg, key: &str) -> bool {
    matches!(node.get(key), Some(Jg::Num(n)) if *n != 0.0)
}

/// Ekstrak spec dari node descriptor field. `in_opt` = node berada di
/// dalam wrapper `{type:'opt',c:[...]}`.
pub fn spec_from_node(node: &Jg, in_opt: bool) -> FieldSpec {
    let ty = jstr(node, "type");
    let mut spec = FieldSpec {
        ty: ty.clone(),
        min: jnum(node, "min").or_else(|| jnum(node, "low")),
        // Batch 15: `max:0` adalah sentinel tanpa batas, bukan batas
        // nol — Connection Bytes Firewall (numberrange unit:1) dan
        // multi container ber-max:0; batas nol harfiah menolak semua
        // nilai positif dan default-nya sendiri tidak valid.
        max: jnum(node, "max")
            .or_else(|| jnum(node, "high"))
            .filter(|v| *v != 0),
        scale: jnum(node, "scale").unwrap_or(0),
        def: match node.get("def") {
            Some(Jg::Num(n)) => Some(format!("{}", *n as i128)),
            Some(Jg::Str(s)) => Some(s.clone()),
            _ => None,
        },
        postfix: jstr(node, "postfix"),
        radix: jnum(node, "radix").unwrap_or(0) as u32,
        optional: in_opt || jflag(node, "opt"),
        zero_invalid: jflag(node, "zeroinvalid"),
        range_pair: jflag(node, "range"),
        lines: jnum(node, "lines").unwrap_or(0).max(0) as usize,
        mono: jflag(node, "mono"),
        hint: jstr(node, "hint"),
        ..Default::default()
    };
    // Batch 18: `integer` bertanda dengan min negatif terbungkus
    // 32-bit (Overhead Queue Types min 4294967232 = -64, max 256;
    // pola sama ambang sinyal/fan/PTP di descriptor) — tanpa
    // unwrap rentangnya mustahil (min > max) dan default-nya
    // sendiri tidak valid. Hanya bila min terbungkus: max/def
    // ikut di-unwrap, field integer lain (def sentinel i32::MIN
    // Dude) tidak disentuh. `number` unsigned tidak di-unwrap
    // (id OpenFlow min 4294967295 adalah sentinel unsigned).
    // Batch 34: pola sama integerrange Signal Strength -120.
    if matches!(ty.as_str(), "integer" | "integerrange") {
        let wrap = |v: i128| {
            if v > i32::MAX as i128 && v < (1i128 << 32) {
                v - (1i128 << 32)
            } else {
                v
            }
        };
        if spec.min.map(|m| wrap(m) != m).unwrap_or(false) {
            spec.min = spec.min.map(wrap);
            spec.max = spec.max.map(wrap);
            if let Some(d) = &spec.def {
                if let Ok(raw) = d.parse::<i128>() {
                    spec.def = Some(wrap(raw).to_string());
                }
            }
        }
    }
    // Batch 15: numberrange ber-deflow/defhigh (TCP MSS Firewall
    // 1460..65535, Packet Size 0..65535) default-nya pasangan itu,
    // bukan contoh generik 0..100. Nilai >i32::MAX adalah negatif
    // 32-bit terbungkus (integerrange sinyal -120 = 4294967176).
    if spec.def.is_none()
        && matches!(ty.as_str(), "numberrange" | "integerrange" | "bignumberrange")
    {
        if let (Some(lo), Some(hi)) = (jnum(node, "deflow"), jnum(node, "defhigh")) {
            let signed = |v: i128| {
                if v > i32::MAX as i128 && v < (1i128 << 32) {
                    v - (1i128 << 32)
                } else {
                    v
                }
            };
            spec.def = Some(format!("{}..{}", signed(lo), signed(hi)));
        }
    }
    // values: {type:'static',map:[...]} atau map:{k:'label'}; defenum
    // membungkus values dinamis di dalam values.values.
    let values = node.get("values");
    // Batch 18: sumber dinamis di mana pun di pohon values
    // (pair/defenum bersarang) berarti daftar pilihan utama
    // datang dari router; pilihan statis di sampingnya adalah
    // nilai khusus, bukan daftar tertutup.
    fn values_has_dynamic(node: &Jg, depth: usize) -> bool {
        if depth > 16 {
            return false;
        }
        match node {
            Jg::Array(items) => items.iter().any(|i| values_has_dynamic(i, depth + 1)),
            Jg::Object(pairs) => {
                node.get("type").and_then(|t| t.as_str()) == Some("dynamic")
                    || pairs.iter().any(|(_, v)| values_has_dynamic(v, depth + 1))
            }
            _ => false,
        }
    }
    if matches!(ty.as_str(), "enm" | "defenum") {
        if let Some(values) = values {
            spec.dynamic_values = values_has_dynamic(values, 0);
        }
    }
    // Batch 8: values:{type:'pair',c:[{dynamic},{static,map}]}
    // (VRRP Group Authority) — pilihan statis none/self ada di
    // anak static pair, bukan di values.map langsung.
    // Batch 18: pair bisa bersarang (Parent Queue Tree:
    // pair[pair[static global, dynamic interface], dynamic
    // antrean ber-pred]) — cari map rekursif di pohon pair.
    fn pair_map<'a>(node: &'a Jg, depth: usize) -> Option<&'a Jg> {
        if depth > 16 {
            return None;
        }
        if let Some(map) = node.get("map") {
            return Some(map);
        }
        node.get("c")
            .and_then(|c| c.as_array())
            .and_then(|items| items.iter().find_map(|item| pair_map(item, depth + 1)))
    }
    let map_node = values
        .and_then(|v| v.get("map"))
        .or_else(|| values.and_then(|v| v.get("values")).and_then(|v| v.get("map")))
        .or_else(|| {
            values
                .filter(|v| v.get("type").and_then(|t| t.as_str()) == Some("pair"))
                .and_then(|v| pair_map(v, 0))
        });
    if let Some(map) = map_node {
        let pairs: Vec<(String, String)> = match map {
            // Array: nilai wire = indeks.
            Jg::Array(a) => a
                .iter()
                .enumerate()
                .filter_map(|(i, x)| x.as_str().map(|s| (i.to_string(), s.to_string())))
                .collect(),
            // Objek: kunci = nilai wire, isi = label.
            Jg::Object(p) => p
                .iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect(),
            _ => Vec::new(),
        };
        if matches!(ty.as_str(), "enm" | "defenum" | "set" | "tristate" | "enmbools") {
            spec.options = pairs;
        } else if matches!(ty.as_str(), "string" | "multilinestring") {
            // Batch 15: values static pada string (Connection Type
            // Firewall ["ftp","pptp",...]) adalah daftar saran nama,
            // nilai kanoniknya string itu sendiri — bukan indeks
            // array. Masuk specials membuat parse "ftp" -> "0" dan
            // round-trip nama rusak; simpan sebagai options
            // (label,label) agar daftarnya tidak hilang.
            spec.options = pairs
                .into_iter()
                .map(|(_, label)| (label.clone(), label))
                .collect();
        } else {
            spec.specials = pairs;
        }
    }
    if ty == "defenum" {
        let defid = jnum(node, "defid").unwrap_or(0);
        spec.def_option = Some((defid.to_string(), jstr(node, "defname")));
    }
    // Batch 7: bentuk nyata Ethernet Passthrough Interface —
    // node enm dengan values:{type:'defenum',defid,defname,values:{dynamic}}.
    if ty == "enm" {
        if let Some(values) = node.get("values") {
            if values.get("type").and_then(|t| t.as_str()) == Some("defenum") {
                // Batch 18: defenum bisa berantai (Active Queue
                // Type Interface Queues: defenum queue-tree di
                // luar, defenum no-queue di dalamnya, lalu
                // dynamic) — lapis pertama jadi def_option,
                // lapis berikutnya pilihan statis tambahan agar
                // label no-queue tidak hilang dari parse/display.
                let mut layer = values;
                loop {
                    let defid = jnum(layer, "defid").unwrap_or(0);
                    let pair = (defid.to_string(), jstr(layer, "defname"));
                    if spec.def_option.is_none() {
                        spec.def_option = Some(pair);
                    } else if !spec.options.contains(&pair) {
                        spec.options.push(pair);
                    }
                    match layer.get("values") {
                        Some(inner)
                            if inner.get("type").and_then(|t| t.as_str())
                                == Some("defenum") =>
                        {
                            layer = inner;
                        }
                        _ => break,
                    }
                }
            }
            // Batch 10: values:{type:'pair',c:[{defenum,defid,
            // defname,values:dynamic},{dynamic}]} (Bridge Peer
            // Port) — pilihan default none=4294967295 ada di anak
            // defenum pair; tanpa ini default enm kosong dan cond
            // mlag salah baca nilai belum dipilih. Batch 18:
            // pencarian defenum di pohon pair rekursif (pair
            // bersarang Parent Queue Tree).
            if values.get("type").and_then(|t| t.as_str()) == Some("pair") {
                fn pair_defenum<'a>(node: &'a Jg, depth: usize) -> Option<&'a Jg> {
                    if depth > 16 {
                        return None;
                    }
                    if node.get("type").and_then(|t| t.as_str()) == Some("defenum") {
                        return Some(node);
                    }
                    node.get("c")
                        .and_then(|c| c.as_array())
                        .and_then(|items| {
                            items.iter().find_map(|item| pair_defenum(item, depth + 1))
                        })
                }
                if let Some(child) = pair_defenum(values, 0) {
                    let defid = jnum(child, "defid").unwrap_or(0);
                    spec.def_option =
                        Some((defid.to_string(), jstr(child, "defname")));
                }
            }
        }
    }
    // Batch 10: group/not ber-id adalah bool wire (pengaktif grup
    // matcher / inversi "!" di Bridge Filters, 28 group + 46 not);
    // anaknya field nilai terpisah. Tanpa id keduanya kontainer
    // murni. Spec bool membuat default/parse/display/cond sepakat
    // yes/no, bukan string kosong yang tidak bisa diubah pengguna.
    if matches!(ty.as_str(), "group" | "not") && node.get("id").is_some() {
        spec.ty = "bool".to_string();
        spec.def = match node.get("def") {
            Some(Jg::Num(n)) if *n != 0.0 => Some("yes".into()),
            Some(Jg::Num(_)) => Some("no".into()),
            _ => None,
        };
    }
    if ty == "numflag" {
        // c:{0:['stopped','S'],1:['starting','N'],...}
        if let Some(Jg::Object(pairs)) = node.get("c") {
            for (k, v) in pairs {
                if let Jg::Array(a) = v {
                    let label = a.first().and_then(|x| x.as_str()).unwrap_or("");
                    let letter = a.get(1).and_then(|x| x.as_str()).unwrap_or("");
                    let shown = if letter.is_empty() {
                        label.to_string()
                    } else {
                        format!("{label} ({letter})")
                    };
                    spec.options.push((k.clone(), shown));
                }
            }
        }
    }
    if ty == "opt" {
        if let Some(child) = node.get("c").and_then(|c| c.as_array()).and_then(|a| a.first()) {
            spec.inner = Some(Box::new(spec_from_node(child, true)));
        }
    }
    // Batch 6: atribut + anak descriptor keluarga lanjutan.
    spec.allow = jstr(node, "allow");
    spec.offset = jnum(node, "offset").unwrap_or(0);
    spec.max_size = jnum(node, "maxsize").unwrap_or(0).max(0) as usize;
    if let Some(modes) = node.get("modes").and_then(|m| m.as_array()) {
        spec.modes = modes.iter().filter_map(|m| m.as_str().map(str::to_string)).collect();
    }
    if let Some(colors) = node.get("colors").and_then(|c| c.as_array()) {
        for c in colors {
            spec.colors.push((
                jnum(c, "level").unwrap_or(0),
                jstr(c, "label"),
                jstr(c, "color"),
            ));
        }
    }
    // Anak c[] untuk tipe berkomposisi; dibatasi agar descriptor
    // raksasa/aneh tidak meledakkan rekursi spec.
    // Batch 16: enm/defenum beranak c[] adalah combo editable
    // (105 kemunculan descriptor: New TCP MSS enm clamp-to-pmtu +
    // anak number max 65535, New DSCP + number max 63, New
    // Priority + number, satuan Limit sec/min/hour + number,
    // Upload/Download + unit, interval/clocktime/fixedpoint/
    // dateandtime) — pilihan statis adalah nilai khusus, anaknya
    // nilai bebas yang sah. Tanpa anak ini parse menolak angka
    // bebas yang justru jadi isi utama field-nya.
    if matches!(
        ty.as_str(),
        "multi" | "multibignumber" | "multibits" | "multiip6addr" | "multiipaddr"
            | "multimacnetwork" | "multinetwork" | "multinetwork6" | "multinumber"
            | "multinumberrange" | "multiraw" | "multistring" | "multitristate"
            | "multitristatearray" | "gridmultinumber" | "group" | "object" | "not"
            | "tuple" | "union" | "numbertable" | "tags" | "multituple" | "enm"
            | "defenum"
    ) {
        if let Some(children) = node.get("c").and_then(|c| c.as_array()) {
            spec.children = children
                .iter()
                .take(64)
                .filter(|c| c.get("type").and_then(|t| t.as_str()).is_some())
                .map(|c| spec_from_node(c, false))
                .collect();
        }
    }
    spec
}

impl FieldSpec {
    pub fn simple(ty: &str) -> Self {
        FieldSpec { ty: ty.to_string(), ..Default::default() }
    }
    fn scale(&self) -> i128 {
        if self.scale > 0 { self.scale } else { 1 }
    }
    /// Nilai kanonik awal: def descriptor bila ada, selain itu contoh
    /// netral per tipe (dipakai galeri & field yang belum terisi router).
    pub fn default_canonical(&self) -> String {
        // Batch 10: wrapper opt tanpa id (Bridge Status IGMP/MLD
        // Querier ipaddr/ip6addr) selalu berarti belum diset —
        // parse opt kosong sah untuk semua inner, jadi default
        // tidak boleh jatuh ke contoh "0" yang ditolak inner-nya.
        if self.ty == "opt" {
            return String::new();
        }
        if let Some(d) = &self.def {
            // Batch 10: def number radix 16 adalah nilai wire
            // desimal (MAC Protocol-Num def 2048 = 0x800 "ip",
            // Priority union def 32768 = 0x8000), bukan teks hex;
            // mem-parse-nya sebagai hex menggeser nilai (2048 ->
            // 8264) dan cond ip/ipv6 tidak pernah benar.
            if self.radix == 16 {
                if let Ok(raw) = d.parse::<i128>() {
                    if check_range(self, raw).is_ok() {
                        return raw.to_string();
                    }
                }
            }
            // Batch 10: def macaddr numerik hanya 255 di descriptor
            // nyata (14 mask Bridge Filters/NAT) — byte mask yang
            // diulang 6x [ASUMSI dari semantik mask: FF:FF:...;
            // tafsir wire 48-bit 00:...:FF tidak masuk akal sebagai
            // mask bawaan]. Tanpa ini default jatuh ke 00:00:...
            if self.ty == "macaddr" {
                if let Ok(byte) = d.parse::<u8>() {
                    return (0..6)
                        .map(|_| format!("{byte:02X}"))
                        .collect::<Vec<_>>()
                        .join(":");
                }
            }
            // Batch 15: def netmask numerik besar adalah mask wire
            // 32-bit (Connection Limit Netmask def 4294967295 =
            // 255.255.255.255 = /32), bukan prefix; tanpa ini
            // default jatuh ke contoh /24 yang bukan def descriptor.
            if self.ty == "netmask" {
                if let Ok(bits) = d.parse::<u32>() {
                    if bits > 32 {
                        if let Some(prefix) = prefix_from_mask(Ipv4Addr::from(bits)) {
                            return prefix.to_string();
                        }
                    }
                }
            }
            // Batch 8: def tipe berskala adalah nilai wire mentah,
            // bukan teks tampil (VRRP Interval fixedpoint def 100
            // skala 100 = 1.00s; interval def 1000 skala 100 = 10s).
            // Mem-parse-nya sebagai teks tampil mengalikan skala lagi.
            if self.scale > 1
                && matches!(
                    self.ty.as_str(),
                    "fixedpoint" | "bigfixedpoint" | "interval" | "age" | "biginterval"
                )
            {
                if let Ok(raw) = d.parse::<i128>() {
                    if check_range(self, raw).is_ok() {
                        return raw.to_string();
                    }
                    if self.optional {
                        return String::new();
                    }
                }
            }
            if let Ok(c) = parse(self, d) {
                return c;
            }
            // Batch 7: def sentinel di luar rentang pada field opt
            // (EoIP MTU def 0, min 64, opt:1) berarti belum diset.
            if self.optional {
                return String::new();
            }
        }
        // Batch 11: multi* beranak enm berkunci jarang (Dot1X
        // Client EAP Methods multinumber anak enm 13/21/25/26):
        // contoh "1,2,3" ditolak parser elemennya sendiri, jadi
        // default diambil dari kunci pilihan anak (maks 3).
        // Batch 13: anak bukan enm pun menentukan contoh elemen —
        // multiraw beranak macaddr (DHCP Alert Valid/Unknown
        // Servers) ber-default MAC, bukan "DEADBEEF" yang ditolak
        // parser elemennya; contoh anak dipakai bila valid.
        if matches!(
            self.ty.as_str(),
            "multi" | "multibignumber" | "multiip6addr" | "multiipaddr"
                | "multimacnetwork" | "multinetwork" | "multinetwork6"
                | "multinumber" | "multinumberrange" | "multiraw"
                | "multistring" | "gridmultinumber"
        ) {
            if let Some(child) = self.children.first() {
                // Batch 18: anak enm ber-def sendiri (Overhead
                // Scheme Queue Types anak enm def 1 raw, pilihan
                // pertama berlabel kosong) — elemen default
                // adalah def anaknya, bukan tiga kunci pertama
                // yang tampil ", raw, ..." berlabel kosong.
                if let Some(def) = &child.def {
                    if let Ok(sample) = parse(child, def) {
                        if let Ok(c) = parse(self, &sample) {
                            return c;
                        }
                    }
                }
                if child.ty == "union" {
                    // Batch 18: multi beranak union single
                    // (Target Simple Queues min:1, varian
                    // network/network6/interface dinamis) —
                    // contoh elemen dari varian pertama union,
                    // bukan "1" hasil fallback min yang bukan
                    // target sah. Anak tuple tetap komposisi
                    // kosong (Routing Tables Batch 13).
                    if let Some(variant) = child.children.first() {
                        let sample = variant.default_canonical();
                        if !sample.is_empty() {
                            if let Ok(c) = parse(self, &sample) {
                                return c;
                            }
                        }
                    }
                } else if !child.options.is_empty() {
                    // Batch 29: pilihan berlabel kosong (Header
                    // Stack lubang 0) bukan elemen contoh sah —
                    // kanoniknya kosong dan merusak daftar.
                    let sample = child
                        .options
                        .iter()
                        .filter(|o| !o.1.is_empty())
                        .take(3)
                        .map(|o| o.0.as_str())
                        .collect::<Vec<_>>()
                        .join(",");
                    if let Ok(c) = parse(self, &sample) {
                        return c;
                    }
                } else if !matches!(
                    child.ty.as_str(),
                    "tuple" | "union" | "group" | "object" | "not"
                ) {
                    // Anak tuple/union adalah komposisi (Routing
                    // Tables/Routes Leases): default multi tetap
                    // kosong, bukan contoh "0" anaknya.
                    let sample = child.default_canonical();
                    if !sample.is_empty() {
                        if let Ok(c) = parse(self, &sample) {
                            return c;
                        }
                    }
                }
            }
        }
        // Batch 15: multibits ber-min elemen (Address Type Firewall
        // min:1) tidak boleh ber-default kosong yang ditolak
        // parser-nya sendiri; contoh diambil dari kunci pilihan
        // anak enm pertama (unicast=1), pola multi Batch 11.
        if self.ty == "multibits" {
            if let Some(first) = self
                .children
                .first()
                .and_then(|c| c.options.first())
                .map(|o| o.0.clone())
            {
                if let Ok(c) = parse(self, &first) {
                    return c;
                }
            }
        }
        // Batch 41: contoh interval/range menghormati min/max
        // descriptor (Neighbour Discovery Interval min wire
        // 3000 skala 100 = 30s; numberrange Ports max 15).
        if matches!(self.ty.as_str(), "interval" | "age" | "biginterval") {
            if let Some(min) = self.min.filter(|m| *m > 0) {
                let secs = (min + self.scale() - 1) / self.scale();
                if let Ok(c) = parse(self, &secs.to_string()) {
                    return c;
                }
            }
        }
        if matches!(self.ty.as_str(), "numberrange" | "integerrange" | "bignumberrange") {
            let lo = self.min.unwrap_or(0);
            let hi = self.max.map(|m| m.min(lo + 100)).unwrap_or(lo + 100).max(lo);
            if let Ok(c) = parse(self, &format!("{lo}..{hi}")) {
                return c;
            }
        }
        if self.ty == "numberrangelist" {
            // Batch 42: contoh port tidak sah untuk PCP max 7 /
            // DSCP max 63 — contoh mengikuti batas descriptor.
            let lo = self.min.unwrap_or(0);
            let hi = self.max.map(|m| m.min(lo + 2)).unwrap_or(lo + 2).max(lo);
            if let Ok(c) = parse(self, &format!("{lo}..{hi}")) {
                return c;
            }
        }
        if matches!(self.ty.as_str(), "multinumber" | "gridmultinumber" | "multibignumber") {
            // Batch 43: Peer IPsec multinumber max 2 elemen.
            let mut n = 3i128;
            if let Some(max) = self.max { n = n.min(max); }
            if self.max_size > 0 { n = n.min(self.max_size as i128); }
            if let Some(min) = self.min { n = n.max(min); }
            let sample = (1..=n.max(1)).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            if let Ok(c) = parse(self, &sample) {
                return c;
            }
        }
        let sample = match self.ty.as_str() {
            "bool" | "flag" => "no",
            "enm" | "numflag" => self
                .def_option
                .as_ref()
                .map(|d| d.0.as_str())
                .or_else(|| self.options.first().map(|o| o.0.as_str()))
                .unwrap_or(""),
            "defenum" => self
                .def_option
                .as_ref()
                .map(|d| d.0.as_str())
                .unwrap_or(""),
            "ipaddr" => "192.168.88.1",
            "ip6addr" => "::1",
            "network" => "192.168.88.0/24",
            "network6" => "2001:db8::/64",
            "netmask" => "24",
            // Batch 12: contoh MAC nol ditolak field zeroinvalid.
            "macaddr" if self.zero_invalid => "00:00:00:00:00:01",
            "macaddr" => "00:00:00:00:00:00",
            "dateandtime" => "0",
            // Batch 6; Batch 8: contoh addr mengikuti kelas allow —
            // allow IPv6 saja (VETH IPv6 Gateway "6") tidak boleh
            // ber-default IPv4 yang ditolak parser-nya sendiri.
            "addr" if self.allow.contains('6') && !self.allow.contains('4') => "::1",
            // Batch 39: allow 'R' = route distinguisher BGP
            // (65000:1 / 192.168.88.1:1), bukan alamat IP polos.
            "addr" if self.allow.contains('R') && !self.allow.contains('4') => "65000:1",
            "addr" => "192.168.88.1",
            "as" => "65001",
            "clockdate" => "2026-12-16",
            "clocktime" => "05:24:01",
            "hyperlink" | "message" => "",
            "ipaddrandport" => "192.168.88.1:8291",
            "macnetwork" => "AA:BB:CC:DD:EE:FF/48",
            "timezone" => "+07:00",
            "version" => "7.25.2",
            "bignumberrange" | "integerrange" | "numberrange" => "0..100",
            "numberrangelist" => "80,443,8000..8010",
            "gridmultinumber" | "multinumber" | "multibignumber" => "1,2,3",
            "multiipaddr" => "192.168.88.1",
            "multiip6addr" => "::1",
            "multinetwork" => "192.168.88.0/24",
            "multinetwork6" => "2001:db8::/64",
            "multimacnetwork" => "AA:BB:CC:DD:EE:FF/48",
            "multinumberrange" => "100..200",
            "multiraw" | "raw" | "packet" => "DEADBEEF",
            "multistring" | "tags" => "contoh",
            "stringarray" => "satu\ndua",
            "script" => ":log info \"halo\"",
            "set" | "toggle" | "numbar" => "0",
            "multibits" => "",
            "multitristate" | "multitristatearray" => "",
            "numbertable" => "1,2",
            "group" | "object" | "not" | "buttonsep" | "multi" => "",
            _ => "0",
        };
        // String kosong sah kecuali descriptor minta min karakter
        // (Batch 7: Name Interface/Interface Lists min 1).
        if matches!(
            self.ty.as_str(),
            "string" | "multilinestring" | "secret" | "password" | "script"
                | "hyperlink" | "message" | "group" | "object" | "not" | "buttonsep"
        ) {
            return match self.min {
                Some(min) if min > 0 => {
                    let mut v = "mock".to_string();
                    while (v.chars().count() as i128) < min {
                        v.push('x');
                    }
                    v
                }
                _ => String::new(),
            };
        }
        match parse(self, sample) {
            Ok(c) => c,
            Err(_) if self.optional => String::new(),
            Err(_) => match self.min {
                // Contoh netral di bawah min descriptor: pakai min.
                Some(min) => parse(self, &min.to_string())
                    .unwrap_or_else(|_| sample.to_string()),
                None => sample.to_string(),
            },
        }
    }
}

// ---------- Parsing & format per tipe ----------

fn err(msg: impl Into<String>) -> String {
    msg.into()
}

fn check_range(spec: &FieldSpec, v: i128) -> Result<i128, String> {
    if let Some(min) = spec.min {
        if v < min {
            return Err(err(format!("minimal {min}")));
        }
    }
    if let Some(max) = spec.max {
        if v > max {
            return Err(err(format!("maksimal {max}")));
        }
    }
    Ok(v)
}

fn parse_int(spec: &FieldSpec, s: &str) -> Result<i128, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err(err("tidak boleh kosong"));
    }
    let v = if spec.radix == 16 {
        let h = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
        i128::from_str_radix(h, 16).map_err(|_| err("bukan bilangan hex"))?
    } else {
        t.parse::<i128>().map_err(|_| err("bukan bilangan bulat"))?
    };
    check_range(spec, v)
}

/// Sufiks satuan desimal (unit/bitrate): k=1e3 M=1e6 G=1e9 T=1e12,
/// boleh desimal ("1.5M") asal hasil bulat.
fn parse_suffixed(s: &str, binary: bool) -> Result<i128, String> {
    let t = s.trim().replace(' ', "");
    if t.is_empty() {
        return Err(err("tidak boleh kosong"));
    }
    let lower = t.to_lowercase();
    let (num_part, mult): (&str, i128) = if binary {
        // bytes: B, K/KiB=1024, M/MiB, G/GiB, T/TiB (juga KB/MB ala ROS)
        let mut found = (lower.as_str(), 1i128);
        for (suf, m) in [
            ("tib", 1i128 << 40), ("gib", 1 << 30), ("mib", 1 << 20), ("kib", 1 << 10),
            ("tb", 1 << 40), ("gb", 1 << 30), ("mb", 1 << 20), ("kb", 1 << 10),
            ("t", 1 << 40), ("g", 1 << 30), ("m", 1 << 20), ("k", 1 << 10), ("b", 1),
        ] {
            if let Some(p) = lower.strip_suffix(suf) {
                found = (p, m);
                break;
            }
        }
        // p meminjam lower; kembalikan lewat indeks byte
        let plen = found.0.len();
        (&t[..plen], found.1)
    } else {
        let mut found = (lower.as_str(), 1i128);
        for (suf, m) in [
            ("tbps", 1_000_000_000_000i128), ("gbps", 1_000_000_000), ("mbps", 1_000_000),
            ("kbps", 1_000), ("bps", 1), ("t", 1_000_000_000_000), ("g", 1_000_000_000),
            ("m", 1_000_000), ("k", 1_000),
        ] {
            if let Some(p) = lower.strip_suffix(suf) {
                found = (p, m);
                break;
            }
        }
        let plen = found.0.len();
        (&t[..plen], found.1)
    };
    if let Ok(v) = num_part.parse::<i128>() {
        return v.checked_mul(mult).ok_or_else(|| err("nilai terlalu besar"));
    }
    let f: f64 = num_part.parse().map_err(|_| err("bukan angka / satuan tidak dikenal"))?;
    let total = f * mult as f64;
    if (total - total.round()).abs() > 0.001 {
        return Err(err("hasil satuan harus bilangan bulat"));
    }
    Ok(total.round() as i128)
}

fn format_suffixed(v: i128, binary: bool) -> String {
    if v == 0 {
        return "0".to_string();
    }
    let units: &[(&str, i128)] = if binary {
        &[("TiB", 1 << 40), ("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)]
    } else {
        &[("T", 1_000_000_000_000), ("G", 1_000_000_000), ("M", 1_000_000), ("k", 1_000)]
    };
    // Unit terbesar yang muat didahulukan: eksak, lalu desimal 1 angka.
    for (suf, m) in units {
        if v.abs() < *m {
            continue;
        }
        if v % m == 0 {
            return format!("{}{}", v / m, suf);
        }
        if (v * 10) % m == 0 {
            let whole = v / m;
            let frac = ((v % m).abs() * 10) / m;
            return format!("{whole}.{frac}{suf}");
        }
    }
    v.to_string()
}

/// Durasi gaya RouterOS: 1w2d3h4m5s (+ pecahan detik untuk skala > 1).
fn format_duration(wire: i128, scale: i128) -> String {
    if wire == 0 {
        return "0s".to_string();
    }
    let neg = wire < 0;
    let wire = wire.abs();
    let secs = wire / scale;
    let frac = wire % scale;
    let (w, d, h, m, s) = (
        secs / 604_800,
        (secs % 604_800) / 86_400,
        (secs % 86_400) / 3_600,
        (secs % 3_600) / 60,
        secs % 60,
    );
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if w > 0 {
        out.push_str(&format!("{w}w"));
    }
    if d > 0 {
        out.push_str(&format!("{d}d"));
    }
    if h > 0 {
        out.push_str(&format!("{h}h"));
    }
    if m > 0 {
        out.push_str(&format!("{m}m"));
    }
    if s > 0 || frac > 0 || out.is_empty() || out == "-" {
        if frac > 0 {
            let digits = scale.to_string().len() - 1;
            out.push_str(&format!("{s}.{frac:0digits$}s"));
        } else {
            out.push_str(&format!("{s}s"));
        }
    }
    out
}

fn parse_duration(spec: &FieldSpec, s: &str) -> Result<i128, String> {
    let t = s.trim().to_lowercase().replace(' ', "");
    if t.is_empty() {
        return Err(err("tidak boleh kosong"));
    }
    // Angka polos = detik.
    if let Ok(v) = t.parse::<i128>() {
        return check_range(spec, v * spec.scale());
    }
    let (neg, t) = match t.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, t),
    };
    let mut total_ms: i128 = 0; // milidetik agar pecahan detik eksak
    let mut num = String::new();
    let mut seen = false;
    for ch in t.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            num.push(ch);
            continue;
        }
        let mult_ms: i128 = match ch {
            'w' => 604_800_000,
            'd' => 86_400_000,
            'h' => 3_600_000,
            'm' => 60_000,
            's' => 1_000,
            _ => return Err(err(format!("satuan durasi '{ch}' tidak dikenal (w/d/h/m/s)"))),
        };
        if num.is_empty() {
            return Err(err("durasi tanpa angka"));
        }
        let f: f64 = num.parse().map_err(|_| err("angka durasi rusak"))?;
        total_ms += (f * mult_ms as f64).round() as i128;
        num.clear();
        seen = true;
    }
    if !num.is_empty() || !seen {
        return Err(err("format durasi contoh: 1d12h, 30m, 90s, atau detik polos"));
    }
    // wire = total_ms / 1000 * scale, harus eksak
    let numer = total_ms * spec.scale();
    if numer % 1000 != 0 {
        return Err(err("durasi terlalu halus untuk skala field ini"));
    }
    let wire = numer / 1000;
    check_range(spec, if neg { -wire } else { wire })
}

// Konversi tanggal sipil <-> epoch (algoritma Howard Hinnant), UTC.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn format_datetime(epoch: i128) -> String {
    let days = epoch.div_euclid(86_400) as i64;
    let secs = epoch.rem_euclid(86_400);
    let (y, mo, d) = civil_from_days(days);
    format!(
        "{y:04}-{mo:02}-{d:02} {:02}:{:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}
fn parse_datetime(s: &str) -> Result<i128, String> {
    let t = s.trim();
    if let Ok(v) = t.parse::<i128>() {
        return Ok(v); // epoch polos
    }
    let (date, time) = t
        .split_once([' ', 'T'])
        .ok_or_else(|| err("format: YYYY-MM-DD HH:MM:SS"))?;
    let dp: Vec<&str> = date.split('-').collect();
    let tp: Vec<&str> = time.split(':').collect();
    if dp.len() != 3 || tp.len() != 3 {
        return Err(err("format: YYYY-MM-DD HH:MM:SS"));
    }
    let y: i64 = dp[0].parse().map_err(|_| err("tahun rusak"))?;
    let mo: u32 = dp[1].parse().map_err(|_| err("bulan rusak"))?;
    let d: u32 = dp[2].parse().map_err(|_| err("tanggal rusak"))?;
    let h: i128 = tp[0].parse().map_err(|_| err("jam rusak"))?;
    let mi: i128 = tp[1].parse().map_err(|_| err("menit rusak"))?;
    let se: i128 = tp[2].parse().map_err(|_| err("detik rusak"))?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return Err(err("tanggal/waktu di luar rentang"));
    }
    let days = days_from_civil(y, mo, d) as i128;
    // Validasi balik menangkap 31 Feb dsb.
    if civil_from_days(days as i64) != (y, mo, d) {
        return Err(err("tanggal tidak ada di kalender"));
    }
    Ok(days * 86_400 + h * 3600 + mi * 60 + se)
}

fn parse_mac(s: &str) -> Result<String, String> {
    let hex: String = s.trim().chars().filter(|c| c.is_ascii_hexdigit()).collect();
    let separators_ok = s
        .trim()
        .chars()
        .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '-' | '.'));
    if !separators_ok || hex.len() != 12 {
        return Err(err("MAC harus 6 oktet hex, contoh AA:BB:CC:DD:EE:FF"));
    }
    let up = hex.to_uppercase();
    Ok((0..6)
        .map(|i| &up[i * 2..i * 2 + 2])
        .collect::<Vec<_>>()
        .join(":"))
}

fn prefix_from_mask(mask: Ipv4Addr) -> Option<u8> {
    let bits = u32::from(mask);
    let p = bits.leading_ones() as u8;
    if bits == if p == 0 { 0 } else { u32::MAX << (32 - p) } {
        Some(p)
    } else {
        None
    }
}


// ---------- Batch 6: helper keluarga lanjutan ----------

/// Spec alias: tipe big* memakai logika tipe dasarnya (i128 sudah
/// menampung 64-bit), atribut descriptor lain dipertahankan.
fn alias_spec(spec: &FieldSpec, ty: &str) -> FieldSpec {
    let mut a = spec.clone();
    a.ty = ty.to_string();
    a
}

/// Spec elemen multi*: anak c[0] descriptor bila ada, selain itu
/// disimpulkan dari nama tipe (multiipaddr -> ipaddr, dst).
fn child_spec(spec: &FieldSpec) -> FieldSpec {
    if let Some(c) = spec.children.first() {
        // Anak enm/tristate membawa options-nya sendiri.
        return c.clone();
    }
    let inner = match spec.ty.as_str() {
        "multi" => "addr",
        "multibignumber" => "bignumber",
        "multibits" => "number",
        "multiip6addr" => "ip6addr",
        "multiipaddr" => "ipaddr",
        "multimacnetwork" => "macnetwork",
        "multinetwork" => "network",
        "multinetwork6" => "network6",
        "multinumber" | "gridmultinumber" => "number",
        "multinumberrange" => "numberrange",
        "multiraw" => "raw",
        "multistring" => "string",
        "multitristate" | "multitristatearray" => "string",
        _ => "string",
    };
    FieldSpec::simple(inner)
}

fn check_count(spec: &FieldSpec, n: usize) -> Result<(), String> {
    if let Some(min) = spec.min {
        if (n as i128) < min {
            return Err(err(format!("minimal {min} elemen")));
        }
    }
    if let Some(max) = spec.max {
        if (n as i128) > max {
            return Err(err(format!("maksimal {max} elemen")));
        }
    }
    if spec.max_size > 0 && n > spec.max_size {
        return Err(err(format!("maksimal {} elemen", spec.max_size)));
    }
    Ok(())
}

/// Daftar koma -> kanonik koma-tanpa-spasi, tiap elemen divalidasi
/// spec anaknya. Kosong = daftar kosong.
fn parse_list(spec: &FieldSpec, input: &str) -> Result<String, String> {
    let t = input.trim();
    if t.is_empty() {
        check_count(spec, 0)?;
        return Ok(String::new());
    }
    let child = child_spec(spec);
    let mut out = Vec::new();
    for item in t.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return Err(err("elemen kosong di daftar"));
        }
        out.push(parse(&child, item)?);
    }
    check_count(spec, out.len())?;
    Ok(out.join(","))
}

fn parse_range_pair(spec: &FieldSpec, input: &str) -> Result<String, String> {
    let t = input.trim().replace('\u{2013}', "..").replace(" - ", "..");
    // Batch 10: nilai tunggal sah di daftar rentang (Bridge VLAN
    // IDs "10,20..30", port "80") — kanoniknya lo..lo, konvensi
    // yang sama dengan contoh multinumberrange Batch 6.
    let (lo, hi) = match t.split_once("..") {
        Some(pair) => pair,
        None => (t.as_str(), t.as_str()),
    };
    let lo: i128 = lo.trim().parse().map_err(|_| err("batas bawah rusak"))?;
    let hi: i128 = hi.trim().parse().map_err(|_| err("batas atas rusak"))?;
    if lo > hi {
        return Err(err("batas bawah melebihi batas atas"));
    }
    // min/max descriptor adalah batas luar rentang (low/high sudah
    // dipetakan ke min/max di spec_from_node untuk integerrange).
    if let Some(min) = spec.min {
        if lo < min && min > -1_000_000 {
            return Err(err(format!("batas bawah minimal {min}")));
        }
    }
    if let Some(max) = spec.max {
        if hi > max {
            return Err(err(format!("batas atas maksimal {max}")));
        }
    }
    Ok(format!("{lo}..{hi}"))
}

fn parse_hex_bytes(input: &str) -> Result<String, String> {
    let hex: String = input
        .trim()
        .chars()
        .filter(|c| !matches!(c, ' ' | ':' | '-'))
        .collect();
    if hex.is_empty() {
        return Ok(String::new());
    }
    if hex.len() % 2 != 0 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(err("data raw harus hex genap, contoh DE AD BE EF"));
    }
    Ok(hex.to_uppercase())
}

fn valid_host_name(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 253
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !t.starts_with(['-', '.'])
        && !t.ends_with(['-', '.'])
}

/// Batch 14: enm berlabel kosong GANDA (Neighbors Unpacking
/// ["none","simple","","uncompress headers","","","","uncompress
/// all"]) adalah lubang nilai reserved di array descriptor, bukan
/// label bermakna kosong. Beda dari label kosong TUNGGAL (Status
/// ["",off,on], SNMP Trap Version ["1","2","","3"]: tampil ""
/// memang nilai wire-nya dan round-trip-nya utuh). Lubang ganda
/// ditampilkan sebagai nilai
/// wire-nya agar tiap nilai bisa dibedakan dan round-trip utuh;
/// input kosong tidak boleh diam-diam memilih lubang pertama.
/// Batch 15: pola yang sama ada di `specials` tipe number (ICMP
/// Options type ["echo reply","","","destination unreachable",...]
/// lubang 1/2/6/7) — display lubang tampil nilai wire-nya dan
/// input kosong tidak memilih lubang pertama.
fn empty_label_holes(spec: &FieldSpec) -> bool {
    spec.options.iter().filter(|(_, label)| label.trim().is_empty()).count() > 1
}
// Batch 35: lubang specials dihitung sendiri — enm dinamis
// Active Server DHCPv6 ber-specials label kosong tunggal
// (wire 0) plus options berlubang; mencampur keduanya
// membuat tampil "" tidak ter-parse balik ke 0.
fn empty_special_holes(spec: &FieldSpec) -> bool {
    spec.specials.iter().filter(|(_, label)| label.is_empty()).count() > 1
}

/// Teks edit pengguna -> nilai kanonik. Kosong sah hanya untuk opt /
/// field optional / string keluarga.
pub fn parse(spec: &FieldSpec, input: &str) -> Result<String, String> {
    // Label khusus (forever/never/dll) berlaku semua tipe numerik.
    let t = input.trim();
    // Field opt kosong = belum diset (kanonik ""), semua tipe —
    // kecuali enm berlabel kosong (Status map ["",off,on]: tampil ""
    // adalah nilai wire 0, bukan belum diset).
    let enm_empty_label = matches!(spec.ty.as_str(), "enm" | "numflag" | "defenum")
        && (spec.options.iter().any(|(_, label)| label.is_empty())
            || spec.specials.iter().any(|(_, label)| label.is_empty())
            || spec.def_option.as_ref().map(|(_, n)| n.trim().is_empty()).unwrap_or(false));
    if t.is_empty()
        && spec.optional
        && !enm_empty_label
        && !matches!(spec.ty.as_str(), "string" | "secret" | "password")
    {
        return Ok(String::new());
    }
    for (wire, label) in &spec.specials {
        // Batch 15: label kosong ganda di specials = lubang
        // reserved; input kosong bukan pilihan lubang pertama.
        // Label kosong tunggal tetap berarti nilai wire-nya.
        if (!label.is_empty() && t.eq_ignore_ascii_case(label))
            || (t.is_empty() && label.is_empty() && !empty_special_holes(spec))
        {
            return Ok(wire.clone());
        }
    }
    match spec.ty.as_str() {
        "opt" => {
            if t.is_empty() {
                return Ok(String::new());
            }
            match &spec.inner {
                Some(inner) => parse(inner, input),
                None => Ok(t.to_string()),
            }
        }
        "string" | "secret" | "password" => {
            if let Some(min) = spec.min {
                if (input.chars().count() as i128) < min {
                    return Err(err(format!("minimal {min} karakter")));
                }
            }
            Ok(input.to_string())
        }
        "multilinestring" => {
            let norm = input.replace("\r\n", "\n");
            if let Some(min) = spec.min {
                if (norm.chars().count() as i128) < min {
                    return Err(err(format!("minimal {min} karakter")));
                }
            }
            Ok(norm)
        }
        "bool" | "flag" => match t.to_lowercase().as_str() {
            "yes" | "true" | "1" | "on" => Ok("yes".into()),
            "no" | "false" | "0" | "off" => Ok("no".into()),
            _ => Err(err("isi yes/no")),
        },
        "number" | "integer" => Ok(parse_int(spec, t)?.to_string()),
        "decimal" => {
            // Counter besar: pemisah ribuan . , spasi dibuang.
            let digits: String = t.chars().filter(|c| *c != '.' && *c != ',' && *c != ' ').collect();
            let v: i128 = digits.parse().map_err(|_| err("bukan bilangan bulat"))?;
            if v < 0 {
                return Err(err("decimal tidak boleh negatif"));
            }
            Ok(check_range(spec, v)?.to_string())
        }
        "fixedpoint" => {
            let scale = spec.scale();
            let f: f64 = t.parse().map_err(|_| err("bukan angka desimal"))?;
            let raw = f * scale as f64;
            if (raw - raw.round()).abs() > 0.001 {
                let digits = scale.to_string().len() - 1;
                return Err(err(format!("maksimal {digits} angka di belakang koma")));
            }
            Ok(check_range(spec, raw.round() as i128)?.to_string())
        }
        "enm" | "numflag" => {
            if let Some((defid, defname)) = &spec.def_option {
                if t.eq_ignore_ascii_case(defname.trim()) || t == defid {
                    return Ok(defid.clone());
                }
            }
            if spec.options.is_empty() {
                // Enum dinamis (daftar dari router): kosong = belum
                // dipilih (Batch 7 Detect Internet/Interface List),
                // selain itu terima teks/nilai apa adanya.
                return Ok(t.to_string());
            }
            for (wire, label) in &spec.options {
                // Batch 14: label kosong ganda = lubang reserved;
                // input kosong bukan pilihan lubang pertama.
                if t == wire
                    || (!label.is_empty() && t.eq_ignore_ascii_case(label))
                    || (t.is_empty() && label.trim().is_empty() && !empty_label_holes(spec))
                {
                    return Ok(wire.clone());
                }
                // numflag label "running (R)": terima nama polosnya
                // ("running", Batch 8 VRRP "failure") dan hurufnya.
                if spec.ty == "numflag"
                    && t.eq_ignore_ascii_case(label.split(" (").next().unwrap_or(label))
                {
                    return Ok(wire.clone());
                }
                if let Some(letter) = label.rsplit('(').next().and_then(|x| x.strip_suffix(')')) {
                    if t.eq_ignore_ascii_case(letter) {
                        return Ok(wire.clone());
                    }
                }
            }
            // Batch 16: combo editable — di luar pilihan khusus,
            // nilai bebas di-parse spec anak c[] descriptor
            // (batas min/max anak tetap berlaku: New DSCP 46 sah,
            // 64 ditolak; New TCP MSS 1400 sah, 65536 ditolak).
            if let Some(child) = spec.children.first() {
                if !t.is_empty() {
                    match parse(child, t) {
                        Ok(c) => return Ok(c),
                        Err(e) if !spec.dynamic_values => return Err(e),
                        Err(_) => {}
                    }
                }
            }
            // Batch 18: pilihan statis pair/defenum di samping
            // sumber dynamic bukan daftar tertutup — nilai dari
            // daftar dinamis router (id/nama antrean Parent
            // Queue Tree, id VRRP Group Authority) sah apa
            // adanya, pola enum dinamis tanpa options di atas.
            if spec.dynamic_values {
                return Ok(t.to_string());
            }
            Err(err(format!(
                "pilihan sah: {}",
                spec.options.iter().map(|o| o.1.as_str()).collect::<Vec<_>>().join(", ")
            )))
        }
        "defenum" => {
            if let Some((defid, defname)) = &spec.def_option {
                if t.eq_ignore_ascii_case(defname) || t == defid {
                    return Ok(defid.clone());
                }
            }
            // Selain default: seperti enm (statis bila ada, dinamis bebas).
            let mut inner = spec.clone();
            inner.ty = "enm".into();
            parse(&inner, input)
        }
        "ipaddr" => {
            let ip: Ipv4Addr = t.parse().map_err(|_| err("bukan alamat IPv4"))?;
            if spec.zero_invalid && ip == Ipv4Addr::UNSPECIFIED {
                return Err(err("0.0.0.0 tidak sah untuk field ini"));
            }
            Ok(ip.to_string())
        }
        "ip6addr" => {
            let ip: Ipv6Addr = t.parse().map_err(|_| err("bukan alamat IPv6"))?;
            if spec.zero_invalid && ip == Ipv6Addr::UNSPECIFIED {
                return Err(err(":: tidak sah untuk field ini"));
            }
            Ok(ip.to_string())
        }
        "network" => {
            // Batch 12: network range:1 (anak multinetwork IP
            // Pool Addresses; 49 kemunculan descriptor semuanya
            // network) menerima rentang IPv4 a-b khas pool,
            // selain notasi network/prefix biasa.
            if spec.range_pair {
                if let Some((lo, hi)) = t.split_once('-') {
                    let lo: Ipv4Addr =
                        lo.trim().parse().map_err(|_| err("batas bawah rentang bukan IPv4"))?;
                    let hi: Ipv4Addr =
                        hi.trim().parse().map_err(|_| err("batas atas rentang bukan IPv4"))?;
                    if spec.zero_invalid && lo == Ipv4Addr::UNSPECIFIED {
                        return Err(err("0.0.0.0 tidak sah untuk field ini"));
                    }
                    if u32::from(lo) > u32::from(hi) {
                        return Err(err("batas bawah rentang melebihi batas atas"));
                    }
                    return Ok(format!("{lo}-{hi}"));
                }
            }
            let (addr, mask) = t.split_once('/').ok_or_else(|| err("format: 192.168.88.0/24"))?;
            let ip: Ipv4Addr = addr.trim().parse().map_err(|_| err("bukan alamat IPv4"))?;
            // Batch 12: zeroinvalid pada network (IP Address u1,
            // hostnonzero+maskid) — 0.0.0.0/prefix ditolak, host
            // bits nonzero seperti 192.168.88.1/24 tetap sah.
            if spec.zero_invalid && ip == Ipv4Addr::UNSPECIFIED {
                return Err(err("0.0.0.0 tidak sah untuk field ini"));
            }
            let mask = mask.trim();
            let prefix: u8 = if let Ok(p) = mask.parse::<u8>() {
                if p > 32 {
                    return Err(err("prefix IPv4 maksimal 32"));
                }
                p
            } else {
                let m: Ipv4Addr = mask.parse().map_err(|_| err("netmask rusak"))?;
                prefix_from_mask(m).ok_or_else(|| err("netmask tidak kontigu"))?
            };
            Ok(format!("{ip}/{prefix}"))
        }
        "network6" => {
            let (addr, mask) = t.rsplit_once('/').ok_or_else(|| err("format: 2001:db8::/64"))?;
            let ip: Ipv6Addr = addr.trim().parse().map_err(|_| err("bukan alamat IPv6"))?;
            if spec.zero_invalid && ip == Ipv6Addr::UNSPECIFIED {
                return Err(err(":: tidak sah untuk field ini"));
            }
            let prefix: u8 = mask.trim().parse().map_err(|_| err("prefix rusak"))?;
            if prefix > 128 {
                return Err(err("prefix IPv6 maksimal 128"));
            }
            Ok(format!("{ip}/{prefix}"))
        }
        "netmask" => {
            let m = t.strip_prefix('/').unwrap_or(t);
            if let Ok(p) = m.parse::<u8>() {
                if p > 32 {
                    return Err(err("prefix maksimal 32"));
                }
                return Ok(p.to_string());
            }
            let mask: Ipv4Addr = m.parse().map_err(|_| err("format: 255.255.255.0 atau /24"))?;
            prefix_from_mask(mask)
                .map(|p| p.to_string())
                .ok_or_else(|| err("netmask tidak kontigu"))
        }
        // Batch 12: zeroinvalid pada macaddr (3 kemunculan
        // descriptor) ditegakkan seperti ipaddr/ip6addr.
        "macaddr" => {
            let mac = parse_mac(t)?;
            if spec.zero_invalid && mac == "00:00:00:00:00:00" {
                return Err(err("MAC nol tidak sah untuk field ini"));
            }
            Ok(mac)
        }
        "interval" | "age" => Ok(parse_duration(spec, t)?.to_string()),
        "dateandtime" => Ok(parse_datetime(t)?.to_string()),
        "unit" | "bitrate" => Ok(check_range(spec, parse_suffixed(t, false)?)?.to_string()),
        "bytes" => Ok(check_range(spec, parse_suffixed(t, true)?)?.to_string()),
        // ---- Batch 6: keluarga big* (alias tipe dasar, i128) ----
        "bignumber" => Ok(parse_int(spec, t)?.to_string()),
        "bigdecimal" => parse(&alias_spec(spec, "decimal"), input),
        "bigfixedpoint" => parse(&alias_spec(spec, "fixedpoint"), input),
        "biginterval" => parse(&alias_spec(spec, "interval"), input),
        "bigunit" => parse(&alias_spec(spec, "unit"), input),
        "bigbitrate" => parse(&alias_spec(spec, "bitrate"), input),
        "bigbytes" => parse(&alias_spec(spec, "bytes"), input),
        "kbytes" => {
            // Kanonik = jumlah KiB; tampil satuan biner (1.5MiB = 1536).
            let bytes = parse_suffixed(t, true)?;
            if bytes % 1024 != 0 {
                return Err(err("nilai kbytes harus kelipatan 1KiB"));
            }
            Ok(check_range(spec, bytes / 1024)?.to_string())
        }
        // ---- Batch 6: alamat & identitas ----
        "addr" => {
            if t.is_empty() {
                return if spec.optional { Ok(String::new()) } else { Err(err("tidak boleh kosong")) };
            }
            let allow = if spec.allow.is_empty() { "46iD" } else { &spec.allow };
            // Batch 8: '/' pada allow (mis. VETH Address "46/") berarti
            // notasi prefix ip/prefix sah; tanpa '/' prefix ditolak.
            if allow.contains('/') {
                if let Some((addr, prefix)) = t.rsplit_once('/') {
                    let prefix = prefix.trim();
                    if allow.contains('4') {
                        if let Ok(ip) = addr.trim().parse::<Ipv4Addr>() {
                            let p: u8 = if let Ok(p) = prefix.parse::<u8>() {
                                if p > 32 {
                                    return Err(err("prefix IPv4 maksimal 32"));
                                }
                                p
                            } else if let Ok(m) = prefix.parse::<Ipv4Addr>() {
                                prefix_from_mask(m)
                                    .ok_or_else(|| err("netmask tidak kontigu"))?
                            } else {
                                return Err(err("prefix rusak, contoh 192.168.88.2/24"));
                            };
                            return Ok(format!("{ip}/{p}"));
                        }
                    }
                    if allow.contains('6') {
                        if let Ok(ip) = addr.trim().parse::<Ipv6Addr>() {
                            let p: u8 = prefix
                                .parse()
                                .map_err(|_| err("prefix rusak, contoh 2001:db8::2/64"))?;
                            if p > 128 {
                                return Err(err("prefix IPv6 maksimal 128"));
                            }
                            return Ok(format!("{ip}/{p}"));
                        }
                    }
                    return Err(err(format!(
                        "alamat/prefix tidak sah (kelas diizinkan: {allow})"
                    )));
                }
            }
            if allow.contains('R') {
                // Route distinguisher: ASN:nn atau IPv4:nn.
                if let Some((left, right)) = t.rsplit_once(':') {
                    let nn_ok = right.trim().parse::<u32>().is_ok();
                    let left_ok = left.trim().parse::<u32>().is_ok()
                        || left.trim().parse::<Ipv4Addr>().is_ok();
                    if nn_ok && left_ok {
                        return Ok(format!("{}:{}", left.trim(), right.trim()));
                    }
                }
            }
            if allow.contains('4') {
                if let Ok(ip) = t.parse::<Ipv4Addr>() {
                    return Ok(ip.to_string());
                }
            }
            if allow.contains('6') {
                if let Ok(ip) = t.parse::<Ipv6Addr>() {
                    return Ok(ip.to_string());
                }
            }
            // Batch 11: 'm' pada allow (MDB Group "46m", Ping To
            // "46v%Dm") ditafsir alamat MAC diizinkan [ASUMSI dari
            // dua konteks itu]; wajib ber-pemisah agar deret hex
            // polos tidak lolos sebagai MAC.
            if allow.contains('m') && t.contains([':', '-']) {
                if let Ok(mac) = parse_mac(t) {
                    return Ok(mac);
                }
            }
            // Batch 9: literal IP kelas yang tidak diizinkan tidak
            // boleh lolos sebagai hostname (allow "6Dv" IPIPv6/GRE6:
            // IPv4 adalah hostname sintaksis sah, tapi bukan kelas 6).
            if t.parse::<Ipv4Addr>().is_ok() || t.parse::<Ipv6Addr>().is_ok() {
                return Err(err(format!("alamat tidak sah (kelas diizinkan: {allow})")));
            }
            if (allow.contains('i') || allow.contains('D') || allow.contains('v'))
                && valid_host_name(t)
            {
                return Ok(t.to_string());
            }
            Err(err(format!("alamat tidak sah (kelas diizinkan: {allow})")))
        }
        "as" => {
            let n = t.strip_prefix("AS").or_else(|| t.strip_prefix("as")).unwrap_or(t);
            let v: i128 = n.trim().parse().map_err(|_| err("nomor AS rusak, contoh AS65001"))?;
            if !(0..=4_294_967_295).contains(&v) {
                return Err(err("nomor AS di luar 0..4294967295"));
            }
            Ok(v.to_string())
        }
        "ipaddrandport" => {
            let (addr, port) = t.rsplit_once(':').ok_or_else(|| err("format: 192.168.88.1:8291"))?;
            let ip: Ipv4Addr = addr.trim().parse().map_err(|_| err("bukan alamat IPv4"))?;
            let port: u32 = port.trim().parse().map_err(|_| err("port rusak"))?;
            if port > 65_535 {
                return Err(err("port maksimal 65535"));
            }
            Ok(format!("{ip}:{port}"))
        }
        "macnetwork" => {
            let (mac, mask) = t.split_once('/').ok_or_else(|| err("format: AA:BB:CC:DD:EE:FF/48"))?;
            let mac = parse_mac(mac.trim())?;
            let prefix: u32 = mask.trim().parse().map_err(|_| err("prefix rusak"))?;
            if prefix > 48 {
                return Err(err("prefix MAC maksimal 48"));
            }
            Ok(format!("{mac}/{prefix}"))
        }
        "version" => {
            let core = t.split_whitespace().next().unwrap_or("");
            let parts: Vec<&str> = core.split('.').collect();
            if parts.len() < 2
                || !parts.iter().all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()))
            {
                return Err(err("versi contoh: 7.25.2"));
            }
            Ok(t.to_string())
        }
        "timezone" => {
            if let Some(rest) = t.strip_prefix(['+', '-']) {
                let (h, m) = rest.split_once(':').ok_or_else(|| err("format offset: +07:00"))?;
                let h: u32 = h.parse().map_err(|_| err("jam offset rusak"))?;
                let m: u32 = m.parse().map_err(|_| err("menit offset rusak"))?;
                if h > 14 || m > 59 {
                    return Err(err("offset zona waktu di luar rentang"));
                }
                let sign = if t.starts_with('-') { '-' } else { '+' };
                return Ok(format!("{sign}{h:02}:{m:02}"));
            }
            if valid_host_name(&t.replace('/', ".")) && t.contains('/') {
                return Ok(t.to_string());
            }
            Err(err("zona waktu contoh: +07:00 atau Asia/Jakarta"))
        }
        "clockdate" => {
            let dp: Vec<&str> = t.split('-').collect();
            if dp.len() != 3 {
                return Err(err("format tanggal: YYYY-MM-DD"));
            }
            let y: i64 = dp[0].parse().map_err(|_| err("tahun rusak"))?;
            let mo: u32 = dp[1].parse().map_err(|_| err("bulan rusak"))?;
            let d: u32 = dp[2].parse().map_err(|_| err("tanggal rusak"))?;
            if civil_from_days(days_from_civil(y, mo, d)) != (y, mo, d) {
                return Err(err("tanggal tidak ada di kalender"));
            }
            Ok(format!("{y:04}-{mo:02}-{d:02}"))
        }
        "clocktime" => {
            let tp: Vec<&str> = t.split(':').collect();
            if tp.len() != 3 {
                return Err(err("format waktu: HH:MM:SS"));
            }
            let h: u32 = tp[0].parse().map_err(|_| err("jam rusak"))?;
            let mi: u32 = tp[1].parse().map_err(|_| err("menit rusak"))?;
            let se: u32 = tp[2].parse().map_err(|_| err("detik rusak"))?;
            if h > 23 || mi > 59 || se > 59 {
                return Err(err("waktu di luar rentang"));
            }
            Ok(format!("{h:02}:{mi:02}:{se:02}"))
        }
        // ---- Batch 6: rentang ----
        "numberrange" | "integerrange" | "bignumberrange" => parse_range_pair(spec, t),
        "numberrangelist" => {
            if t.is_empty() {
                return Ok(String::new());
            }
            let mut out = Vec::new();
            for item in t.split(',') {
                let item = item.trim();
                if item.contains("..") || item.contains(" - ") {
                    // Batch 15: batas min/max descriptor (Src. Port
                    // Firewall max 65535) berlaku juga per elemen
                    // daftar, bukan hanya numberrange tunggal.
                    out.push(parse_range_pair(spec, item)?);
                } else {
                    let v: i128 = item.parse().map_err(|_| err("elemen daftar rentang rusak"))?;
                    out.push(check_range(spec, v)?.to_string());
                }
            }
            Ok(out.join(","))
        }
        // ---- Batch 6: daftar multi* ----
        "multi" | "multibignumber" | "multiip6addr" | "multiipaddr" | "multimacnetwork"
        | "multinetwork" | "multinetwork6" | "multinumber" | "multinumberrange"
        | "multiraw" | "multistring" | "gridmultinumber" => parse_list(spec, input),
        "multibits" => {
            // Pilihan bit dari anak enm; kanonik daftar kunci koma.
            let child = child_spec(spec);
            if t.is_empty() {
                check_count(spec, 0)?;
                return Ok(String::new());
            }
            let mut out = Vec::new();
            for item in t.split(',') {
                out.push(parse(&child, item.trim())?);
            }
            check_count(spec, out.len())?;
            Ok(out.join(","))
        }
        "multitristate" | "multitristatearray" => {
            // Kanonik: nama=0/1 koma (flag TCP fin/syn/...). Nama polos = 1.
            let child = child_spec(spec);
            let names: Vec<String> = child.options.iter().map(|o| o.1.clone()).collect();
            if t.is_empty() {
                return Ok(String::new());
            }
            let mut out = Vec::new();
            for item in t.split(',') {
                let item = item.trim();
                let (name, val) = match item.split_once('=') {
                    Some((n, v)) => (n.trim(), v.trim()),
                    None => (item, "1"),
                };
                if !names.is_empty() && !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    return Err(err(format!("flag sah: {}", names.join(", "))));
                }
                if !matches!(val, "0" | "1") {
                    return Err(err("nilai tristate harus 0 atau 1"));
                }
                out.push(format!("{}={val}", name.to_lowercase()));
            }
            check_count(spec, out.len())?;
            Ok(out.join(","))
        }
        "set" => {
            // Kanonik bitmask; edit boleh label koma atau angka bitmask.
            if t.is_empty() || t.eq_ignore_ascii_case("(none)") {
                return Ok("0".into());
            }
            if let Ok(v) = t.parse::<i128>() {
                if v < 0 {
                    return Err(err("bitmask tidak boleh negatif"));
                }
                return Ok(v.to_string());
            }
            let mut mask: i128 = 0;
            for item in t.split(',') {
                let item = item.trim();
                // Batch 23: sisa bit tak dikenal dari display
                // "(+N)" (sentinel semua-bit Trust Store) wajib
                // ikut kembali, bukan hilang diam-diam.
                if let Some(rest) = item.strip_prefix("(+").and_then(|r| r.strip_suffix(')')) {
                    let extra: i128 = rest.parse().map_err(|_| err("sisa bit set rusak"))?;
                    if extra < 0 { return Err(err("bitmask tidak boleh negatif")); }
                    mask |= extra;
                    continue;
                }
                let (wire, _) = spec
                    .options
                    .iter()
                    .find(|(w, l)| w == item || l.eq_ignore_ascii_case(item))
                    .ok_or_else(|| {
                        err(format!(
                            "pilihan sah: {}",
                            spec.options.iter().map(|o| o.1.as_str()).collect::<Vec<_>>().join(", ")
                        ))
                    })?;
                let bit: i128 = wire.parse().map_err(|_| err("kunci set rusak"))?;
                if !(0..127).contains(&bit) {
                    return Err(err("bit set di luar rentang"));
                }
                mask |= 1i128 << bit;
            }
            Ok(mask.to_string())
        }
        "tags" => {
            if t.is_empty() {
                return Ok(String::new());
            }
            let mut out = Vec::new();
            for item in t.split(',') {
                let item = item.trim();
                let body = item.strip_prefix(['+', '-']).unwrap_or(item);
                if body.is_empty() || body.contains(char::is_whitespace) {
                    return Err(err("label tidak boleh kosong/berspasi"));
                }
                out.push(item.to_string());
            }
            Ok(out.join(","))
        }
        "stringarray" => {
            let norm = input.replace("\r\n", "\n");
            let lines: Vec<&str> = norm.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            Ok(lines.join("\n"))
        }
        "numbertable" => {
            if t.is_empty() {
                return Ok(String::new());
            }
            let mut rows = Vec::new();
            for row in t.split(';') {
                let cells: Vec<&str> = row.split(',').map(str::trim).collect();
                if cells.iter().any(|c| c.is_empty()) {
                    return Err(err("sel tabel kosong"));
                }
                // Kolom pertama numerik (kekuatan sinyal dsb).
                cells[0].parse::<f64>().map_err(|_| err("kolom pertama tabel harus angka"))?;
                rows.push(cells.join(","));
            }
            Ok(rows.join(";"))
        }
        // ---- Batch 6: teks khusus ----
        "script" => {
            let norm = input.replace("\r\n", "\n");
            if let Some(min) = spec.min {
                if (norm.chars().count() as i128) < min {
                    return Err(err(format!("minimal {min} karakter")));
                }
            }
            Ok(norm)
        }
        "raw" | "packet" => parse_hex_bytes(input),
        "hyperlink" | "message" => Ok(t.to_string()),
        "numbar" => {
            let shown = t.strip_suffix(&spec.postfix).unwrap_or(t).trim();
            let v: i128 = shown.parse().map_err(|_| err("nilai bar harus angka"))?;
            Ok((v + spec.offset).to_string())
        }
        "toggle" => {
            if let Ok(v) = t.parse::<usize>() {
                if !spec.modes.is_empty() && v >= spec.modes.len() {
                    return Err(err("mode di luar daftar"));
                }
                return Ok(v.to_string());
            }
            match spec.modes.iter().position(|m| m.eq_ignore_ascii_case(t)) {
                Some(i) => Ok(i.to_string()),
                None => Err(err(format!("mode sah: {}", spec.modes.join(", ")))),
            }
        }
        // Batch 18: union single sebagai spec elemen (Target
        // Simple Queues: network/network6/interface dinamis) —
        // elemen sah bila cocok salah satu varian anaknya,
        // dicoba berurutan; varian enm dinamis terakhir menerima
        // nama/id interface apa adanya. Tanpa anak, generik.
        "union" => {
            if spec.children.is_empty() {
                return Ok(t.to_string());
            }
            let mut last_err = err("tidak cocok varian union mana pun");
            for child in &spec.children {
                match parse(child, t) {
                    Ok(c) => return Ok(c),
                    Err(e) => last_err = e,
                }
            }
            Err(last_err)
        }
        // Struktural: tidak membawa nilai sendiri, isi dirender H-COND.
        "group" | "object" | "not" | "buttonsep" => Ok(String::new()),
        // Tipe masa depan di luar 75: generik string, tidak crash.
        _ => Ok(input.to_string()),
    }
}

/// Tampil enm/defenum: def_option, lalu label pilihan, lalu —
/// Batch 16 combo editable — nilai bebas di luar pilihan tampil
/// lewat spec anak c[] (unit/interval/fixedpoint berformat anak,
/// number apa adanya), bukan kanonik mentah yang tidak ter-parse
/// balik untuk anak berformat.
fn display_enm(spec: &FieldSpec, canonical: &str) -> String {
    if let Some((defid, defname)) = &spec.def_option {
        if canonical == defid {
            return defname.clone();
        }
    }
    if let Some((wire, label)) = spec.options.iter().find(|(wire, _)| wire == canonical) {
        // Batch 14: lubang label kosong ganda tampil sebagai
        // nilai wire-nya (lihat empty_label_holes).
        if label.is_empty() && empty_label_holes(spec) {
            return wire.clone();
        }
        return label.clone();
    }
    if !spec.options.is_empty() {
        if let Some(child) = spec.children.first() {
            return display(child, canonical);
        }
    }
    canonical.to_string()
}

/// Nilai kanonik -> teks tampil (yang dilihat & diedit pengguna).
pub fn display(spec: &FieldSpec, canonical: &str) -> String {
    for (wire, label) in &spec.specials {
        if canonical == wire {
            // Batch 15: lubang label kosong ganda di specials
            // tampil sebagai nilai wire-nya (empty_label_holes).
            if label.is_empty() && empty_special_holes(spec) {
                return wire.clone();
            }
            return label.clone();
        }
    }
    match spec.ty.as_str() {
        "opt" => match &spec.inner {
            Some(inner) if !canonical.is_empty() => display(inner, canonical),
            _ => String::new(),
        },
        "secret" | "password" => {
            if canonical.is_empty() {
                String::new()
            } else {
                "••••••••".to_string()
            }
        }
        "number" | "integer" => {
            if spec.radix == 16 {
                canonical
                    .parse::<i128>()
                    .map(|v| format!("{v:X}"))
                    .unwrap_or_else(|_| canonical.to_string())
            } else {
                canonical.to_string()
            }
        }
        "decimal" => {
            // Kelompok ribuan titik (Indonesia): 1234567 -> 1.234.567
            let neg = canonical.starts_with('-');
            let digits = canonical.trim_start_matches('-');
            let mut out = String::new();
            for (i, ch) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    out.push('.');
                }
                out.push(ch);
            }
            if neg { format!("-{out}") } else { out }
        }
        "fixedpoint" => {
            let scale = spec.scale();
            match canonical.parse::<i128>() {
                Ok(raw) => {
                    let digits = scale.to_string().len() - 1;
                    let sign = if raw < 0 { "-" } else { "" };
                    let a = raw.abs();
                    if digits == 0 {
                        format!("{sign}{}", a / scale)
                    } else {
                        format!("{sign}{}.{:0digits$}", a / scale, a % scale)
                    }
                }
                Err(_) => canonical.to_string(),
            }
        }
        "enm" | "numflag" | "defenum" => display_enm(spec, canonical),
        "netmask" => match canonical.parse::<u8>() {
            Ok(p) if p <= 32 => {
                let bits = if p == 0 { 0 } else { u32::MAX << (32 - p) };
                Ipv4Addr::from(bits).to_string()
            }
            _ => canonical.to_string(),
        },
        "interval" | "age" => canonical
            .parse::<i128>()
            .map(|v| format_duration(v, spec.scale()))
            .unwrap_or_else(|_| canonical.to_string()),
        "dateandtime" => canonical
            .parse::<i128>()
            .map(format_datetime)
            .unwrap_or_else(|_| canonical.to_string()),
        "unit" => canonical
            .parse::<i128>()
            .map(|v| format_suffixed(v, false))
            .unwrap_or_else(|_| canonical.to_string()),
        "bitrate" => canonical
            .parse::<i128>()
            .map(|v| {
                let s = format_suffixed(v, false);
                if s.chars().last().map(|c| c.is_ascii_alphabetic()).unwrap_or(false) {
                    format!("{s}bps")
                } else {
                    format!("{s}bps")
                }
            })
            .unwrap_or_else(|_| canonical.to_string()),
        "bytes" => canonical
            .parse::<i128>()
            .map(|v| format_suffixed(v, true))
            .unwrap_or_else(|_| canonical.to_string()),
        // ---- Batch 6 display ----
        "bigdecimal" => display(&alias_spec(spec, "decimal"), canonical),
        "bigfixedpoint" => display(&alias_spec(spec, "fixedpoint"), canonical),
        "biginterval" => display(&alias_spec(spec, "interval"), canonical),
        "bigunit" => display(&alias_spec(spec, "unit"), canonical),
        "bigbitrate" => display(&alias_spec(spec, "bitrate"), canonical),
        "bigbytes" => display(&alias_spec(spec, "bytes"), canonical),
        "kbytes" => canonical
            .parse::<i128>()
            .map(|v| format_suffixed(v * 1024, true))
            .unwrap_or_else(|_| canonical.to_string()),
        "as" => {
            if canonical.is_empty() { String::new() } else { format!("AS{canonical}") }
        }
        "numberrange" | "integerrange" | "bignumberrange" => {
            canonical.replace("..", " - ")
        }
        "multi" | "multibignumber" | "multiip6addr" | "multiipaddr" | "multimacnetwork"
        | "multinetwork" | "multinetwork6" | "multinumber" | "multinumberrange"
        | "multiraw" | "multistring" | "gridmultinumber" | "tags" => {
            if canonical.is_empty() {
                String::new()
            } else {
                let child = child_spec(spec);
                canonical
                    .split(',')
                    .map(|item| display(&child, item))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
        "multibits" => {
            if canonical.is_empty() {
                String::new()
            } else {
                let child = child_spec(spec);
                canonical
                    .split(',')
                    .map(|item| display(&child, item))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
        "set" => {
            let mask: i128 = canonical.parse().unwrap_or(0);
            if mask == 0 {
                return "(none)".to_string();
            }
            let labels: Vec<String> = spec
                .options
                .iter()
                .filter(|(wire, _)| {
                    wire.parse::<i128>()
                        .map(|bit| (0..127).contains(&bit) && mask & (1i128 << bit) != 0)
                        .unwrap_or(false)
                })
                .map(|(_, label)| label.clone())
                .collect();
            if labels.is_empty() {
                canonical.to_string()
            } else {
                // Batch 23: bit di luar pilihan descriptor
                // (sentinel 4294967295 = semua bit) dipertahankan
                // sebagai sisa numerik agar round-trip utuh.
                let known: i128 = spec.options.iter()
                    .filter_map(|(wire, _)| wire.parse::<i128>().ok())
                    .filter(|bit| (0..127).contains(bit))
                    .fold(0i128, |acc, bit| acc | (1i128 << bit));
                let rest = mask & !known;
                if rest == 0 {
                    labels.join(", ")
                } else {
                    format!("{}, (+{rest})", labels.join(", "))
                }
            }
        }
        "raw" | "packet" => {
            // Tampil berpasangan hex: DE AD BE EF
            let bytes: Vec<&str> = canonical
                .as_bytes()
                .chunks(2)
                .map(|c| std::str::from_utf8(c).unwrap_or(""))
                .collect();
            bytes.join(" ")
        }
        "numbar" => canonical
            .parse::<i128>()
            .map(|v| format!("{}{}", v - spec.offset, spec.postfix))
            .unwrap_or_else(|_| canonical.to_string()),
        "toggle" => canonical
            .parse::<usize>()
            .ok()
            .and_then(|i| spec.modes.get(i).cloned())
            .unwrap_or_else(|| canonical.to_string()),
        "group" | "object" | "not" | "buttonsep" => String::new(),
        _ => canonical.to_string(),
    }
}

/// Validasi kanonik yang sudah tersimpan (mis. dari router).
pub fn validate(spec: &FieldSpec, canonical: &str) -> Result<(), String> {
    if canonical.is_empty()
        && (spec.optional
            || spec.ty == "opt"
            // Enum dinamis belum dipilih dari daftar router
            // (Batch 18: termasuk yang berpilihan statis pair).
            || (matches!(spec.ty.as_str(), "enm" | "defenum")
                && (spec.options.is_empty() || spec.dynamic_values)))
    {
        return Ok(());
    }
    // Kanonik valid bila tampilannya ter-parse balik ke dirinya.
    // Secret/password tampil tersamar, jadi validasi langsung.
    // Batch 30: multi* beranak secret/password (RoMON Secrets
    // multistring) tampil tersamar per elemen, pola sama.
    let masked_child = spec.children.first()
        .map(|c| matches!(c.ty.as_str(), "secret" | "password"))
        .unwrap_or(false);
    if masked_child || matches!(spec.ty.as_str(), "secret" | "password" | "string" | "multilinestring" | "script" | "stringarray") {
        parse(spec, canonical).map(|_| ())
    } else {
        let shown = display(spec, canonical);
        match parse(spec, &shown) {
            Ok(back) if back == canonical => Ok(()),
            Ok(back) => Err(err(format!("round-trip berubah: {canonical} -> {shown} -> {back}"))),
            Err(e) => Err(e),
        }
    }
}

fn parse_hex_color(hex: &str) -> Option<egui::Color32> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 { return None; }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some(egui::Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

// ---------- Widget egui ----------

#[derive(Debug, Clone, Default)]
pub struct FieldState {
    pub buffer: String,
    pub buffer_for: String, // kanonik terakhir yang mengisi buffer
    pub revealed: bool,     // secret/password tampil polos
    pub error: Option<String>,
}

impl FieldState {
    fn sync(&mut self, spec: &FieldSpec, canonical: &str) {
        if self.buffer_for != canonical {
            self.buffer = if matches!(spec.ty.as_str(), "secret" | "password") {
                canonical.to_string()
            } else {
                display(spec, canonical)
            };
            self.buffer_for = canonical.to_string();
            self.error = None;
        }
    }
}

/// Render widget satu field inti; mengubah `canonical` hanya bila teks
/// edit valid. Mengembalikan true bila kanonik berubah. Warna mengikuti
/// visuals tema aktif (terang/gelap konsisten), error merah + tooltip.
pub fn field_widget(
    ui: &mut egui::Ui,
    salt: &str,
    spec: &FieldSpec,
    canonical: &mut String,
    state: &mut FieldState,
    read_only: bool,
    width: f32,
) -> bool {
    // opt: checkbox aktif/nonaktif + widget anak.
    if spec.ty == "opt" {
        let mut changed = false;
        ui.horizontal(|ui| {
            let mut on = !canonical.is_empty();
            if ui.add_enabled(!read_only, egui::Checkbox::new(&mut on, "")).changed() {
                *canonical = if on {
                    spec.inner
                        .as_ref()
                        .map(|i| i.default_canonical())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                state.buffer_for = "\u{1}reset".into();
                changed = true;
            }
            if on {
                if let Some(inner) = &spec.inner {
                    changed |= field_widget(ui, salt, inner, canonical, state, read_only, width - 28.0);
                }
            } else {
                ui.weak("(tidak diset)");
            }
        });
        return changed;
    }

    match spec.ty.as_str() {
        "bool" | "flag" => {
            let mut v = canonical == "yes";
            let label = if spec.ty == "flag" && !spec.hint.is_empty() {
                spec.hint.clone()
            } else {
                String::new()
            };
            if ui.add_enabled(!read_only, egui::Checkbox::new(&mut v, label)).changed() {
                *canonical = if v { "yes".into() } else { "no".into() };
                return true;
            }
            false
        }
        "enm" | "defenum" | "numflag" if !spec.options.is_empty() || spec.def_option.is_some() => {
            let mut changed = false;
            // Batch 16: combo editable (enm beranak c[]) — combo
            // untuk nilai khusus + kotak teks nilai bebas di
            // sampingnya; tanpa kotak teks angka bebas descriptor
            // tidak bisa dimasukkan sama sekali. Batch 18: pola
            // sama untuk enm pair statis+dinamis (Parent Queue
            // Tree) — kotak teks untuk nilai daftar dinamis.
            let editable = !spec.children.is_empty() || spec.dynamic_values;
            let current = display(spec, canonical);
            let combo = egui::ComboBox::from_id_salt(salt)
                .selected_text(if current.is_empty() { "(pilih)".into() } else { current })
                .width(if editable {
                    (width * 0.55).max(80.0)
                } else {
                    width.max(80.0)
                });
            ui.add_enabled_ui(!read_only, |ui| {
                combo.show_ui(ui, |ui| {
                    if let Some((defid, defname)) = &spec.def_option {
                        if ui.selectable_label(canonical == defid, defname).clicked()
                            && canonical != defid
                        {
                            *canonical = defid.clone();
                            changed = true;
                        }
                    }
                    for (wire, label) in &spec.options {
                        // Batch 14: lubang label kosong ganda di
                        // combo tampil sebagai nilai wire-nya.
                        let shown = if label.is_empty() && empty_label_holes(spec) {
                            wire.as_str()
                        } else {
                            label.as_str()
                        };
                        if ui.selectable_label(canonical == wire, shown).clicked()
                            && canonical != wire
                        {
                            *canonical = wire.clone();
                            changed = true;
                        }
                    }
                });
            });
            if changed {
                state.buffer_for = "\u{1}reset".into();
                state.error = None;
            }
            if editable {
                state.sync(spec, canonical);
                let resp = ui.add_enabled(
                    !read_only,
                    egui::TextEdit::singleline(&mut state.buffer)
                        .desired_width((width * 0.4).max(60.0)),
                );
                if resp.changed() {
                    match parse(spec, &state.buffer) {
                        Ok(c) => {
                            state.error = None;
                            if c != *canonical {
                                *canonical = c;
                                changed = true;
                            }
                        }
                        Err(e) => state.error = Some(e),
                    }
                    state.buffer_for = canonical.clone();
                }
                if let Some(e) = &state.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), "⚠")
                        .on_hover_text(e.clone());
                }
            }
            changed
        }
        // Batch 6: set = checkbox per bit dari descriptor.
        "set" if !spec.options.is_empty() => {
            let mut mask: i128 = canonical.parse().unwrap_or(0);
            let mut changed = false;
            ui.horizontal_wrapped(|ui| {
                for (wire, label) in &spec.options {
                    let Ok(bit) = wire.parse::<i128>() else { continue };
                    if !(0..127).contains(&bit) { continue; }
                    let mut on = mask & (1i128 << bit) != 0;
                    if ui.add_enabled(!read_only, egui::Checkbox::new(&mut on, label)).changed() {
                        if on { mask |= 1i128 << bit; } else { mask &= !(1i128 << bit); }
                        changed = true;
                    }
                }
            });
            if changed {
                *canonical = mask.to_string();
                state.buffer_for = "\u{1}reset".into();
                state.error = None;
            }
            changed
        }
        // Batch 6: toggle = pilihan mode segmented.
        "toggle" if !spec.modes.is_empty() => {
            let mut changed = false;
            ui.horizontal(|ui| {
                for (i, mode) in spec.modes.iter().enumerate() {
                    if ui.add_enabled(!read_only, egui::SelectableLabel::new(
                        canonical == &i.to_string(), mode)).clicked()
                        && canonical != &i.to_string()
                    {
                        *canonical = i.to_string();
                        changed = true;
                    }
                }
            });
            changed
        }
        // Batch 6: numbar = bar berwarna descriptor + nilai tampil.
        "numbar" => {
            let raw: i128 = canonical.parse().unwrap_or(0);
            let shown = raw - spec.offset;
            let max = spec.max.unwrap_or(100).max(1);
            let frac = ((shown + spec.offset) as f32 / (max + spec.offset).max(1) as f32)
                .clamp(0.0, 1.0);
            let mut color = egui::Color32::from_rgb(37, 99, 235);
            let mut label = String::new();
            for (level, name, hex) in &spec.colors {
                if shown <= *level {
                    label = name.clone();
                    if let Some(rgb) = parse_hex_color(hex) { color = rgb; }
                    break;
                }
            }
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2((width * 0.55).max(70.0), 14.0), egui::Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 3.0, ui.visuals().extreme_bg_color);
                let mut fill = rect;
                fill.set_width(rect.width() * frac);
                painter.rect_filled(fill, 3.0, color);
                painter.rect_stroke(rect, 3.0,
                    egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color));
                ui.label(format!("{}{} {}", shown, spec.postfix, label));
            });
            false
        }
        // Struktural: isi dirender H-COND, widget field-nya penanda saja.
        "group" | "object" | "not" | "buttonsep" => {
            ui.weak(match spec.ty.as_str() {
                "buttonsep" => "—",
                _ => "(grup)",
            });
            false
        }
        _ => {
            state.sync(spec, canonical);
            let mut changed = false;
            ui.horizontal(|ui| {
                let secret = matches!(spec.ty.as_str(), "secret" | "password");
                let resp = if matches!(spec.ty.as_str(), "multilinestring" | "script" | "stringarray") {
                    let rows = if spec.lines == 0 { 4 } else { spec.lines.clamp(2, 8) };
                    let mut edit = egui::TextEdit::multiline(&mut state.buffer)
                        .desired_width(width.max(80.0))
                        .desired_rows(rows);
                    if spec.mono || spec.ty == "script" {
                        edit = edit.font(egui::TextStyle::Monospace);
                    }
                    ui.add_enabled(!read_only, edit)
                } else {
                    let mut edit = egui::TextEdit::singleline(&mut state.buffer)
                        .desired_width((width - if secret { 64.0 } else if spec.postfix.is_empty() { 8.0 } else { 36.0 }).max(60.0));
                    if secret && !state.revealed {
                        edit = edit.password(true);
                    }
                    if spec.mono {
                        edit = edit.font(egui::TextStyle::Monospace);
                    }
                    ui.add_enabled(!read_only, edit)
                };
                if secret {
                    let label = if state.revealed { "Sembunyi" } else { "Lihat" };
                    if ui.small_button(label).clicked() {
                        state.revealed = !state.revealed;
                    }
                }
                if !spec.postfix.is_empty() && spec.postfix != "hex" {
                    ui.weak(&spec.postfix);
                }
                if resp.changed() {
                    // Kosong pada field optional = unset.
                    if state.buffer.trim().is_empty() && spec.optional {
                        if !canonical.is_empty() {
                            *canonical = String::new();
                            changed = true;
                        }
                        state.error = None;
                    } else {
                        match parse(spec, &state.buffer) {
                            Ok(c) => {
                                state.error = None;
                                if c != *canonical {
                                    *canonical = c;
                                    changed = true;
                                }
                            }
                            Err(e) => state.error = Some(e),
                        }
                    }
                    state.buffer_for = canonical.clone();
                }
                if let Some(e) = &state.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 38, 38), "⚠")
                        .on_hover_text(e.clone());
                }
            });
            changed
        }
    }
}

/// Baris galeri Batch 5: satu contoh kanonik per tipe inti.
pub fn gallery_rows() -> Vec<(String, FieldSpec, String)> {
    let mut rows: Vec<(String, FieldSpec, String)> = Vec::new();
    let mut push = |name: &str, spec: FieldSpec, canon: &str| {
        rows.push((name.to_string(), spec, canon.to_string()));
    };
    let mut s = FieldSpec::simple("number");
    s.min = Some(32);
    s.max = Some(4096);
    s.def = Some("1500".into());
    push("number (MTU 32..4096)", s, "1500");
    let mut s = FieldSpec::simple("number");
    s.radix = 16;
    s.postfix = "hex".into();
    s.max = Some(16_777_215);
    push("number hex (radix 16)", s, "16711680");
    push("integer", FieldSpec::simple("integer"), "-42");
    push("decimal (counter)", FieldSpec::simple("decimal"), "1234567890");
    let mut s = FieldSpec::simple("fixedpoint");
    s.scale = 1000;
    s.postfix = "ms".into();
    push("fixedpoint scale 1000", s, "12345");
    push("string", FieldSpec::simple("string"), "ether1-uplink");
    let mut s = FieldSpec::simple("multilinestring");
    s.lines = 3;
    push("multilinestring", s, "baris satu\nbaris dua");
    push("bool", FieldSpec::simple("bool"), "yes");
    let mut s = FieldSpec::simple("flag");
    s.hint = "D".into();
    push("flag (hint D)", s, "yes");
    let mut s = FieldSpec::simple("numflag");
    s.options = vec![
        ("0".into(), "stopped (S)".into()),
        ("2".into(), "running (R)".into()),
    ];
    push("numflag", s, "2");
    let mut s = FieldSpec::simple("enm");
    s.options = vec![
        ("0".into(), "simple".into()),
        ("1".into(), "icmp".into()),
        ("2".into(), "tcp-conn".into()),
    ];
    push("enm statis", s, "1");
    let mut s = FieldSpec::simple("enm");
    s.options = vec![("1".into(), "A".into()), ("28".into(), "AAAA".into())];
    push("enm map numerik", s, "28");
    let mut s = FieldSpec::simple("defenum");
    s.def_option = Some(("4294967295".into(), "none".into()));
    push("defenum (default none)", s, "4294967295");
    let mut inner = FieldSpec::simple("interval");
    inner.scale = 100;
    let mut s = FieldSpec::simple("opt");
    s.inner = Some(Box::new(inner));
    push("opt > interval", s, "150");
    let mut s = FieldSpec::simple("ipaddr");
    s.zero_invalid = true;
    push("ipaddr zeroinvalid", s, "192.168.88.1");
    push("ip6addr", FieldSpec::simple("ip6addr"), "2001:db8::1");
    push("network", FieldSpec::simple("network"), "192.168.88.0/24");
    push("network6", FieldSpec::simple("network6"), "2001:db8::/64");
    push("netmask", FieldSpec::simple("netmask"), "24");
    push("macaddr", FieldSpec::simple("macaddr"), "AA:BB:CC:DD:EE:FF");
    let mut s = FieldSpec::simple("interval");
    s.specials = vec![("4294967295".into(), "forever".into())];
    push("interval", s, "90061");
    let mut s = FieldSpec::simple("age");
    s.specials = vec![
        ("4294967294".into(), "sometime".into()),
        ("4294967295".into(), "never".into()),
    ];
    push("age", s, "3661");
    push("dateandtime (UTC)", FieldSpec::simple("dateandtime"), "1798000000");
    push("secret", FieldSpec::simple("secret"), "rahasia-contoh");
    push("password", FieldSpec::simple("password"), "kata-sandi-contoh");
    push("unit", FieldSpec::simple("unit"), "1500000");
    push("bitrate", FieldSpec::simple("bitrate"), "1000000000");
    push("bytes", FieldSpec::simple("bytes"), "1610612736");
    rows
}


/// Galeri Batch 6: satu contoh kanonik per tipe lanjutan (49 tipe).
pub fn gallery_rows_adv() -> Vec<(String, FieldSpec, String)> {
    let mut rows: Vec<(String, FieldSpec, String)> = Vec::new();
    let mut push = |name: &str, spec: FieldSpec, canon: &str| {
        rows.push((name.to_string(), spec, canon.to_string()));
    };
    let mut s = FieldSpec::simple("addr");
    s.allow = "46viD".into();
    push("addr (allow 46viD)", s, "192.168.88.1");
    push("as", FieldSpec::simple("as"), "65001");
    push("bigbitrate", FieldSpec::simple("bigbitrate"), "10000000000");
    push("bigbytes", FieldSpec::simple("bigbytes"), "1099511627776");
    push("bigdecimal", FieldSpec::simple("bigdecimal"), "1234567890123");
    let mut s = FieldSpec::simple("bigfixedpoint");
    s.scale = 1_000_000;
    s.postfix = "s".into();
    push("bigfixedpoint scale 1e6", s, "1234567");
    push("biginterval", FieldSpec::simple("biginterval"), "90061");
    push("bignumber", FieldSpec::simple("bignumber"), "18446744073709551615");
    push("bignumberrange", FieldSpec::simple("bignumberrange"), "0..4294967295");
    push("bigunit", FieldSpec::simple("bigunit"), "10000000000");
    push("buttonsep", FieldSpec::simple("buttonsep"), "");
    push("clockdate", FieldSpec::simple("clockdate"), "2026-12-16");
    push("clocktime", FieldSpec::simple("clocktime"), "05:24:01");
    let mut s = FieldSpec::simple("gridmultinumber");
    s.max_size = 32;
    s.postfix = "dBm".into();
    push("gridmultinumber", s, "10,12,14");
    push("group", FieldSpec::simple("group"), "");
    push("hyperlink", FieldSpec::simple("hyperlink"), "ether1");
    push("integerrange", FieldSpec::simple("integerrange"), "-120..120");
    push("ipaddrandport", FieldSpec::simple("ipaddrandport"), "192.168.88.1:8291");
    push("kbytes", FieldSpec::simple("kbytes"), "1536");
    push("macnetwork", FieldSpec::simple("macnetwork"), "AA:BB:CC:DD:EE:FF/48");
    push("message", FieldSpec::simple("message"), "info");
    let mut s = FieldSpec::simple("multi");
    s.children = vec![{
        let mut a = FieldSpec::simple("addr");
        a.allow = "46".into();
        a
    }];
    push("multi > addr", s, "8.8.8.8,1.1.1.1");
    push("multibignumber", FieldSpec::simple("multibignumber"), "1024,2048");
    let mut s = FieldSpec::simple("multibits");
    s.min = Some(1);
    s.max = Some(5);
    s.children = vec![{
        let mut e = FieldSpec::simple("enm");
        e.options = vec![
            ("1".into(), "unicast".into()),
            ("2".into(), "local".into()),
            ("4".into(), "anycast".into()),
        ];
        e
    }];
    push("multibits", s, "1,2");
    push("multiip6addr", FieldSpec::simple("multiip6addr"), "::1,2001:db8::1");
    push("multiipaddr", FieldSpec::simple("multiipaddr"), "192.168.88.1,192.168.88.2");
    push("multimacnetwork", FieldSpec::simple("multimacnetwork"), "AA:BB:CC:DD:EE:FF/48");
    push("multinetwork", FieldSpec::simple("multinetwork"), "192.168.88.0/24,10.0.0.0/8");
    push("multinetwork6", FieldSpec::simple("multinetwork6"), "2001:db8::/64");
    push("multinumber", FieldSpec::simple("multinumber"), "1,2,3");
    push("multinumberrange", FieldSpec::simple("multinumberrange"), "100..200,443..443");
    let mut s = FieldSpec::simple("multiraw");
    s.children = vec![FieldSpec::simple("macaddr")];
    push("multiraw > macaddr", s, "AA:BB:CC:DD:EE:FF");
    push("multistring", FieldSpec::simple("multistring"), "satu,dua");
    let mut s = FieldSpec::simple("multitristate");
    s.children = vec![{
        let mut e = FieldSpec::simple("tristate");
        e.options = ["fin", "syn", "rst", "psh", "ack", "urg", "ece", "cwr"]
            .iter()
            .enumerate()
            .map(|(i, n)| (i.to_string(), n.to_string()))
            .collect();
        e
    }];
    let tristate_children = s.children.clone();
    push("multitristate (TCP flags)", s, "fin=1,syn=0");
    let mut s2 = FieldSpec::simple("multitristatearray");
    s2.children = tristate_children;
    push("multitristatearray", s2, "syn=1");
    push("not", FieldSpec::simple("not"), "");
    let mut s = FieldSpec::simple("numbar");
    s.max = Some(30);
    s.offset = 105;
    s.postfix = "dBm".into();
    s.colors = vec![
        (5, "poor".into(), "#ff0000".into()),
        (15, "fair".into(), "#ffb20d".into()),
        (25, "good".into(), "#ffff48".into()),
        (2_147_483_647, "excellent".into(), "#42d342".into()),
    ];
    push("numbar RSRP offset 105", s, "10");
    let mut s = FieldSpec::simple("numberrange");
    s.min = Some(100);
    s.max = Some(599);
    push("numberrange 100..599", s, "200..404");
    push("numberrangelist", FieldSpec::simple("numberrangelist"), "80,443,8000..8010");
    push("numbertable", FieldSpec::simple("numbertable"), "-70,54;-80,24");
    push("object", FieldSpec::simple("object"), "");
    push("packet", FieldSpec::simple("packet"), "DEADBEEF");
    push("raw", FieldSpec::simple("raw"), "01020304");
    push("script", FieldSpec::simple("script"), ":log info \"halo\"\n:put \"selesai\"");
    let mut s = FieldSpec::simple("set");
    s.options = vec![
        ("0".into(), "MAC Address".into()),
        ("1".into(), "Client ID".into()),
        ("2".into(), "Option 82".into()),
    ];
    push("set (bitmask)", s, "3");
    push("stringarray", FieldSpec::simple("stringarray"), "ns1\nns2");
    push("tags", FieldSpec::simple("tags"), "+penting,-lama");
    push("timezone", FieldSpec::simple("timezone"), "+07:00");
    let mut s = FieldSpec::simple("toggle");
    s.modes = vec!["Simple Mode".into(), "Advanced Mode".into()];
    push("toggle", s, "1");
    push("version", FieldSpec::simple("version"), "7.25.2");
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round-trip penuh: kanonik -> tampil -> edit(parse) -> simpan ->
    /// baca balik(tampil lagi) harus identik di kedua ujung.
    fn rt(spec: &FieldSpec, canonical: &str) {
        let shown = display(spec, canonical);
        // Secret tampil tersamar: edit memakai nilai polos di buffer.
        let edit_text = if matches!(spec.ty.as_str(), "secret" | "password") {
            canonical.to_string()
        } else {
            shown.clone()
        };
        let saved = parse(spec, &edit_text)
            .unwrap_or_else(|e| panic!("{} parse '{edit_text}' gagal: {e}", spec.ty));
        assert_eq!(saved, canonical, "{} round-trip kanonik", spec.ty);
        assert_eq!(display(spec, &saved), shown, "{} round-trip tampil", spec.ty);
        validate(spec, canonical).unwrap();
    }

    #[test]
    fn roundtrip_semua_tipe_inti_galeri() {
        let rows = gallery_rows();
        let covered: Vec<&str> = rows.iter().map(|(_, s, _)| s.ty.as_str()).collect();
        for ty in CORE_TYPES {
            assert!(covered.contains(ty), "tipe {ty} belum ada contoh galeri");
        }
        for (_, spec, canon) in &rows {
            rt(spec, canon);
        }
    }

    #[test]
    fn roundtrip_varian_nilai() {
        let n = FieldSpec::simple("number");
        for c in ["0", "1", "4294967295"] {
            rt(&n, c);
        }
        let mut hex = FieldSpec::simple("number");
        hex.radix = 16;
        rt(&hex, "255");
        assert_eq!(display(&hex, "255"), "FF");
        assert_eq!(parse(&hex, "ff").unwrap(), "255");
        assert_eq!(parse(&hex, "0x10").unwrap(), "16");

        let d = FieldSpec::simple("decimal");
        rt(&d, "0");
        assert_eq!(display(&d, "1234567"), "1.234.567");
        assert_eq!(parse(&d, "1.234.567").unwrap(), "1234567");

        let mut fp = FieldSpec::simple("fixedpoint");
        fp.scale = 10;
        rt(&fp, "5"); // 0.5
        assert_eq!(display(&fp, "5"), "0.5");
        assert!(parse(&fp, "0.55").is_err());

        for ty in ["bool", "flag"] {
            rt(&FieldSpec::simple(ty), "yes");
            rt(&FieldSpec::simple(ty), "no");
        }
        rt(&FieldSpec::simple("string"), "");
        rt(&FieldSpec::simple("multilinestring"), "a\nb\nc");
        assert_eq!(
            parse(&FieldSpec::simple("multilinestring"), "a\r\nb").unwrap(),
            "a\nb"
        );
        rt(&FieldSpec::simple("secret"), "p@ss w0rd!");
        assert_eq!(display(&FieldSpec::simple("secret"), "x"), "••••••••");
    }

    #[test]
    fn roundtrip_jaringan() {
        rt(&FieldSpec::simple("ipaddr"), "0.0.0.0");
        let mut zi = FieldSpec::simple("ipaddr");
        zi.zero_invalid = true;
        assert!(parse(&zi, "0.0.0.0").is_err());
        assert!(parse(&FieldSpec::simple("ipaddr"), "999.1.1.1").is_err());
        rt(&FieldSpec::simple("ip6addr"), "::1");
        assert_eq!(parse(&FieldSpec::simple("ip6addr"), "2001:0DB8:0:0::1").unwrap(), "2001:db8::1");
        rt(&FieldSpec::simple("network"), "10.0.0.0/8");
        assert_eq!(parse(&FieldSpec::simple("network"), "10.0.0.0/255.0.0.0").unwrap(), "10.0.0.0/8");
        assert!(parse(&FieldSpec::simple("network"), "10.0.0.0/33").is_err());
        assert!(parse(&FieldSpec::simple("network"), "10.0.0.0/255.0.255.0").is_err());
        rt(&FieldSpec::simple("network6"), "::/0");
        assert!(parse(&FieldSpec::simple("network6"), "2001:db8::/129").is_err());
        rt(&FieldSpec::simple("netmask"), "0");
        rt(&FieldSpec::simple("netmask"), "32");
        assert_eq!(display(&FieldSpec::simple("netmask"), "24"), "255.255.255.0");
        assert_eq!(parse(&FieldSpec::simple("netmask"), "/24").unwrap(), "24");
        assert_eq!(parse(&FieldSpec::simple("macaddr"), "aa-bb-cc-dd-ee-ff").unwrap(), "AA:BB:CC:DD:EE:FF");
        assert_eq!(parse(&FieldSpec::simple("macaddr"), "aabbccddeeff").unwrap(), "AA:BB:CC:DD:EE:FF");
        assert!(parse(&FieldSpec::simple("macaddr"), "AA:BB:CC").is_err());
    }

    #[test]
    fn roundtrip_waktu_dan_satuan() {
        let iv = FieldSpec::simple("interval");
        rt(&iv, "0");
        assert_eq!(display(&iv, "90061"), "1d1h1m1s");
        assert_eq!(parse(&iv, "1d1h1m1s").unwrap(), "90061");
        assert_eq!(parse(&iv, "90").unwrap(), "90");
        assert_eq!(parse(&iv, "2w").unwrap(), "1209600");
        let mut iv100 = FieldSpec::simple("interval");
        iv100.scale = 100;
        rt(&iv100, "150"); // 1.50s
        assert_eq!(display(&iv100, "150"), "1.50s");
        let mut age = FieldSpec::simple("age");
        age.specials = vec![("4294967295".into(), "never".into())];
        rt(&age, "4294967295");
        assert_eq!(parse(&age, "never").unwrap(), "4294967295");

        let dt = FieldSpec::simple("dateandtime");
        rt(&dt, "0");
        assert_eq!(display(&dt, "0"), "1970-01-01 00:00:00");
        assert_eq!(parse(&dt, "2026-12-16 05:24:01").unwrap(), parse(&dt, &display(&dt, &parse(&dt, "2026-12-16 05:24:01").unwrap())).unwrap());
        assert!(parse(&dt, "2026-02-31 00:00:00").is_err());

        let unit = FieldSpec::simple("unit");
        rt(&unit, "0");
        assert_eq!(display(&unit, "1500000"), "1.5M");
        assert_eq!(parse(&unit, "512k").unwrap(), "512000");
        assert_eq!(parse(&unit, "1.5M").unwrap(), "1500000");
        let br = FieldSpec::simple("bitrate");
        assert_eq!(display(&br, "1000000000"), "1Gbps");
        rt(&br, "1000000000");
        let by = FieldSpec::simple("bytes");
        assert_eq!(display(&by, "1610612736"), "1.5GiB");
        assert_eq!(parse(&by, "1.5GiB").unwrap(), "1610612736");
        assert_eq!(parse(&by, "512KiB").unwrap(), "524288");
        rt(&by, "1024");
    }

    #[test]
    fn validasi_range_dan_enum() {
        let mut n = FieldSpec::simple("number");
        n.min = Some(32);
        n.max = Some(4096);
        assert!(parse(&n, "31").is_err());
        assert!(parse(&n, "4097").is_err());
        assert!(parse(&n, "abc").is_err());
        assert!(parse(&n, "").is_err());

        let mut e = FieldSpec::simple("enm");
        e.options = vec![("0".into(), "simple".into()), ("1".into(), "icmp".into())];
        assert_eq!(parse(&e, "icmp").unwrap(), "1");
        assert_eq!(parse(&e, "1").unwrap(), "1");
        assert!(parse(&e, "bogus").is_err());
        // Enum dinamis tanpa daftar statis: teks bebas (daftar dari router).
        assert_eq!(parse(&FieldSpec::simple("enm"), "ether1").unwrap(), "ether1");

        let mut de = FieldSpec::simple("defenum");
        de.def_option = Some(("0".into(), "all".into()));
        rt(&de, "0");
        assert_eq!(parse(&de, "all").unwrap(), "0");
        assert_eq!(parse(&de, "ether1").unwrap(), "ether1");

        // opt kosong = unset; terisi = nilai anak.
        let mut opt = FieldSpec::simple("opt");
        opt.inner = Some(Box::new(FieldSpec::simple("number")));
        assert_eq!(parse(&opt, "").unwrap(), "");
        rt(&opt, "");
        rt(&opt, "42");
    }

    #[test]
    fn spec_dari_descriptor_nyata() {
        use smi_winbox_poc::jg::parse_jg;
        let node = parse_jg("{name:'MTU',type:'number',id:'u3',def:1500,max:4096,min:32}")
            .unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.min, Some(32));
        assert_eq!(spec.max, Some(4096));
        assert_eq!(spec.default_canonical(), "1500");

        let node = parse_jg(
            "{name:'Mode',type:'enm',id:'uf',values:{type:'static',map:['simple','icmp']}}",
        )
        .unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.options, vec![("0".into(), "simple".into()), ("1".into(), "icmp".into())]);

        let node = parse_jg(
            "{name:'Type',type:'enm',id:'u96',values:{type:'static',map:{1:'A',28:'AAAA'}}}",
        )
        .unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(display(&spec, "28"), "AAAA");

        let node = parse_jg(
            "{type:'opt',c:[{name:'Lease',type:'interval',id:'u12',def:1000,min:100,scale:100}]}",
        )
        .unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.ty, "opt");
        let inner = spec.inner.as_ref().unwrap();
        assert_eq!(inner.ty, "interval");
        assert!(inner.optional);
        assert_eq!(inner.scale, 100);

        let node = parse_jg(
            "{name:'Status',type:'numflag',id:'u5',c:{0:['stopped','S'],2:['running','R']}}",
        )
        .unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(display(&spec, "2"), "running (R)");
        assert_eq!(parse(&spec, "R").unwrap(), "2");
    }
    #[test]
    fn semua_75_tipe_field_tercakup() {
        // Daftar 75 tipe field inventaris 7.25.2 (INVENTARIS-PARITAS.md).
        let inventory = [
            "addr", "age", "as", "bigbitrate", "bigbytes", "bigdecimal",
            "bigfixedpoint", "biginterval", "bignumber", "bignumberrange",
            "bigunit", "bitrate", "bool", "buttonsep", "bytes", "clockdate",
            "clocktime", "dateandtime", "decimal", "enm", "fixedpoint",
            "flag", "gridmultinumber", "group", "hyperlink", "integer",
            "integerrange", "interval", "ip6addr", "ipaddr", "ipaddrandport",
            "kbytes", "macaddr", "macnetwork", "message", "multi",
            "multibignumber", "multibits", "multiip6addr", "multiipaddr",
            "multilinestring", "multimacnetwork", "multinetwork",
            "multinetwork6", "multinumber", "multinumberrange", "multiraw",
            "multistring", "multitristate", "multitristatearray", "netmask",
            "network", "network6", "not", "numbar", "number", "numberrange",
            "numberrangelist", "numbertable", "numflag", "object", "opt",
            "packet", "password", "raw", "script", "secret", "set", "string",
            "stringarray", "tags", "timezone", "toggle", "unit", "version",
        ];
        assert_eq!(inventory.len(), 75);
        for ty in inventory {
            assert!(
                is_core(ty) || is_advanced(ty),
                "tipe inventaris {ty} belum ditangani"
            );
        }
        // Galeri inti + lanjutan membuktikan tiap tipe round-trip.
        let mut covered: Vec<String> = gallery_rows()
            .iter()
            .chain(gallery_rows_adv().iter())
            .map(|(_, s, _)| s.ty.clone())
            .collect();
        covered.sort();
        covered.dedup();
        for ty in inventory {
            assert!(covered.iter().any(|c| c == ty), "galeri belum memuat {ty}");
        }
    }

    #[test]
    fn roundtrip_semua_tipe_lanjutan_galeri() {
        let rows = gallery_rows_adv();
        assert_eq!(rows.len(), ADVANCED_TYPES.len());
        for (_, spec, canon) in &rows {
            rt(spec, canon);
        }
    }

    #[test]
    fn validasi_tipe_lanjutan() {
        // addr menghormati allow descriptor.
        let mut a = FieldSpec::simple("addr");
        a.allow = "4".into();
        assert_eq!(parse(&a, "10.0.0.1").unwrap(), "10.0.0.1");
        assert!(parse(&a, "host-name").is_err());
        assert!(parse(&a, "::1").is_err());
        a.allow = "46viD".into();
        assert_eq!(parse(&a, "router-1").unwrap(), "router-1");
        assert_eq!(parse(&FieldSpec::simple("as"), "AS65001").unwrap(), "65001");
        assert!(parse(&FieldSpec::simple("as"), "AS99999999999").is_err());
        // Rentang terbalik / di luar batas ditolak.
        assert!(parse(&FieldSpec::simple("numberrange"), "200..100").is_err());
        let mut nr = FieldSpec::simple("numberrange");
        nr.min = Some(100);
        nr.max = Some(599);
        assert!(parse(&nr, "50..100").is_err());
        assert!(parse(&nr, "100..600").is_err());
        assert_eq!(display(&nr, "200..404"), "200 - 404");
        // set: label <-> bitmask.
        let mut set = FieldSpec::simple("set");
        set.options = vec![("0".into(), "a".into()), ("2".into(), "c".into())];
        assert_eq!(parse(&set, "a, c").unwrap(), "5");
        assert_eq!(display(&set, "5"), "a, c");
        assert_eq!(display(&set, "0"), "(none)");
        assert!(parse(&set, "bogus").is_err());
        // multi: elemen rusak + batas jumlah.
        assert!(parse(&FieldSpec::simple("multiipaddr"), "10.0.0.1,bukan-ip").is_err());
        let mut mb = FieldSpec::simple("multibits");
        mb.max = Some(1);
        assert!(parse(&mb, "1,2").is_err());
        // raw/packet hex, script, clock, timezone, version, numbar.
        assert_eq!(parse(&FieldSpec::simple("raw"), "de ad:be-ef").unwrap(), "DEADBEEF");
        assert!(parse(&FieldSpec::simple("raw"), "XYZ").is_err());
        assert!(parse(&FieldSpec::simple("clockdate"), "2026-02-31").is_err());
        assert!(parse(&FieldSpec::simple("clocktime"), "24:00:00").is_err());
        assert_eq!(parse(&FieldSpec::simple("timezone"), "Asia/Jakarta").unwrap(), "Asia/Jakarta");
        assert!(parse(&FieldSpec::simple("version"), "tujuh").is_err());
        let mut nb = FieldSpec::simple("numbar");
        nb.offset = 105;
        nb.postfix = "dBm".into();
        assert_eq!(display(&nb, "10"), "-95dBm");
        assert_eq!(parse(&nb, "-95dBm").unwrap(), "10");
        // kbytes kelipatan KiB.
        assert_eq!(parse(&FieldSpec::simple("kbytes"), "1.5MiB").unwrap(), "1536");
        assert!(parse(&FieldSpec::simple("kbytes"), "100").is_err());
        // toggle mode.
        let mut tg = FieldSpec::simple("toggle");
        tg.modes = vec!["Simple Mode".into(), "Advanced Mode".into()];
        assert_eq!(parse(&tg, "Advanced Mode").unwrap(), "1");
        assert!(parse(&tg, "Mode Lain").is_err());
    }

    #[test]
    fn spec_lanjutan_dari_descriptor_nyata() {
        use smi_winbox_poc::jg::parse_jg;
        // Bentuk nyata 7.25.2: multi>addr, set static, numbar, toggle,
        // gridmultinumber, multitristate, numberrange.
        let node = parse_jg("{name:'Default DNS',type:'multi',id:'M56',c:[{type:'addr',allow:'46',req:1}]}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.children.len(), 1);
        assert_eq!(spec.children[0].allow, "46");
        assert_eq!(parse(&spec, "8.8.8.8, 1.1.1.1").unwrap(), "8.8.8.8,1.1.1.1");

        let node = parse_jg("{name:'IDs',type:'set',id:'u21',values:{type:'static',map:{0:'MAC Address',1:'Client ID',2:'Option 82'}}}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.options.len(), 3);
        assert_eq!(parse(&spec, "MAC Address, Option 82").unwrap(), "5");

        let node = parse_jg("{name:'RSRP',type:'numbar',id:'u1a',max:30,offset:105,postfix:'dBm',colors:[{color:'#ff0000',label:'poor',level:5}]}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.offset, 105);
        assert_eq!(spec.colors.len(), 1);
        assert_eq!(display(&spec, "10"), "-95dBm");

        let node = parse_jg("{name:'umode',type:'toggle',id:1001,modes:['Simple Mode','Advanced Mode']}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(spec.modes.len(), 2);

        let node = parse_jg("{name:'TCP Flags',type:'multitristate',id:'u56',maskid:'u57',max:8,c:[{type:'tristate',values:{type:'static',map:['fin','syn','rst']}}]}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(parse(&spec, "fin,syn=0").unwrap(), "fin=1,syn=0");
        assert!(parse(&spec, "bogus=1").is_err());

        let node = parse_jg("{name:'HTTP Codes',type:'multinumberrange',id:'U3d',c:[{type:'numberrange',max:599,min:100}]}").unwrap();
        let spec = spec_from_node(&node, false);
        assert_eq!(parse(&spec, "200..404").unwrap(), "200..404");
        assert!(parse(&spec, "50..60").is_err());
    }

}
