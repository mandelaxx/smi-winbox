//! Codec pesan M2 (TLV 3-namespace) protokol WinBox port 8291.
//! Ditulis clean-room dari spesifikasi terbuka PROTOCOL.md
//! (subixonfire/winbox-terminal-protocol, MIT).
//!
//! Toleransi masa depan: tipe TLV tak dikenal tidak membuat parser panik;
//! entri yang sudah terbaca dikembalikan beserta peringatan (degradasi anggun).

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    U8(u8),
    U32(u32),
    U64(u64),
    Str(String),
    Raw(Vec<u8>),
    Msg(Vec<Entry>),
    U32Array(Vec<u32>),
    StrArray(Vec<String>),
    MsgArray(Vec<Vec<Entry>>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// Kunci penuh: (namespace << 16) | key_id
    pub key: u32,
    pub value: Value,
}

pub const SYS_TO: u32 = 0xFF0001;
pub const SYS_FROM: u32 = 0xFF0002;
pub const SYS_REQUEST: u32 = 0xFF0005;
pub const SYS_REQID: u32 = 0xFF0006;
pub const SYS_CMD: u32 = 0xFF0007;
pub const SYS_STATUS: u32 = 0xFF0008;
pub const SESSION_ID: u32 = 0xFE0001;

pub fn user_key(id: u32) -> u32 {
    id & 0xFFFF
}

fn header(key: u32, ty: u8, out: &mut Vec<u8>) {
    out.push((key & 0xFF) as u8);
    out.push(((key >> 8) & 0xFF) as u8);
    out.push(((key >> 16) & 0xFF) as u8);
    out.push(ty);
}

fn encode_len_prefixed(key: u32, small_ty: u8, large_ty: u8, data: &[u8], out: &mut Vec<u8>) {
    if data.len() <= 0xFF {
        header(key, small_ty, out);
        out.push(data.len() as u8);
    } else {
        header(key, large_ty, out);
        out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    }
    out.extend_from_slice(data);
}

pub fn encode_entries(entries: &[Entry], out: &mut Vec<u8>) {
    for e in entries {
        match &e.value {
            Value::Bool(b) => header(e.key, if *b { 0x01 } else { 0x00 }, out),
            Value::U8(v) => {
                header(e.key, 0x09, out);
                out.push(*v);
            }
            Value::U32(v) => {
                header(e.key, 0x08, out);
                out.extend_from_slice(&v.to_le_bytes());
            }
            Value::U64(v) => {
                header(e.key, 0x10, out);
                out.extend_from_slice(&v.to_le_bytes());
            }
            Value::Str(s) => encode_len_prefixed(e.key, 0x21, 0x20, s.as_bytes(), out),
            Value::Raw(d) => encode_len_prefixed(e.key, 0x31, 0x30, d, out),
            Value::Msg(inner) => {
                let mut body = b"M2".to_vec();
                encode_entries(inner, &mut body);
                encode_len_prefixed(e.key, 0x29, 0x28, &body, out);
            }
            Value::U32Array(vals) => {
                header(e.key, 0x88, out);
                out.extend_from_slice(&(vals.len() as u16).to_le_bytes());
                for v in vals {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            Value::StrArray(vals) => {
                header(e.key, 0xA0, out);
                out.extend_from_slice(&(vals.len() as u16).to_le_bytes());
                for s in vals {
                    out.extend_from_slice(&(s.len() as u16).to_le_bytes());
                    out.extend_from_slice(s.as_bytes());
                }
            }
            Value::MsgArray(msgs) => {
                header(e.key, 0xA8, out);
                out.extend_from_slice(&(msgs.len() as u16).to_le_bytes());
                for m in msgs {
                    let mut body = b"M2".to_vec();
                    encode_entries(m, &mut body);
                    out.extend_from_slice(&(body.len() as u16).to_le_bytes());
                    out.extend_from_slice(&body);
                }
            }
        }
    }
}

pub fn encode_message(entries: &[Entry]) -> Vec<u8> {
    let mut out = b"M2".to_vec();
    encode_entries(entries, &mut out);
    out
}

#[derive(Debug, Default)]
pub struct ParseOutcome {
    pub entries: Vec<Entry>,
    /// Peringatan degradasi anggun (tipe tak dikenal, terpotong, dll).
    pub warnings: Vec<String>,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.pos + n > self.data.len() {
            return None;
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|s| s[0])
    }
    fn u16le(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_le_bytes([s[0], s[1]]))
    }
    fn len_prefixed(&mut self, small: bool) -> Option<&'a [u8]> {
        let len = if small {
            self.u8()? as usize
        } else {
            self.u16le()? as usize
        };
        self.take(len)
    }
}

