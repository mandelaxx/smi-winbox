//! Discovery neighbor MNDP + MAC connect (Batch 3, offline).
//!
//! Parser datagram MNDP (UDP 5678): header 4 byte lalu TLV
//! type/length big-endian sampai tepat akhir payload. Tipe TLV yang
//! dikenal: 1 MAC, 2-4 unpack, 5 identity, 6 request, 7 version,
//! 8 platform, 9 aggregated-size, 10 uptime (little-endian),
//! 11 software-id, 12 board, 14 ipv6-enabled, 15 address6,
//! 16 interface-name, 17 address4, 18 running, 19 ttl.
//! Tipe asing disimpan mentah, tidak pernah membuat parser gagal.
//!
//! Kejujuran status: parser + registry dedup + state machine MAC
//! connect teruji offline dengan fixture byte sintetis. Listener UDP
//! hanya berjalan bila pengguna menekan tombolnya di UI. MAC connect
//! L2 nyata BELUM terbukti tanpa perangkat fisik — state machine di
//! sini mock/offline dan dilabeli begitu di semua teks status.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

pub const MNDP_PORT: u16 = 5678;

/// Paket request discovery: header nol + TLV 6 kosong. Router pada
/// segmen yang sama membalas dengan announcement masing-masing.
pub fn build_request() -> [u8; 8] {
    [0, 0, 0, 0, 0, 6, 0, 0]
}

