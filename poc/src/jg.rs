//! Parser descriptor .jg yang toleran total.
//! Format .jg: literal mirip JavaScript (key tanpa kutip, string kutip
//! tunggal) yang dikirim router per versi RouterOS.
//!
//! Prinsip dinamis lintas versi (perintah Del): nol menu/field hardcode.
//! Tipe node/field tak dikenal (masa depan) di-skip + dicatat sebagai
//! peringatan, tidak pernah crash/relog. Input rusak mengembalikan Err
//! yang bisa ditangani, bukan panic.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Jg {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Array(Vec<Jg>),
    Object(Vec<(String, Jg)>),
}

impl Jg {
    pub fn get(&self, key: &str) -> Option<&Jg> {
        match self {
            Jg::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Jg::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&[Jg]> {
        match self {
            Jg::Array(a) => Some(a),
            _ => None,
        }
    }
}

pub struct JgParser<'a> {
    data: &'a [u8],
    pos: usize,
    depth: usize,
}

const MAX_DEPTH: usize = 200;

impl<'a> JgParser<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { data: text.as_bytes(), pos: 0, depth: 0 }
    }
    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }
    pub fn parse(&mut self) -> Result<Jg, String> {
        let v = self.value()?;
        self.skip_ws();
        Ok(v)
    }
    fn value(&mut self) -> Result<Jg, String> {
        self.skip_ws();
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err("kedalaman nesting descriptor berlebihan".into());
        }
        let r = match self.peek() {
            Some(b'[') => self.array(),
            Some(b'{') => self.object(),
            Some(b'\'') | Some(b'"') => self.string().map(Jg::Str),
            Some(b't') | Some(b'f') => self.boolean(),
            Some(b'n') => {
                self.expect_word("null")?;
                Ok(Jg::Null)
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.number(),
            Some(c) => Err(format!("karakter tak terduga 0x{c:02x} di posisi {}", self.pos)),
            None => Err("descriptor terpotong (EOF)".into()),
        };
        self.depth -= 1;
        r
    }
    fn expect_word(&mut self, w: &str) -> Result<(), String> {
        if self.data[self.pos..].starts_with(w.as_bytes()) {
            self.pos += w.len();
            Ok(())
        } else {
            Err(format!("diharapkan {w} di posisi {}", self.pos))
        }
    }
    fn boolean(&mut self) -> Result<Jg, String> {
        if self.data[self.pos..].starts_with(b"true") {
            self.pos += 4;
            Ok(Jg::Bool(true))
        } else if self.data[self.pos..].starts_with(b"false") {
            self.pos += 5;
            Ok(Jg::Bool(false))
        } else {
            Err(format!("boolean rusak di posisi {}", self.pos))
        }
    }
    fn number(&mut self) -> Result<Jg, String> {
        let start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E')) {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.data[start..self.pos]).unwrap_or("");
        s.parse::<f64>().map(Jg::Num).map_err(|_| format!("angka rusak: {s}"))
    }
    fn string(&mut self) -> Result<String, String> {
        let quote = self.peek().unwrap();
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err("string descriptor tidak tertutup".into()),
                Some(c) if c == quote => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.peek() {
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        Some(b'r') => out.push('\r'),
                        Some(c) => out.push(c as char),
                        None => return Err("escape terpotong".into()),
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    // Salin satu char UTF-8 utuh.
                    let rest = &self.data[self.pos..];
                    let s = std::str::from_utf8(rest).unwrap_or("");
                    let ch = s.chars().next().ok_or("UTF-8 rusak di descriptor")?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
    }
    fn key(&mut self) -> Result<String, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'\'') | Some(b'"') => self.string(),
            Some(c) if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' => {
                let start = self.pos;
                while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'_' || c == b'$') {
                    self.pos += 1;
                }
                Ok(String::from_utf8_lossy(&self.data[start..self.pos]).into_owned())
            }
            _ => Err(format!("key objek rusak di posisi {}", self.pos)),
        }
    }
    fn array(&mut self) -> Result<Jg, String> {
        self.pos += 1; // [
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Jg::Array(items));
                }
                Some(b',') => {
                    self.pos += 1;
                }
                None => return Err("array descriptor terpotong".into()),
                _ => items.push(self.value()?),
            }
        }
    }
    fn object(&mut self) -> Result<Jg, String> {
        self.pos += 1; // {
        let mut pairs = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Jg::Object(pairs));
                }
                Some(b',') => {
                    self.pos += 1;
                }
                None => return Err("objek descriptor terpotong".into()),
                _ => {
                    let k = self.key()?;
                    self.skip_ws();
                    if self.peek() != Some(b':') {
                        return Err(format!("diharapkan ':' sesudah key {k}"));
                    }
                    self.pos += 1;
                    let v = self.value()?;
                    pairs.push((k, v));
                }
            }
        }
    }
}