pub fn parse_message(data: &[u8]) -> ParseOutcome {
    let mut out = ParseOutcome::default();
    if data.len() < 2 || &data[0..2] != b"M2" {
        out.warnings.push("header M2 tidak ditemukan".into());
        return out;
    }
    parse_entries(&data[2..], &mut out);
    out
}

fn parse_entries(data: &[u8], out: &mut ParseOutcome) {
    let mut r = Reader { data, pos: 0 };
    loop {
        let Some(h) = r.take(4) else {
            if r.pos != data.len() {
                out.warnings.push("sisa byte terpotong di ekor pesan".into());
            }
            return;
        };
        let key = (h[0] as u32) | ((h[1] as u32) << 8) | ((h[2] as u32) << 16);
        let ty = h[3];
        let value = match ty {
            0x00 => Some(Value::Bool(false)),
            0x01 => Some(Value::Bool(true)),
            0x09 => r.u8().map(Value::U8),
            0x08 => r
                .take(4)
                .map(|s| Value::U32(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))),
            0x10 => r.take(8).map(|s| {
                let mut b = [0u8; 8];
                b.copy_from_slice(s);
                Value::U64(u64::from_le_bytes(b))
            }),
            0x21 | 0x20 => r
                .len_prefixed(ty == 0x21)
                .map(|s| Value::Str(String::from_utf8_lossy(s).into_owned())),
            0x31 | 0x30 => r.len_prefixed(ty == 0x31).map(|s| Value::Raw(s.to_vec())),
            0x29 | 0x28 => r.len_prefixed(ty == 0x29).map(|s| {
                let inner = parse_message(s);
                out.warnings.extend(inner.warnings);
                Value::Msg(inner.entries)
            }),
            0x88 => {
                let n = r.u16le().map(|v| v as usize);
                n.and_then(|n| {
                    let mut vals = Vec::with_capacity(n);
                    for _ in 0..n {
                        let s = r.take(4)?;
                        vals.push(u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
                    }
                    Some(Value::U32Array(vals))
                })
            }
            0xA0 => {
                let n = r.u16le().map(|v| v as usize);
                n.and_then(|n| {
                    let mut vals = Vec::with_capacity(n);
                    for _ in 0..n {
                        let s = r.len_prefixed(false)?;
                        vals.push(String::from_utf8_lossy(s).into_owned());
                    }
                    Some(Value::StrArray(vals))
                })
            }
            0xA8 => {
                let n = r.u16le().map(|v| v as usize);
                n.and_then(|n| {
                    let mut vals = Vec::with_capacity(n);
                    for _ in 0..n {
                        let s = r.len_prefixed(false)?;
                        let inner = parse_message(s);
                        out.warnings.extend(inner.warnings);
                        vals.push(inner.entries);
                    }
                    Some(Value::MsgArray(vals))
                })
            }
            _ => {
                // Tipe masa depan yang belum dikenal: panjangnya tidak bisa
                // ditebak, jadi berhenti di sini TANPA panik/crash. Entri
                // sebelumnya tetap valid (degradasi anggun, bukan relog).
                out.warnings.push(format!(
                    "tipe TLV tak dikenal 0x{ty:02x} pada kunci 0x{key:06x}; sisa pesan di-skip"
                ));
                return;
            }
        };
        match value {
            Some(v) => out.entries.push(Entry { key, value: v }),
            None => {
                out.warnings
                    .push(format!("nilai terpotong pada kunci 0x{key:06x} tipe 0x{ty:02x}"));
                return;
            }
        }
    }
}

impl ParseOutcome {
    pub fn get(&self, key: u32) -> Option<&Value> {
        self.entries.iter().find(|e| e.key == key).map(|e| &e.value)
    }
}