pub fn format_mac(mac: &[u8; 6]) -> String {
    mac.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// Terima format `AA:BB:CC:DD:EE:FF`, `AA-BB-...`, `AABB.CCDD.EEFF`,
/// dan 12 digit hex polos. Selain itu ditolak.
pub fn parse_mac(text: &str) -> Option<[u8; 6]> {
    let hex: String = text
        .trim()
        .chars()
        .filter(|c| !matches!(c, ':' | '-' | '.'))
        .collect();
    if hex.len() != 12 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut mac = [0u8; 6];
    for i in 0..6 {
        mac[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(mac)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Neighbor {
    pub mac: Option<[u8; 6]>,
    pub identity: String,
    pub version: String,
    pub platform: String,
    pub board: String,
    pub software_id: String,
    pub interface_name: String,
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
    pub uptime_secs: Option<u32>,
    pub ipv6_enabled: Option<bool>,
    pub running: Option<u8>,
    pub ttl: Option<u8>,
    pub unpack: Option<String>,
    /// TLV tak dikenal / belum dipetakan, disimpan mentah apa adanya.
    pub unknown_tlvs: Vec<(u16, Vec<u8>)>,
    pub source: Option<SocketAddr>,
    pub seen_count: u32,
    pub last_seen_tick: u64,
}

impl Neighbor {
    /// Kunci dedup: MAC bila ada; tanpa MAC pakai identity+IP;
    /// terakhir IP saja. Perangkat yang sama yang mengumumkan lewat
    /// salinan IPv4 dan IPv6 (MAC sama) menjadi satu baris.
    pub fn key(&self) -> String {
        if let Some(mac) = &self.mac {
            return format!("mac:{}", format_mac(mac));
        }
        if !self.identity.is_empty() {
            let ip = self
                .ipv4
                .map(|a| a.to_string())
                .or_else(|| self.ipv6.map(|a| a.to_string()))
                .unwrap_or_default();
            return format!("id:{}|{ip}", self.identity.to_lowercase());
        }
        if let Some(ip) = self.ipv4 {
            return format!("ip4:{ip}");
        }
        if let Some(ip) = self.ipv6 {
            return format!("ip6:{ip}");
        }
        "tanpa-identitas".to_string()
    }

    pub fn display_name(&self) -> String {
        if !self.identity.is_empty() {
            self.identity.clone()
        } else if let Some(mac) = &self.mac {
            format_mac(mac)
        } else if let Some(ip) = self.ipv4 {
            ip.to_string()
        } else {
            "(tanpa identitas)".to_string()
        }
    }

    /// Gabung announcement baru ke baris lama: field terisi menimpa,
    /// field kosong tidak menghapus data yang sudah diketahui.
    fn merge_from(&mut self, other: Neighbor) {
        if other.mac.is_some() {
            self.mac = other.mac;
        }
        for (dst, src) in [
            (&mut self.identity, other.identity),
            (&mut self.version, other.version),
            (&mut self.platform, other.platform),
            (&mut self.board, other.board),
            (&mut self.software_id, other.software_id),
            (&mut self.interface_name, other.interface_name),
        ] {
            if !src.is_empty() {
                *dst = src;
            }
        }
        if other.ipv4.is_some() {
            self.ipv4 = other.ipv4;
        }
        if other.ipv6.is_some() {
            self.ipv6 = other.ipv6;
        }
        if other.uptime_secs.is_some() {
            self.uptime_secs = other.uptime_secs;
        }
        if other.ipv6_enabled.is_some() {
            self.ipv6_enabled = other.ipv6_enabled;
        }
        if other.running.is_some() {
            self.running = other.running;
        }
        if other.ttl.is_some() {
            self.ttl = other.ttl;
        }
        if other.unpack.is_some() {
            self.unpack = other.unpack;
        }
        for tlv in other.unknown_tlvs {
            if !self.unknown_tlvs.contains(&tlv) {
                self.unknown_tlvs.push(tlv);
            }
        }
        if other.source.is_some() {
            self.source = other.source;
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Announcement {
    pub header: [u8; 4],
    /// Header nol atau TLV 6 kosong = request discovery. Announcement
    /// pertama sesudah boot juga berheader nol, jadi baris neighbor
    /// tetap dibuat bila paket membawa MAC/identity.
    pub is_request: bool,
    pub neighbor: Neighbor,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    TooShort { len: usize },
    TruncatedTlv { offset: usize },
    LengthOverflow { offset: usize, declared: usize, available: usize },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::TooShort { len } => {
                write!(f, "datagram MNDP terlalu pendek ({len} byte, header 4 byte)")
            }
            ParseError::TruncatedTlv { offset } => {
                write!(f, "TLV MNDP terpotong di offset {offset}")
            }
            ParseError::LengthOverflow { offset, declared, available } => write!(
                f,
                "TLV MNDP di offset {offset} mengaku {declared} byte, tersisa {available}"
            ),
        }
    }
}

fn text_value(value: &[u8], ty: u16, warnings: &mut Vec<String>) -> String {
    match std::str::from_utf8(value) {
        Ok(s) => s.trim_end_matches('\0').to_string(),
        Err(_) => {
            warnings.push(format!("TLV {ty} bukan UTF-8 valid, dibaca lossy"));
            String::from_utf8_lossy(value)
                .trim_end_matches('\0')
                .to_string()
        }
    }
}

/// Parse satu datagram MNDP. Toleran: TLV asing disimpan mentah,
/// TLV dikenal berpanjang salah jadi warning dan dilewati, framing
/// rusak (terpotong/byte sisa) jadi Err anggun — tidak pernah panic.
pub fn parse_mndp(data: &[u8]) -> Result<Announcement, ParseError> {
    if data.len() < 4 {
        return Err(ParseError::TooShort { len: data.len() });
    }
    let header: [u8; 4] = data[..4].try_into().unwrap();
    let mut neighbor = Neighbor::default();
    let mut warnings = Vec::new();
    let mut has_empty_request_tlv = false;
    let mut unpack_level = 0u8;

    let mut offset = 4usize;
    while offset < data.len() {
        if data.len() - offset < 4 {
            return Err(ParseError::TruncatedTlv { offset });
        }
        let ty = u16::from_be_bytes([data[offset], data[offset + 1]]);
        let len = u16::from_be_bytes([data[offset + 2], data[offset + 3]]) as usize;
        let start = offset + 4;
        if len > data.len() - start {
            return Err(ParseError::LengthOverflow {
                offset,
                declared: len,
                available: data.len() - start,
            });
        }
        let value = &data[start..start + len];
        let wrong_len = |want: usize, warnings: &mut Vec<String>| {
            warnings.push(format!(
                "TLV {ty} panjang {len}, diharapkan {want}; dilewati"
            ));
        };
        match ty {
            1 => {
                if len == 6 {
                    neighbor.mac = Some(value.try_into().unwrap());
                } else {
                    wrong_len(6, &mut warnings);
                }
            }
            2 => unpack_level = unpack_level.max(1),
            3 => unpack_level = unpack_level.max(2),
            4 => unpack_level = unpack_level.max(3),
            5 => neighbor.identity = text_value(value, ty, &mut warnings),
            6 => {
                if len == 0 {
                    has_empty_request_tlv = true;
                } else {
                    neighbor.unknown_tlvs.push((ty, value.to_vec()));
                }
            }
            7 => neighbor.version = text_value(value, ty, &mut warnings),
            8 => neighbor.platform = text_value(value, ty, &mut warnings),
            10 => {
                if len == 4 {
                    // Uptime little-endian di semua arsitektur teramati.
                    neighbor.uptime_secs =
                        Some(u32::from_le_bytes(value.try_into().unwrap()));
                } else {
                    wrong_len(4, &mut warnings);
                }
            }
            11 => neighbor.software_id = text_value(value, ty, &mut warnings),
            12 => neighbor.board = text_value(value, ty, &mut warnings),
            14 => {
                if len == 1 {
                    neighbor.ipv6_enabled = Some(value[0] != 0);
                } else {
                    wrong_len(1, &mut warnings);
                }
            }
            15 => {
                if len == 16 {
                    neighbor.ipv6 = Some(Ipv6Addr::from(
                        <[u8; 16]>::try_from(value).unwrap(),
                    ));
                } else {
                    wrong_len(16, &mut warnings);
                }
            }
            16 => neighbor.interface_name = text_value(value, ty, &mut warnings),
            17 => {
                if len == 4 {
                    neighbor.ipv4 = Some(Ipv4Addr::new(value[0], value[1], value[2], value[3]));
                } else {
                    wrong_len(4, &mut warnings);
                }
            }
            18 => {
                if len == 1 {
                    neighbor.running = Some(value[0]);
                } else {
                    wrong_len(1, &mut warnings);
                }
            }
            19 => {
                if len == 1 {
                    neighbor.ttl = Some(value[0]);
                } else {
                    wrong_len(1, &mut warnings);
                }
            }
            _ => neighbor.unknown_tlvs.push((ty, value.to_vec())),
        }
        offset = start + len;
    }
    if unpack_level > 0 {
        neighbor.unpack = Some(
            match unpack_level {
                1 => "simple",
                2 => "compress-headers",
                _ => "compress-all",
            }
            .to_string(),
        );
    }
    Ok(Announcement {
        header,
        is_request: header == [0, 0, 0, 0] || has_empty_request_tlv,
        neighbor,
        warnings,
    })
}

/// Bangun datagram announcement dari data neighbor (fixture sintetis
/// untuk test/UI contoh offline; counter header ditulis apa adanya
/// karena urutan byte-nya mengikuti CPU pengirim).
pub fn build_announcement(neighbor: &Neighbor, header: [u8; 4]) -> Vec<u8> {
    fn tlv(out: &mut Vec<u8>, ty: u16, value: &[u8]) {
        out.extend_from_slice(&ty.to_be_bytes());
        out.extend_from_slice(&(value.len() as u16).to_be_bytes());
        out.extend_from_slice(value);
    }
    let mut out = header.to_vec();
    if let Some(mac) = &neighbor.mac {
        tlv(&mut out, 1, mac);
    }
    if !neighbor.identity.is_empty() {
        tlv(&mut out, 5, neighbor.identity.as_bytes());
    }
    if !neighbor.version.is_empty() {
        tlv(&mut out, 7, neighbor.version.as_bytes());
    }
    if !neighbor.platform.is_empty() {
        tlv(&mut out, 8, neighbor.platform.as_bytes());
    }
    if let Some(uptime) = neighbor.uptime_secs {
        tlv(&mut out, 10, &uptime.to_le_bytes());
    }
    if !neighbor.software_id.is_empty() {
        tlv(&mut out, 11, neighbor.software_id.as_bytes());
    }
    if !neighbor.board.is_empty() {
        tlv(&mut out, 12, neighbor.board.as_bytes());
    }
    if let Some(enabled) = neighbor.ipv6_enabled {
        tlv(&mut out, 14, &[enabled as u8]);
    }
    if let Some(ip6) = neighbor.ipv6 {
        tlv(&mut out, 15, &ip6.octets());
    }
    if !neighbor.interface_name.is_empty() {
        tlv(&mut out, 16, neighbor.interface_name.as_bytes());
    }
    if let Some(ip4) = neighbor.ipv4 {
        tlv(&mut out, 17, &ip4.octets());
    }
    if let Some(running) = neighbor.running {
        tlv(&mut out, 18, &[running]);
    }
    if let Some(ttl) = neighbor.ttl {
        tlv(&mut out, 19, &[ttl]);
    }
    for (ty, value) in &neighbor.unknown_tlvs {
        tlv(&mut out, *ty, value);
    }
    out
}

/// Fixture byte sintetis untuk contoh offline + test: tiga perangkat,
/// perangkat pertama mengumumkan dua kali (salinan IPv4 lalu IPv6)
/// sehingga hasil dedup yang benar adalah 3 baris dari 4 datagram.
/// Semua alamat/identitas contoh, bukan perangkat nyata.
pub fn synthetic_fixtures() -> Vec<Vec<u8>> {
    let pertama_v4 = Neighbor {
        mac: Some([0x4C, 0x5E, 0x0C, 0x01, 0x02, 0x03]),
        identity: "Contoh-Router-A".into(),
        version: "7.25.2 (stable)".into(),
        platform: "MikroTik".into(),
        board: "RB5009UG+S+".into(),
        software_id: "ABCD-1234".into(),
        interface_name: "ether1".into(),
        ipv4: Some(Ipv4Addr::new(192, 168, 88, 1)),
        uptime_secs: Some(86_400),
        ipv6_enabled: Some(true),
        ttl: Some(30),
        ..Default::default()
    };
    let pertama_v6 = Neighbor {
        mac: pertama_v4.mac,
        identity: pertama_v4.identity.clone(),
        version: pertama_v4.version.clone(),
        ipv6: Some(Ipv6Addr::new(0xfe80, 0, 0, 0, 0x4e5e, 0x0cff, 0xfe01, 0x0203)),
        ..Default::default()
    };
    let kedua = Neighbor {
        mac: Some([0x4C, 0x5E, 0x0C, 0x04, 0x05, 0x06]),
        identity: "Contoh-Router-B".into(),
        version: "6.49.23 (long-term)".into(),
        platform: "MikroTik".into(),
        board: "hEX".into(),
        interface_name: "ether2".into(),
        ipv4: Some(Ipv4Addr::new(192, 168, 88, 2)),
        uptime_secs: Some(3_600),
        ..Default::default()
    };
    let ketiga_tanpa_ip = Neighbor {
        mac: Some([0x4C, 0x5E, 0x0C, 0x07, 0x08, 0x09]),
        identity: "Contoh-Tanpa-IP".into(),
        version: "7.19.6 (stable)".into(),
        board: "hAP ax2".into(),
        ..Default::default()
    };
    vec![
        build_announcement(&pertama_v4, [1, 0, 0, 0]),
        build_announcement(&pertama_v6, [1, 0, 0, 0]),
        build_announcement(&kedua, [2, 0, 0, 0]),
        build_announcement(&ketiga_tanpa_ip, [3, 0, 0, 0]),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IngestOutcome {
    Added,
    Updated,
    /// Paket request murni tanpa MAC/identity: bukan baris neighbor.
    IgnoredRequest,
}

/// Daftar perangkat hasil discovery dengan dedup identitas.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    pub devices: Vec<Neighbor>,
    tick: u64,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ingest(
        &mut self,
        announcement: Announcement,
        source: Option<SocketAddr>,
    ) -> IngestOutcome {
        let mut incoming = announcement.neighbor;
        if incoming.mac.is_none()
            && incoming.identity.is_empty()
            && incoming.ipv4.is_none()
            && incoming.ipv6.is_none()
        {
            return IngestOutcome::IgnoredRequest;
        }
        if incoming.source.is_none() {
            incoming.source = source;
        }
        // Sumber UDP mengisi IP bila TLV alamat tidak ada.
        if incoming.ipv4.is_none() {
            if let Some(SocketAddr::V4(addr)) = incoming.source {
                incoming.ipv4 = Some(*addr.ip());
            }
        }
        self.tick += 1;
        let key = incoming.key();
        if let Some(existing) = self.devices.iter_mut().find(|d| d.key() == key) {
            existing.merge_from(incoming);
            existing.seen_count += 1;
            existing.last_seen_tick = self.tick;
            IngestOutcome::Updated
        } else {
            incoming.seen_count = 1;
            incoming.last_seen_tick = self.tick;
            self.devices.push(incoming);
            IngestOutcome::Added
        }
    }

    pub fn ingest_bytes(
        &mut self,
        data: &[u8],
        source: Option<SocketAddr>,
    ) -> Result<IngestOutcome, ParseError> {
        let announcement = parse_mndp(data)?;
        Ok(self.ingest(announcement, source))
    }

    /// Buang baris yang tidak terlihat lagi selama `max_age` ingest.
    pub fn expire(&mut self, max_age: u64) -> usize {
        let before = self.devices.len();
        let now = self.tick;
        self.devices
            .retain(|d| now.saturating_sub(d.last_seen_tick) <= max_age);
        before - self.devices.len()
    }

    pub fn sorted(&self) -> Vec<&Neighbor> {
        let mut rows: Vec<&Neighbor> = self.devices.iter().collect();
        rows.sort_by(|a, b| {
            a.display_name()
                .to_lowercase()
                .cmp(&b.display_name().to_lowercase())
                .then_with(|| a.key().cmp(&b.key()))
        });
        rows
    }

    pub fn find(&self, key: &str) -> Option<&Neighbor> {
        self.devices.iter().find(|d| d.key() == key)
    }
}

/// Listener MNDP nyata (UDP 5678). Hanya dibuat atas perintah
/// pengguna dari UI; mengirim satu request broadcast lalu menerima
/// announcement sampai dihentikan. Tidak login, tidak mengubah
/// konfigurasi perangkat mana pun.
pub struct Discovery {
    rx: mpsc::Receiver<Result<(Vec<u8>, SocketAddr), String>>,
    stop: Arc<AtomicBool>,
}

impl Discovery {
    pub fn start() -> Result<Self, String> {
        let socket = UdpSocket::bind(("0.0.0.0", MNDP_PORT))
            .map_err(|e| format!("bind UDP {MNDP_PORT} gagal: {e}"))?;
        socket
            .set_broadcast(true)
            .map_err(|e| format!("set broadcast gagal: {e}"))?;
        socket
            .set_read_timeout(Some(Duration::from_millis(500)))
            .map_err(|e| format!("set timeout gagal: {e}"))?;
        socket
            .send_to(&build_request(), ("255.255.255.255", MNDP_PORT))
            .map_err(|e| format!("kirim request discovery gagal: {e}"))?;
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            while !stop_thread.load(Ordering::Relaxed) {
                match socket.recv_from(&mut buf) {
                    Ok((len, addr)) => {
                        if tx.send(Ok((buf[..len].to_vec(), addr))).is_err() {
                            break;
                        }
                    }
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            || e.kind() == std::io::ErrorKind::TimedOut => {}
                    Err(e) => {
                        let _ = tx.send(Err(format!("terima MNDP gagal: {e}")));
                        break;
                    }
                }
            }
        });
        Ok(Self { rx, stop })
    }

    /// Ambil semua datagram yang sudah masuk ke registry.
    /// Mengembalikan (jumlah datagram diproses, pesan error bila ada).
    pub fn poll(&self, registry: &mut Registry) -> (usize, Option<String>) {
        let mut processed = 0;
        loop {
            match self.rx.try_recv() {
                Ok(Ok((data, addr))) => {
                    let _ = registry.ingest_bytes(&data, Some(addr));
                    processed += 1;
                }
                Ok(Err(e)) => return (processed, Some(e)),
                Err(_) => return (processed, None),
            }
        }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Alamat tersimpan turunan neighbor (tanpa kredensial apa pun).
#[derive(Debug, Clone, PartialEq)]
pub struct SavedAddress {
    pub name: String,
    /// IPv4 bila ada; bila tidak, MAC untuk MAC connect.
    pub host: String,
    pub mac: Option<String>,
    pub note: String,
}

pub fn saved_address(neighbor: &Neighbor) -> SavedAddress {
    let mac = neighbor.mac.as_ref().map(format_mac);
    let host = neighbor
        .ipv4
        .map(|ip| ip.to_string())
        .or_else(|| mac.clone())
        .unwrap_or_default();
    let mut note_parts = vec!["dari neighbor discovery".to_string()];
    if !neighbor.board.is_empty() {
        note_parts.push(neighbor.board.clone());
    }
    if !neighbor.version.is_empty() {
        note_parts.push(neighbor.version.clone());
    }
    if let Some(mac) = &mac {
        note_parts.push(format!("MAC {mac}"));
    }
    SavedAddress {
        name: neighbor.display_name(),
        host,
        mac,
        note: note_parts.join(" · "),
    }
}

// ---------- MAC connect: state machine mock/offline ----------

#[derive(Debug, Clone, PartialEq)]
pub enum MacState {
    Idle,
    /// Mencari perangkat tujuan di segmen lokal (mock).
    Resolving { mac: [u8; 6] },
    /// Tahap jabat tangan sesi L2 (mock), step 1..=2.
    Handshake { mac: [u8; 6], step: u8 },
    ConnectedMock { mac: [u8; 6] },
    Failed { mac: Option<[u8; 6]>, reason: String },
}

/// State machine MAC connect offline. Menggerakkan tahap yang sama
/// seperti jalur L2 nyata nanti (resolve -> handshake -> terhubung)
/// tetapi tidak mengirim frame apa pun: L2 nyata belum terbukti
/// tanpa perangkat fisik, dan teks status selalu menyebut mock.
#[derive(Debug, Clone)]
pub struct MacConnect {
    pub state: MacState,
    pub log: Vec<String>,
}

impl Default for MacConnect {
    fn default() -> Self {
        Self { state: MacState::Idle, log: Vec::new() }
    }
}

impl MacConnect {
    pub fn begin(&mut self, mac_text: &str) -> Result<(), String> {
        let mac = parse_mac(mac_text)
            .ok_or_else(|| format!("MAC '{mac_text}' tidak valid (format AA:BB:CC:DD:EE:FF)"))?;
        self.state = MacState::Resolving { mac };
        self.log.push(format!(
            "MAC connect {}: resolve perangkat di segmen lokal (mock/offline)",
            format_mac(&mac)
        ));
        Ok(())
    }

    /// Maju satu tahap. `peer_accepts` meniru jawaban perangkat pada
    /// tahap handshake terakhir; false = ditolak/timeout (mock).
    pub fn tick(&mut self, peer_accepts: bool) {
        self.state = match self.state.clone() {
            MacState::Resolving { mac } => {
                self.log.push(format!(
                    "MAC connect {}: perangkat menjawab resolve (mock), mulai handshake sesi L2 (mock)",
                    format_mac(&mac)
                ));
                MacState::Handshake { mac, step: 1 }
            }
            MacState::Handshake { mac, step: 1 } => {
                self.log.push(
                    "MAC connect: tantangan autentikasi sesi diterima (mock)".to_string(),
                );
                MacState::Handshake { mac, step: 2 }
            }
            MacState::Handshake { mac, .. } => {
                if peer_accepts {
                    self.log.push(format!(
                        "MAC connect {}: TERHUBUNG (mock/offline — L2 nyata belum terbukti tanpa perangkat)",
                        format_mac(&mac)
                    ));
                    MacState::ConnectedMock { mac }
                } else {
                    self.log.push(format!(
                        "MAC connect {}: ditolak/timeout (mock)",
                        format_mac(&mac)
                    ));
                    MacState::Failed {
                        mac: Some(mac),
                        reason: "perangkat tidak menjawab handshake (mock)".to_string(),
                    }
                }
            }
            other => other,
        };
    }

    pub fn cancel(&mut self) {
        if !matches!(self.state, MacState::Idle) {
            self.log.push("MAC connect dibatalkan pengguna.".to_string());
        }
        self.state = MacState::Idle;
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.state,
            MacState::Resolving { .. } | MacState::Handshake { .. }
        )
    }

    pub fn status_text(&self) -> String {
        match &self.state {
            MacState::Idle => "MAC connect: siap (mock/offline)".to_string(),
            MacState::Resolving { mac } => {
                format!("MAC connect {}: resolve… (mock)", format_mac(mac))
            }
            MacState::Handshake { mac, step } => format!(
                "MAC connect {}: handshake tahap {step}/2… (mock)",
                format_mac(mac)
            ),
            MacState::ConnectedMock { mac } => format!(
                "MAC connect {}: terhubung (mock/offline — L2 nyata belum terbukti)",
                format_mac(mac)
            ),
            MacState::Failed { reason, .. } => format!("MAC connect gagal: {reason}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_full() -> Vec<u8> {
        synthetic_fixtures().remove(0)
    }

    #[test]
    fn parse_fixture_sintetis_semua_field() {
        let ann = parse_mndp(&fixture_full()).unwrap();
        assert!(!ann.is_request);
        assert!(ann.warnings.is_empty(), "{:?}", ann.warnings);
        let n = &ann.neighbor;
        assert_eq!(n.mac, Some([0x4C, 0x5E, 0x0C, 0x01, 0x02, 0x03]));
        assert_eq!(n.identity, "Contoh-Router-A");
        assert_eq!(n.version, "7.25.2 (stable)");
        assert_eq!(n.platform, "MikroTik");
        assert_eq!(n.board, "RB5009UG+S+");
        assert_eq!(n.software_id, "ABCD-1234");
        assert_eq!(n.interface_name, "ether1");
        assert_eq!(n.ipv4, Some(Ipv4Addr::new(192, 168, 88, 1)));
        assert_eq!(n.uptime_secs, Some(86_400));
        assert_eq!(n.ipv6_enabled, Some(true));
        assert_eq!(n.ttl, Some(30));
    }

    #[test]
    fn request_discovery_bentuk_dan_deteksi() {
        assert_eq!(build_request(), [0, 0, 0, 0, 0, 6, 0, 0]);
        let ann = parse_mndp(&build_request()).unwrap();
        assert!(ann.is_request);
        let mut reg = Registry::new();
        assert_eq!(
            reg.ingest(ann, None),
            IngestOutcome::IgnoredRequest,
            "request murni bukan baris neighbor"
        );
        assert!(reg.devices.is_empty());
    }

    #[test]
    fn tlv_asing_disimpan_dan_panjang_salah_jadi_warning() {
        let mut data = vec![9, 0, 0, 0];
        // TLV masa depan 0x77, TLV 1 berpanjang salah, identity valid.
        data.extend_from_slice(&0x0077u16.to_be_bytes());
        data.extend_from_slice(&3u16.to_be_bytes());
        data.extend_from_slice(&[1, 2, 3]);
        data.extend_from_slice(&1u16.to_be_bytes());
        data.extend_from_slice(&2u16.to_be_bytes());
        data.extend_from_slice(&[0xAA, 0xBB]);
        data.extend_from_slice(&5u16.to_be_bytes());
        data.extend_from_slice(&4u16.to_be_bytes());
        data.extend_from_slice(b"Uji1");
        let ann = parse_mndp(&data).unwrap();
        assert_eq!(ann.neighbor.identity, "Uji1");
        assert_eq!(ann.neighbor.mac, None);
        assert_eq!(ann.neighbor.unknown_tlvs, vec![(0x77, vec![1, 2, 3])]);
        assert_eq!(ann.warnings.len(), 1);
    }

    #[test]
    fn framing_rusak_err_anggun_tidak_panic() {
        assert_eq!(
            parse_mndp(&[0, 0, 0]),
            Err(ParseError::TooShort { len: 3 })
        );
        // Byte sisa sesudah header.
        assert_eq!(
            parse_mndp(&[0, 0, 0, 0, 0xFF]),
            Err(ParseError::TruncatedTlv { offset: 4 })
        );
        // TLV mengaku lebih panjang dari payload.
        let mut data = vec![1, 0, 0, 0];
        data.extend_from_slice(&5u16.to_be_bytes());
        data.extend_from_slice(&100u16.to_be_bytes());
        data.extend_from_slice(b"abc");
        assert!(matches!(
            parse_mndp(&data),
            Err(ParseError::LengthOverflow { declared: 100, available: 3, .. })
        ));
        // Input acak tidak pernah panic.
        let mut seed = 0x1234_5678u32;
        for _ in 0..500 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let len = (seed % 64) as usize;
            let bytes: Vec<u8> = (0..len)
                .map(|i| ((seed >> (i % 24)) & 0xFF) as u8)
                .collect();
            let _ = parse_mndp(&bytes);
        }
    }

    #[test]
    fn dedup_salinan_ipv4_ipv6_perangkat_sama_satu_baris() {
        let mut reg = Registry::new();
        let outcomes: Vec<IngestOutcome> = synthetic_fixtures()
            .iter()
            .map(|f| reg.ingest_bytes(f, None).unwrap())
            .collect();
        assert_eq!(
            outcomes,
            vec![
                IngestOutcome::Added,
                IngestOutcome::Updated,
                IngestOutcome::Added,
                IngestOutcome::Added
            ]
        );
        assert_eq!(reg.devices.len(), 3, "4 datagram -> 3 perangkat");
        let a = reg.find("mac:4C:5E:0C:01:02:03").unwrap();
        assert_eq!(a.seen_count, 2);
        assert_eq!(a.ipv4, Some(Ipv4Addr::new(192, 168, 88, 1)));
        assert!(a.ipv6.is_some(), "IPv6 dari salinan kedua tergabung");
        assert_eq!(a.board, "RB5009UG+S+", "field lama tidak terhapus");
    }

    #[test]
    fn dedup_identity_sama_mac_beda_tetap_beda_baris() {
        let mut reg = Registry::new();
        for last in [0x11u8, 0x22] {
            let n = Neighbor {
                mac: Some([0x4C, 0x5E, 0x0C, 0, 0, last]),
                identity: "Nama-Sama".into(),
                ipv4: Some(Ipv4Addr::new(10, 0, 0, last)),
                ..Default::default()
            };
            reg.ingest_bytes(&build_announcement(&n, [1, 0, 0, 0]), None)
                .unwrap();
        }
        assert_eq!(reg.devices.len(), 2);
        // Tanpa MAC: identity+IP sama memperbarui baris yang sama.
        let tanpa_mac = Neighbor {
            identity: "Tanpa-MAC".into(),
            ipv4: Some(Ipv4Addr::new(10, 0, 0, 99)),
            version: "7.25.2".into(),
            ..Default::default()
        };
        reg.ingest_bytes(&build_announcement(&tanpa_mac, [1, 0, 0, 0]), None)
            .unwrap();
        let mut versi_baru = tanpa_mac.clone();
        versi_baru.version = "7.26".into();
        let outcome = reg
            .ingest_bytes(&build_announcement(&versi_baru, [2, 0, 0, 0]), None)
            .unwrap();
        assert_eq!(outcome, IngestOutcome::Updated);
        assert_eq!(reg.devices.len(), 3);
    }

    #[test]
    fn expire_membuang_baris_basi() {
        let mut reg = Registry::new();
        for f in synthetic_fixtures() {
            reg.ingest_bytes(&f, None).unwrap();
        }
        // Segarkan hanya perangkat B beberapa kali.
        let b = synthetic_fixtures().remove(2);
        for _ in 0..5 {
            reg.ingest_bytes(&b, None).unwrap();
        }
        assert_eq!(reg.expire(2), 2, "A dan Tanpa-IP basi dibuang");
        assert_eq!(reg.devices.len(), 1);
        assert_eq!(reg.devices[0].identity, "Contoh-Router-B");
    }

    #[test]
    fn parse_mac_semua_format_dan_penolakan() {
        let want = Some([0x4C, 0x5E, 0x0C, 0x01, 0x02, 0x03]);
        assert_eq!(parse_mac("4C:5E:0C:01:02:03"), want);
        assert_eq!(parse_mac("4c-5e-0c-01-02-03"), want);
        assert_eq!(parse_mac("4c5e.0c01.0203"), want);
        assert_eq!(parse_mac("4C5E0C010203"), want);
        assert_eq!(parse_mac("4C:5E:0C:01:02"), None);
        assert_eq!(parse_mac("bukan-mac-ini"), None);
        assert_eq!(parse_mac(""), None);
        assert_eq!(format_mac(&want.unwrap()), "4C:5E:0C:01:02:03");
    }

    #[test]
    fn mac_connect_state_machine_sukses_gagal_batal() {
        let mut mc = MacConnect::default();
        assert!(mc.begin("bukan mac").is_err());
        assert_eq!(mc.state, MacState::Idle);
        mc.begin("4C:5E:0C:07:08:09").unwrap();
        assert!(mc.is_busy());
        mc.tick(true);
        assert!(matches!(mc.state, MacState::Handshake { step: 1, .. }));
        mc.tick(true);
        assert!(matches!(mc.state, MacState::Handshake { step: 2, .. }));
        mc.tick(true);
        assert!(matches!(mc.state, MacState::ConnectedMock { .. }));
        assert!(mc.status_text().contains("mock"));
        assert!(mc.log.iter().all(|l| !l.contains("nyata terhubung")));

        let mut gagal = MacConnect::default();
        gagal.begin("4C:5E:0C:07:08:09").unwrap();
        gagal.tick(true);
        gagal.tick(true);
        gagal.tick(false);
        assert!(matches!(gagal.state, MacState::Failed { .. }));

        let mut batal = MacConnect::default();
        batal.begin("4C:5E:0C:07:08:09").unwrap();
        batal.cancel();
        assert_eq!(batal.state, MacState::Idle);
        batal.tick(true);
        assert_eq!(batal.state, MacState::Idle, "tick sesudah batal diam");
    }

    #[test]
    fn simpan_alamat_dari_neighbor() {
        let mut reg = Registry::new();
        for f in synthetic_fixtures() {
            reg.ingest_bytes(&f, None).unwrap();
        }
        let a = saved_address(reg.find("mac:4C:5E:0C:01:02:03").unwrap());
        assert_eq!(a.name, "Contoh-Router-A");
        assert_eq!(a.host, "192.168.88.1", "IPv4 didahulukan");
        assert_eq!(a.mac.as_deref(), Some("4C:5E:0C:01:02:03"));
        assert!(a.note.contains("RB5009UG+S+"));
        let tanpa_ip = saved_address(reg.find("mac:4C:5E:0C:07:08:09").unwrap());
        assert_eq!(tanpa_ip.host, "4C:5E:0C:07:08:09", "tanpa IP host = MAC");
    }

    #[test]
    fn roundtrip_build_parse() {
        let original = Neighbor {
            mac: Some([0x00, 0x0C, 0x42, 0xAA, 0xBB, 0xCC]),
            identity: "Roundtrip".into(),
            version: "7.25.2".into(),
            board: "CCR2116".into(),
            ipv4: Some(Ipv4Addr::new(172, 16, 0, 1)),
            ipv6: Some(Ipv6Addr::LOCALHOST),
            uptime_secs: Some(123_456),
            running: Some(0x01),
            unknown_tlvs: vec![(0x77, vec![9, 9])],
            ..Default::default()
        };
        let ann = parse_mndp(&build_announcement(&original, [7, 0, 0, 0])).unwrap();
        assert_eq!(ann.neighbor.mac, original.mac);
        assert_eq!(ann.neighbor.identity, original.identity);
        assert_eq!(ann.neighbor.ipv4, original.ipv4);
        assert_eq!(ann.neighbor.ipv6, original.ipv6);
        assert_eq!(ann.neighbor.uptime_secs, original.uptime_secs);
        assert_eq!(ann.neighbor.running, original.running);
        assert_eq!(ann.neighbor.unknown_tlvs, original.unknown_tlvs);
    }
}