pub fn parse_jg(text: &str) -> Result<Jg, String> {
    JgParser::new(text).parse()
}

/// Tipe node/field yang dikenal renderer generik saat ini.
/// Di luar daftar ini = tipe masa depan: di-skip + log, bukan crash.
/// 141+ tipe descriptor terobservasi lintas ROS 6.49/7.19/7.25.
pub const KNOWN_TYPES: &[&str] = &[
    "about", "action", "active", "addon", "addr", "age",
    "alias", "arch", "as", "autoset", "bigbitchangerate", "bigbitrate",
    "bigbytes", "bigchangerate", "bigdecimal", "bigfixedpoint", "biginterval", "bignumber",
    "bignumberrange", "bigunit", "bitmap", "bitrate", "board", "bool",
    "buttonsep", "bytes", "changerate", "clockdate", "clocktime", "columnalias",
    "comment", "community", "concat", "cond", "contextmenu", "date",
    "dateandtime", "daughterboard", "decimal", "deck", "defenum", "doit",
    "dynamic", "enable", "enm", "enmbools", "enumfilter", "file",
    "filter", "fixedpoint", "flag", "graph", "graphbox", "grid",
    "gridcell", "gridmultinumber", "group", "hyperlink", "integer", "integerrange",
    "interval", "invalid", "ip6addr", "ipaddr", "ipaddrandport", "item",
    "kbytes", "label", "lookup", "macaddr", "macnetwork", "map",
    "message", "multi", "multibignumber", "multibits", "multiip6addr", "multiipaddr",
    "multilinestring", "multimacnetwork", "multinetwork", "multinetwork6", "multinumber", "multinumberrange",
    "multiraw", "multistring", "multitristate", "multitristatearray", "multituple", "netmask",
    "network", "network6", "networkmap", "not", "numarrayany", "numbar",
    "number", "numberlist", "numberrange", "numberrangelist", "numbertable", "numflag",
    "object", "objtype", "offsetenum", "opt", "or", "packet",
    "pair", "password", "prefix", "preset", "query", "queryenum",
    "quickset", "raw", "remapenum", "script", "secret", "separator",
    "set", "setup", "slot", "slotenum", "static", "status",
    "statusbar", "string", "stringarray", "supportmsgid", "syscap", "tab",
    "table", "tag", "tags", "termopen", "timezone", "toggle",
    "toolbar", "tristate", "tuple", "union", "unit", "version",
    "winbox",
    "color", "duration", "memo", "range", "text", "time",
];

#[derive(Debug, Default)]
pub struct DescriptorStats {
    pub menus: usize,
    pub forms: usize,
    pub fields: usize,
    pub types_seen: BTreeSet<String>,
    pub unknown_types: BTreeSet<String>,
    pub warnings: Vec<String>,
}

/// Jalan rekursif atas descriptor: hitung menu/form/field, catat tipe asing.
pub fn analyze(root: &Jg) -> DescriptorStats {
    let mut st = DescriptorStats::default();
    fn walk(node: &Jg, st: &mut DescriptorStats, is_top: bool) {
        match node {
            Jg::Array(items) => {
                for it in items {
                    walk(it, st, is_top);
                }
            }
            Jg::Object(_) => {
                let ty = node.get("type").and_then(|t| t.as_str());
                if let Some(t) = ty {
                    st.types_seen.insert(t.to_string());
                    if !KNOWN_TYPES.contains(&t) {
                        st.unknown_types.insert(t.to_string());
                        st.warnings.push(format!(
                            "tipe descriptor tak dikenal '{t}' di-skip (degradasi anggun)"
                        ));
                    }
                    match t {
                        "item" | "query" | "action" | "map" | "doit" | "setup" | "alias" | "termopen" => st.forms += 1,
                        _ => {
                            if node.get("id").is_some() && node.get("name").is_some() {
                                st.fields += 1;
                            }
                        }
                    }
                } else if is_top && node.get("name").is_some() && node.get("group").is_some() {
                    st.menus += 1;
                }
                for key in ["c", "request", "panes", "views", "model", "status"] {
                    if let Some(child) = node.get(key) {
                        walk(child, st, false);
                    }
                }
                if let Some(vals) = node.get("values") {
                    walk(vals, st, false);
                }
            }
            _ => {}
        }
    }
    walk(root, &mut st, true);
    st
}
