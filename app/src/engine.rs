//! Engine form + sesi (Batch 6 + Batch 2 bagian offline).
//!
//! Batch 6: state machine doit/query/action/setup/termopen/alias di
//! atas data mock berlabel jujur — streaming query mulai/berhenti,
//! wizard setup per tab descriptor, terminal mock. Belum ada router
//! nyata: hasil mock tidak pernah diklaim sebagai data router.
//!
//! Batch 2 offline: engine sesi M2 melawan mock server lokal
//! (handshake EC-SRP5 + frame terenkripsi + request/response M2 dari
//! crate poc) dan engine CRUD map/item melawan store in-memory mock
//! (add/edit/remove/enable/comment/move, apply/cancel, undo dialog).
//! Auto-reconnect backoff teruji deterministik. Login router nyata
//! menunggu kredensial/target uji dari pemilik — modul ini tidak
//! pernah menghubungi router mana pun atas inisiatif sendiri;
//! `SessionEngine::connect` hanya dipanggil UI/test dengan alamat
//! yang diberikan eksplisit (mock lokal di UI saat ini).

use smi_winbox_poc::frame::{
    decode_encrypted_payload, encode_encrypted_frame, read_frame, TAG_ENCRYPTED,
};
use smi_winbox_poc::m2::{
    encode_message, parse_message, user_key, Entry, ParseOutcome, Value, SYS_CMD,
    SYS_FROM, SYS_REQID, SYS_REQUEST, SYS_STATUS, SYS_TO,
};
use smi_winbox_poc::srp::{ClientAuth, ServerAuth, SessionKeys};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// ================= CRUD map/item (store in-memory mock) =================

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub id: u64,
    pub values: BTreeMap<String, String>,
    pub disabled: bool,
    pub comment: String,
}

/// Store mock berlabel: meniru perilaku map router (urutan baris
/// berarti, enable/comment/move) tanpa menyentuh router.
#[derive(Debug, Clone, Default)]
pub struct MapStore {
    pub rows: Vec<Row>,
    next_id: u64,
    undo_stack: Vec<Vec<Row>>,
    pub audit: Vec<String>,
}

impl MapStore {
    pub fn new() -> Self {
        Self { rows: Vec::new(), next_id: 1, undo_stack: Vec::new(), audit: Vec::new() }
    }

    /// Seed baris contoh mock dari nilai default field form.
    pub fn seeded(defaults: &BTreeMap<String, String>, count: usize) -> Self {
        let mut store = Self::new();
        for i in 0..count {
            let mut values = defaults.clone();
            // Variasikan nilai pertama agar baris contoh bisa dibedakan.
            if let Some((_, v)) = values.iter_mut().next() {
                if v.is_empty() {
                    *v = format!("mock-{}", i + 1);
                } else if v.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(n) = v.parse::<i128>() {
                        *v = (n + i as i128).to_string();
                    }
                } else {
                    *v = format!("{v}-{}", i + 1);
                }
            }
            store.insert_raw(values, i == count.saturating_sub(1) && count > 1, String::new());
        }
        store.audit.push(format!("seed {count} baris mock (bukan data router)"));
        store
    }

    fn snapshot(&mut self) {
        self.undo_stack.push(self.rows.clone());
        if self.undo_stack.len() > 50 {
            self.undo_stack.remove(0);
        }
    }

    fn insert_raw(
        &mut self,
        values: BTreeMap<String, String>,
        disabled: bool,
        comment: String,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.rows.push(Row { id, values, disabled, comment });
        id
    }

    pub fn add(&mut self, values: BTreeMap<String, String>) -> u64 {
        self.snapshot();
        let id = self.insert_raw(values, false, String::new());
        self.audit.push(format!("add baris mock #{id}"));
        id
    }

    pub fn edit(&mut self, id: u64, values: BTreeMap<String, String>) -> bool {
        if !self.rows.iter().any(|r| r.id == id) {
            return false;
        }
        self.snapshot();
        if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
            row.values = values;
        }
        self.audit.push(format!("edit baris mock #{id}"));
        true
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.rows.len();
        self.snapshot();
        self.rows.retain(|r| r.id != id);
        if self.rows.len() == before {
            self.undo_stack.pop();
            return false;
        }
        self.audit.push(format!("remove baris mock #{id}"));
        true
    }

    pub fn set_disabled(&mut self, id: u64, disabled: bool) -> bool {
        if !self.rows.iter().any(|r| r.id == id) {
            return false;
        }
        self.snapshot();
        if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
            row.disabled = disabled;
        }
        self.audit.push(format!(
            "{} baris mock #{id}",
            if disabled { "disable" } else { "enable" }
        ));
        true
    }

    pub fn set_comment(&mut self, id: u64, comment: String) -> bool {
        if !self.rows.iter().any(|r| r.id == id) {
            return false;
        }
        self.snapshot();
        if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
            row.comment = comment;
        }
        self.audit.push(format!("comment baris mock #{id}"));
        true
    }

    /// Pindah baris ke indeks tujuan (urutan rule berarti di router).
    pub fn move_to(&mut self, id: u64, target: usize) -> bool {
        let Some(pos) = self.rows.iter().position(|r| r.id == id) else {
            return false;
        };
        let target = target.min(self.rows.len() - 1);
        if pos == target {
            return true;
        }
        self.snapshot();
        let row = self.rows.remove(pos);
        self.rows.insert(target, row);
        self.audit.push(format!("move baris mock #{id} ke posisi {target}"));
        true
    }

    pub fn move_up(&mut self, id: u64) -> bool {
        match self.rows.iter().position(|r| r.id == id) {
            Some(0) | None => false,
            Some(pos) => self.move_to(id, pos - 1),
        }
    }

    pub fn move_down(&mut self, id: u64) -> bool {
        match self.rows.iter().position(|r| r.id == id) {
            Some(pos) if pos + 1 < self.rows.len() => self.move_to(id, pos + 1),
            _ => false,
        }
    }

    /// Undo perubahan terakhir (dialog/CRUD). False bila tidak ada.
    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(rows) => {
                self.rows = rows;
                self.audit.push("undo perubahan mock terakhir".into());
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
}

/// Dialog edit map/item: draft terpisah, Apply menulis, Cancel
/// membuang tanpa mengubah store (undo dialog).
#[derive(Debug, Clone, PartialEq)]
pub enum DialogMode {
    Add,
    Edit(u64),
}

#[derive(Debug, Clone)]
pub struct EditDialog {
    pub mode: DialogMode,
    pub draft: BTreeMap<String, String>,
    pub original: BTreeMap<String, String>,
    pub comment: String,
    pub disabled: bool,
}

impl EditDialog {
    pub fn add(defaults: BTreeMap<String, String>) -> Self {
        Self {
            mode: DialogMode::Add,
            draft: defaults.clone(),
            original: defaults,
            comment: String::new(),
            disabled: false,
        }
    }

    pub fn edit(row: &Row) -> Self {
        Self {
            mode: DialogMode::Edit(row.id),
            draft: row.values.clone(),
            original: row.values.clone(),
            comment: row.comment.clone(),
            disabled: row.disabled,
        }
    }

    pub fn dirty(&self) -> bool {
        self.draft != self.original
    }

    /// Terapkan ke store; mengembalikan id baris hasil.
    pub fn apply(&self, store: &mut MapStore) -> u64 {
        match self.mode {
            DialogMode::Add => {
                let id = store.add(self.draft.clone());
                if !self.comment.is_empty() {
                    store.set_comment(id, self.comment.clone());
                }
                if self.disabled {
                    store.set_disabled(id, true);
                }
                id
            }
            DialogMode::Edit(id) => {
                store.edit(id, self.draft.clone());
                store.set_comment(id, self.comment.clone());
                store.set_disabled(id, self.disabled);
                id
            }
        }
    }
    // Cancel = buang dialog; store tidak pernah disentuh.
}

/// Item singleton: apply/cancel atas nilai form.
#[derive(Debug, Clone, Default)]
pub struct ItemStore {
    pub committed: BTreeMap<String, String>,
    undo_stack: Vec<BTreeMap<String, String>>,
    pub audit: Vec<String>,
}

impl ItemStore {
    pub fn new(initial: BTreeMap<String, String>) -> Self {
        Self { committed: initial, undo_stack: Vec::new(), audit: Vec::new() }
    }
    pub fn apply(&mut self, values: BTreeMap<String, String>) {
        self.undo_stack.push(self.committed.clone());
        self.committed = values;
        self.audit.push("apply item mock".into());
    }
    pub fn undo(&mut self) -> bool {
        match self.undo_stack.pop() {
            Some(prev) => {
                self.committed = prev;
                self.audit.push("undo item mock".into());
                true
            }
            None => false,
        }
    }
}

// ================= Engine form doit/query/action/setup/term =================

#[derive(Debug, Clone, PartialEq)]
pub enum DoitState {
    Idle,
    AwaitingConfirm,
    Done(String),
    Cancelled,
}

/// doit: aksi sekali jalan + konfirmasi (confirm descriptor).
#[derive(Debug, Clone)]
pub struct DoitEngine {
    pub state: DoitState,
    pub log: Vec<String>,
}

impl Default for DoitEngine {
    fn default() -> Self {
        Self { state: DoitState::Idle, log: Vec::new() }
    }
}

impl DoitEngine {
    pub fn request(&mut self) {
        self.state = DoitState::AwaitingConfirm;
    }
    pub fn confirm(&mut self, title: &str) {
        if self.state == DoitState::AwaitingConfirm {
            let msg = format!("'{title}' dijalankan (mock — belum ke router nyata)");
            self.log.push(msg.clone());
            self.state = DoitState::Done(msg);
        }
    }
    pub fn cancel(&mut self) {
        self.state = DoitState::Cancelled;
        self.log.push("doit dibatalkan pengguna".into());
    }
}

/// query: hasil streaming live mock (ping/torch/scan/monitor).
/// tick() menghasilkan baris deterministik dari nama kolom form.
#[derive(Debug, Clone)]
pub struct QueryEngine {
    pub running: bool,
    pub rows: Vec<Vec<String>>,
    pub tick_count: u64,
    pub columns: Vec<String>,
}

impl QueryEngine {
    pub fn new(columns: Vec<String>) -> Self {
        Self { running: false, rows: Vec::new(), tick_count: 0, columns }
    }
    pub fn start(&mut self) {
        self.running = true;
    }
    pub fn stop(&mut self) {
        self.running = false;
    }
    /// Satu putaran stream mock; no-op bila berhenti (tanpa bocor).
    pub fn tick(&mut self) -> usize {
        if !self.running {
            return 0;
        }
        self.tick_count += 1;
        let n = self.tick_count;
        let row: Vec<String> = self
            .columns
            .iter()
            .enumerate()
            .map(|(i, col)| mock_cell(col, n, i))
            .collect();
        self.rows.push(row);
        if self.rows.len() > 500 {
            self.rows.remove(0);
        }
        1
    }
}

fn mock_cell(column: &str, tick: u64, idx: usize) -> String {
    let lower = column.to_lowercase();
    if lower.contains("time") || lower.contains("rtt") || lower.contains("ms") {
        format!("{}ms", 8 + (tick * 7 + idx as u64 * 3) % 40)
    } else if lower.contains("addr") || lower.contains("host") || lower.contains("ip") {
        format!("192.168.88.{}", 10 + tick % 200)
    } else if lower.contains("rate") || lower.contains("bps") || lower.contains("speed") {
        format!("{}Mbps", 10 + (tick * 13) % 900)
    } else if lower.contains("status") || lower.contains("state") {
        "bound".into()
    } else if lower.contains("name") || lower.contains("interface") {
        format!("mock-if{}", tick % 8 + 1)
    } else {
        format!("mock-{}-{}", idx, tick)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActionState {
    Idle,
    Running { progress: u8 },
    Done(String),
    Cancelled,
}

/// action: aksi berparameter + hasil, bisa dibatalkan di tengah.
#[derive(Debug, Clone)]
pub struct ActionEngine {
    pub state: ActionState,
    pub log: Vec<String>,
}

impl Default for ActionEngine {
    fn default() -> Self {
        Self { state: ActionState::Idle, log: Vec::new() }
    }
}

impl ActionEngine {
    pub fn start(&mut self) {
        self.state = ActionState::Running { progress: 0 };
    }
    pub fn tick(&mut self, title: &str) {
        if let ActionState::Running { progress } = self.state {
            let next = progress.saturating_add(25);
            if next >= 100 {
                let msg = format!("'{title}' selesai (hasil mock)");
                self.log.push(msg.clone());
                self.state = ActionState::Done(msg);
            } else {
                self.state = ActionState::Running { progress: next };
            }
        }
    }
    pub fn cancel(&mut self) {
        if matches!(self.state, ActionState::Running { .. }) {
            self.state = ActionState::Cancelled;
            self.log.push("action dibatalkan (cancelcmd mock)".into());
        }
    }
}

/// setup: wizard langkah per tab descriptor.
#[derive(Debug, Clone)]
pub struct SetupWizard {
    pub steps: Vec<String>,
    pub current: usize,
    pub finished: bool,
    pub cancelled: bool,
    pub log: Vec<String>,
}

impl SetupWizard {
    pub fn new(steps: Vec<String>) -> Self {
        let steps = if steps.is_empty() { vec!["Umum".into()] } else { steps };
        Self { steps, current: 0, finished: false, cancelled: false, log: Vec::new() }
    }
    pub fn is_last(&self) -> bool {
        self.current + 1 >= self.steps.len()
    }
    /// Maju; di langkah terakhir berarti Finish.
    pub fn next(&mut self) {
        if self.finished || self.cancelled {
            return;
        }
        if self.is_last() {
            self.finished = true;
            self.log.push("wizard setup selesai (mock — belum diterapkan ke router)".into());
        } else {
            self.current += 1;
        }
    }
    pub fn back(&mut self) {
        self.current = self.current.saturating_sub(1);
        self.finished = false;
    }
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.log.push("wizard setup dibatalkan".into());
    }
}

/// termopen/alias: terminal mock tertanam.
#[derive(Debug, Clone)]
pub struct TerminalEngine {
    pub open: bool,
    pub lines: Vec<String>,
}

impl Default for TerminalEngine {
    fn default() -> Self {
        Self {
            open: false,
            lines: vec![
                "SMI WinBox Terminal (mock lokal — belum terhubung router nyata)".into(),
                "Ketik 'help'. Terminal M2 nyata aktif sesudah login terbukti.".into(),
            ],
        }
    }
}

impl TerminalEngine {
    pub fn open(&mut self) {
        self.open = true;
    }
    pub fn close(&mut self) {
        self.open = false;
    }
    pub fn input(&mut self, cmd: &str) {
        let cmd = cmd.trim();
        if cmd.is_empty() {
            return;
        }
        self.lines.push(format!("> {cmd}"));
        self.lines.push(match cmd {
            "help" => "perintah mock: help, version, quit".into(),
            "version" => "SMI WinBox Rust (mock terminal)".into(),
            "quit" => {
                self.open = false;
                "terminal mock ditutup".into()
            }
            _ => format!("(mock) '{cmd}' akan dikirim via terminal M2 sesudah login terbukti"),
        });
        if self.lines.len() > 300 {
            self.lines.drain(0..self.lines.len() - 300);
        }
    }
}

// ================= Sesi M2 + mock server lokal =================

/// Backoff auto-reconnect deterministik: 1,2,4,... maks 30 detik.
#[derive(Debug, Clone, PartialEq)]
pub struct Backoff {
    pub attempt: u32,
    pub base: Duration,
    pub max: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Self { attempt: 0, base: Duration::from_secs(1), max: Duration::from_secs(30) }
    }
}

impl Backoff {
    pub fn next_delay(&mut self) -> Duration {
        self.attempt += 1;
        let shift = (self.attempt - 1).min(10);
        (self.base * (1u32 << shift)).min(self.max)
    }
    pub fn reset(&mut self) {
        self.attempt = 0;
    }
    pub fn peek_delay(&self) -> Duration {
        let shift = self.attempt.min(10);
        (self.base * (1u32 << shift)).min(self.max)
    }
}

fn e(key: u32, value: Value) -> Entry {
    Entry { key, value }
}

fn read_exact_frame(sock: &mut TcpStream) -> std::io::Result<(u8, Vec<u8>)> {
    let mut wire = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = sock.read(&mut chunk)?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "koneksi mock tertutup",
            ));
        }
        wire.extend_from_slice(&chunk[..n]);
        if let Some((tag, payload, _)) = read_frame(&wire) {
            return Ok((tag, payload));
        }
    }
}

fn read_auth_msg(sock: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut head = [0u8; 2];
    sock.read_exact(&mut head)?;
    let mut body = vec![0u8; head[0] as usize];
    sock.read_exact(&mut body)?;
    Ok(body)
}

/// Mock router lokal untuk uji sesi: handshake EC-SRP5, lalu melayani
/// request M2 terenkripsi berulang (info + CRUD mock). BUKAN router
/// produksi; hanya mendengar di alamat yang diberikan pemanggil
/// (UI/test memakai 127.0.0.1 port acak).
pub struct MockServer {
    pub addr: std::net::SocketAddr,
    store: Arc<Mutex<MapStore>>,
}

impl MockServer {
    pub fn start(username: &str, password: &str) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let store = Arc::new(Mutex::new(MapStore::new()));
        let store_thread = store.clone();
        let username = username.to_string();
        let password = password.to_string();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut sock) = stream else { continue };
                let store = store_thread.clone();
                let username = username.clone();
                let password = password.clone();
                std::thread::spawn(move || {
                    let _ = serve_mock(&mut sock, &username, &password, &store);
                });
            }
        });
        Ok(Self { addr, store })
    }

    pub fn rows(&self) -> Vec<Row> {
        self.store.lock().map(|s| s.rows.clone()).unwrap_or_default()
    }
}

fn serve_mock(
    sock: &mut TcpStream,
    username: &str,
    password: &str,
    store: &Arc<Mutex<MapStore>>,
) -> std::io::Result<()> {
    // 1. hello klien: username\0 + pub_a + parity
    let hello = read_auth_msg(sock)?;
    let nul = hello.iter().position(|b| *b == 0).unwrap_or(0);
    let user = String::from_utf8_lossy(&hello[..nul]).into_owned();
    if user != username || hello.len() < nul + 34 {
        return Ok(());
    }
    let pub_a: [u8; 32] = hello[nul + 1..nul + 33].try_into().unwrap();
    let parity_a = hello[nul + 33];
    // 2. challenge
    let server = ServerAuth::new(username, password, [0x88; 32], [0x99; 16]);
    let (pub_b, parity_b, salt) = server.challenge();
    let mut chal = pub_b.to_vec();
    chal.push(parity_b);
    chal.extend_from_slice(&salt);
    let mut out = vec![chal.len() as u8, 0x06];
    out.extend_from_slice(&chal);
    sock.write_all(&out)?;
    // 3. konfirmasi klien (password salah = tutup tanpa konfirmasi)
    let client_cc_vec = read_auth_msg(sock)?;
    if client_cc_vec.len() != 32 {
        return Ok(());
    }
    let client_cc: [u8; 32] = client_cc_vec.try_into().unwrap();
    let Some((server_cc, keys)) = server.verify(&pub_a, parity_a, &client_cc) else {
        return Ok(());
    };
    let mut out = vec![32u8, 0x06];
    out.extend_from_slice(&server_cc);
    sock.write_all(&out)?;
    // 4. request M2 terenkripsi berulang sampai klien menutup.
    loop {
        let (tag, payload) = match read_exact_frame(sock) {
            Ok(v) => v,
            Err(_) => return Ok(()),
        };
        if tag != TAG_ENCRYPTED {
            return Ok(());
        }
        let Some(plain) = decode_encrypted_payload(&payload, &keys.recv_aes, &keys.recv_hmac)
        else {
            return Ok(());
        };
        let req = parse_message(&plain);
        let resp = mock_respond(&req, store);
        let wire = encode_encrypted_frame(&resp, &keys.send_aes, &keys.send_hmac, &[0x42; 16]);
        sock.write_all(&wire)?;
    }
}

/// Pemetaan cmd mock (bukan klaim pemetaan handler router nyata):
/// 7=info, 1=list, 2=add, 3=edit, 4=remove, 5=enable/disable.
fn mock_respond(req: &ParseOutcome, store: &Arc<Mutex<MapStore>>) -> Vec<u8> {
    let cmd = match req.get(SYS_CMD) {
        Some(Value::U8(c)) => *c,
        _ => 0,
    };
    let get_str = |id: u32| match req.get(user_key(id)) {
        Some(Value::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let mut entries = vec![
        e(SYS_TO, Value::U32Array(vec![0, 1])),
        e(SYS_FROM, Value::U32Array(vec![13, 4])),
        e(SYS_STATUS, Value::U8(0)),
    ];
    let mut guard = store.lock().unwrap();
    match cmd {
        7 => {
            entries.push(e(0xFF001C, Value::StrArray(vec!["msg-proxy-7.25.2".into()])));
            entries.push(e(user_key(1), Value::Str("7.25.2 (stable) mock".into())));
        }
        1 => {
            let names: Vec<String> = guard
                .rows
                .iter()
                .map(|r| {
                    r.values
                        .values()
                        .next()
                        .cloned()
                        .unwrap_or_else(|| format!("#{}", r.id))
                })
                .collect();
            entries.push(e(user_key(1), Value::StrArray(names)));
            entries.push(e(user_key(2), Value::U32(guard.rows.len() as u32)));
        }
        2 => {
            let mut values = BTreeMap::new();
            values.insert("name".to_string(), get_str(1));
            let id = guard.add(values);
            entries.push(e(user_key(1), Value::U32(id as u32)));
        }
        3 => {
            let id = match req.get(user_key(1)) {
                Some(Value::U32(v)) => *v as u64,
                _ => 0,
            };
            let mut values = BTreeMap::new();
            values.insert("name".to_string(), get_str(2));
            let ok = guard.edit(id, values);
            entries.push(e(user_key(1), Value::Bool(ok)));
        }
        4 => {
            let id = match req.get(user_key(1)) {
                Some(Value::U32(v)) => *v as u64,
                _ => 0,
            };
            let ok = guard.remove(id);
            entries.push(e(user_key(1), Value::Bool(ok)));
        }
        5 => {
            let id = match req.get(user_key(1)) {
                Some(Value::U32(v)) => *v as u64,
                _ => 0,
            };
            let disabled = matches!(req.get(user_key(2)), Some(Value::Bool(true)));
            let ok = guard.set_disabled(id, disabled);
            entries.push(e(user_key(1), Value::Bool(ok)));
        }
        _ => {
            entries[2] = e(SYS_STATUS, Value::U8(1));
            entries.push(e(user_key(1), Value::Str("cmd mock tidak dikenal".into())));
        }
    }
    encode_message(&entries)
}

/// Engine sesi M2 klien: handshake EC-SRP5 + request terenkripsi.
/// Password hanya hidup di memori selama connect, tidak dicatat.
pub struct SessionEngine {
    sock: Option<TcpStream>,
    keys: Option<SessionKeys>,
    pub addr: String,
    pub username: String,
    pub backoff: Backoff,
    req_id: u8,
    priv_seed: u8,
}

impl SessionEngine {
    pub fn new() -> Self {
        Self {
            sock: None,
            keys: None,
            addr: String::new(),
            username: String::new(),
            backoff: Backoff::default(),
            req_id: 0,
            priv_seed: 0xAA,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.sock.is_some()
    }

    pub fn connect(
        &mut self,
        addr: &str,
        username: &str,
        password: &str,
    ) -> Result<String, String> {
        let mut sock = TcpStream::connect(addr)
            .map_err(|err| format!("tidak bisa menghubungi {addr}: {err}"))?;
        sock.set_read_timeout(Some(Duration::from_secs(10))).ok();
        self.priv_seed = self.priv_seed.wrapping_add(1);
        let client = ClientAuth::new([self.priv_seed; 32]);
        sock.write_all(&client.hello(username))
            .map_err(|err| err.to_string())?;
        let chal = read_auth_msg(&mut sock).map_err(|err| err.to_string())?;
        if chal.len() != 49 {
            return Err("challenge mock tidak valid".into());
        }
        let pub_b: [u8; 32] = chal[..32].try_into().unwrap();
        let parity_b = chal[32];
        let salt = &chal[33..49];
        let (client_cc, keys, expected_server_cc) = client
            .respond(username, password, &pub_b, parity_b, salt)
            .ok_or("handshake EC-SRP5 gagal")?;
        let mut out = vec![32u8, 0x06];
        out.extend_from_slice(&client_cc);
        sock.write_all(&out).map_err(|err| err.to_string())?;
        let server_cc = read_auth_msg(&mut sock)
            .map_err(|_| "login ditolak (password salah / server menutup)".to_string())?;
        if server_cc != expected_server_cc {
            return Err("konfirmasi server tidak cocok — sesi ditolak".into());
        }
        self.sock = Some(sock);
        self.keys = Some(keys);
        self.addr = addr.to_string();
        self.username = username.to_string();
        self.backoff.reset();
        // Initial request info [13,4] cmdGet.
        let resp = self.request(7, vec![])?;
        Ok(match resp.get(user_key(1)) {
            Some(Value::Str(s)) => s.clone(),
            _ => "terhubung (mock)".into(),
        })
    }

    pub fn request(
        &mut self,
        cmd: u8,
        extra: Vec<Entry>,
    ) -> Result<ParseOutcome, String> {
        let keys = self.keys.clone().ok_or("belum terhubung")?;
        let sock = self.sock.as_mut().ok_or("belum terhubung")?;
        self.req_id = self.req_id.wrapping_add(1);
        let mut entries = vec![
            e(SYS_TO, Value::U32Array(vec![13, 4])),
            e(SYS_FROM, Value::U32Array(vec![0, 1])),
            e(SYS_REQUEST, Value::Bool(true)),
            e(SYS_REQID, Value::U8(self.req_id)),
            e(SYS_CMD, Value::U8(cmd)),
        ];
        entries.extend(extra);
        let body = encode_message(&entries);
        let iv = [self.req_id; 16];
        sock.write_all(&encode_encrypted_frame(&body, &keys.send_aes, &keys.send_hmac, &iv))
            .map_err(|err| format!("kirim request gagal: {err}"))?;
        let (tag, payload) =
            read_exact_frame(sock).map_err(|err| format!("baca balasan gagal: {err}"))?;
        if tag != TAG_ENCRYPTED {
            return Err("balasan bukan frame terenkripsi".into());
        }
        let plain = decode_encrypted_payload(&payload, &keys.recv_aes, &keys.recv_hmac)
            .ok_or("dekripsi/HMAC balasan gagal")?;
        Ok(parse_message(&plain))
    }

    pub fn list_names(&mut self) -> Result<Vec<String>, String> {
        let resp = self.request(1, vec![])?;
        Ok(match resp.get(user_key(1)) {
            Some(Value::StrArray(names)) => names.clone(),
            _ => Vec::new(),
        })
    }

    pub fn add_named(&mut self, name: &str) -> Result<u32, String> {
        let resp = self.request(2, vec![e(user_key(1), Value::Str(name.into()))])?;
        Ok(match resp.get(user_key(1)) {
            Some(Value::U32(id)) => *id,
            _ => 0,
        })
    }

    pub fn remove_id(&mut self, id: u32) -> Result<bool, String> {
        let resp = self.request(4, vec![e(user_key(1), Value::U32(id))])?;
        Ok(matches!(resp.get(user_key(1)), Some(Value::Bool(true))))
    }

    /// Putus paksa (uji auto-reconnect): soket ditutup, state sesi
    /// (alamat/user) dipertahankan agar reconnect tanpa relog manual.
    pub fn simulate_drop(&mut self) {
        self.sock = None;
        self.keys = None;
    }

    pub fn disconnect(&mut self) {
        self.simulate_drop();
        self.backoff.reset();
    }

    /// Sambung ulang ke alamat/user yang sama. Password diberikan
    /// pemanggil dari memori UI, tidak pernah disimpan engine.
    pub fn reconnect(&mut self, password: &str) -> Result<String, String> {
        let addr = self.addr.clone();
        let username = self.username.clone();
        if addr.is_empty() {
            return Err("belum pernah terhubung".into());
        }
        self.connect(&addr, &username, password)
    }
}

impl Default for SessionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> BTreeMap<String, String> {
        [("name".to_string(), "ether1".to_string()), ("mtu".to_string(), "1500".to_string())]
            .into_iter()
            .collect()
    }

    #[test]
    fn crud_map_lengkap_dan_undo() {
        let mut store = MapStore::seeded(&defaults(), 3);
        assert_eq!(store.rows.len(), 3);
        assert!(store.rows[2].disabled);
        let id = store.add(defaults());
        assert_eq!(store.rows.len(), 4);
        let mut edited = defaults();
        edited.insert("name".into(), "ether9".into());
        assert!(store.edit(id, edited));
        assert_eq!(store.rows.last().unwrap().values["name"], "ether9");
        assert!(store.set_disabled(id, true));
        assert!(store.rows.last().unwrap().disabled);
        assert!(store.set_disabled(id, false));
        assert!(store.set_comment(id, "uplink utama".into()));
        assert_eq!(store.rows.last().unwrap().comment, "uplink utama");
        // Move: baris terakhir ke posisi pertama lalu turun satu.
        assert!(store.move_to(id, 0));
        assert_eq!(store.rows[0].id, id);
        assert!(store.move_down(id));
        assert_eq!(store.rows[1].id, id);
        assert!(store.move_up(id));
        assert_eq!(store.rows[0].id, id);
        assert!(!store.move_up(id)); // sudah paling atas
        // Remove + undo mengembalikan.
        assert!(store.remove(id));
        assert_eq!(store.rows.len(), 3);
        assert!(store.undo());
        assert_eq!(store.rows.len(), 4);
        assert!(!store.remove(9999));
        assert!(!store.edit(9999, defaults()));
    }

    #[test]
    fn dialog_apply_cancel_undo() {
        let mut store = MapStore::seeded(&defaults(), 1);
        // Cancel: dialog dibuang, store utuh.
        let mut dialog = EditDialog::add(defaults());
        dialog.draft.insert("name".into(), "baru".into());
        assert!(dialog.dirty());
        drop(dialog);
        assert_eq!(store.rows.len(), 1);
        // Apply add + comment + disabled.
        let mut dialog = EditDialog::add(defaults());
        dialog.draft.insert("name".into(), "baru".into());
        dialog.comment = "catatan".into();
        dialog.disabled = true;
        let id = dialog.apply(&mut store);
        assert_eq!(store.rows.len(), 2);
        let row = store.rows.iter().find(|r| r.id == id).unwrap();
        assert_eq!(row.values["name"], "baru");
        assert_eq!(row.comment, "catatan");
        assert!(row.disabled);
        // Apply edit.
        let mut dialog = EditDialog::edit(&store.rows[0].clone());
        dialog.draft.insert("mtu".into(), "9000".into());
        dialog.apply(&mut store);
        assert_eq!(store.rows[0].values["mtu"], "9000");
        // Item apply/cancel/undo.
        let mut item = ItemStore::new(defaults());
        let mut changed = defaults();
        changed.insert("mtu".into(), "1400".into());
        item.apply(changed);
        assert_eq!(item.committed["mtu"], "1400");
        assert!(item.undo());
        assert_eq!(item.committed["mtu"], "1500");
    }

    #[test]
    fn engine_doit_query_action_setup_terminal() {
        let mut doit = DoitEngine::default();
        doit.request();
        assert_eq!(doit.state, DoitState::AwaitingConfirm);
        doit.cancel();
        assert_eq!(doit.state, DoitState::Cancelled);
        doit.request();
        doit.confirm("Reboot");
        assert!(matches!(doit.state, DoitState::Done(_)));

        let mut query = QueryEngine::new(vec!["Host".into(), "Time".into()]);
        assert_eq!(query.tick(), 0); // belum mulai: tidak bocor
        query.start();
        query.tick();
        query.tick();
        assert_eq!(query.rows.len(), 2);
        assert!(query.rows[0][0].starts_with("192.168.88."));
        query.stop();
        assert_eq!(query.tick(), 0);
        assert_eq!(query.rows.len(), 2);

        let mut action = ActionEngine::default();
        action.start();
        action.tick("Ping");
        assert_eq!(action.state, ActionState::Running { progress: 25 });
        action.cancel();
        assert_eq!(action.state, ActionState::Cancelled);
        action.start();
        for _ in 0..4 {
            action.tick("Ping");
        }
        assert!(matches!(action.state, ActionState::Done(_)));

        let mut wizard = SetupWizard::new(vec!["Interface".into(), "Jaringan".into(), "DNS".into()]);
        assert!(!wizard.is_last());
        wizard.next();
        wizard.back();
        assert_eq!(wizard.current, 0);
        wizard.next();
        wizard.next();
        assert!(wizard.is_last());
        wizard.next();
        assert!(wizard.finished);

        let mut term = TerminalEngine::default();
        term.open();
        term.input("version");
        assert!(term.lines.iter().any(|l| l.contains("mock terminal")));
        term.input("quit");
        assert!(!term.open);
    }

    #[test]
    fn backoff_auto_reconnect_deterministik() {
        let mut b = Backoff::default();
        let delays: Vec<u64> = (0..8).map(|_| b.next_delay().as_secs()).collect();
        assert_eq!(delays, vec![1, 2, 4, 8, 16, 30, 30, 30]);
        b.reset();
        assert_eq!(b.peek_delay(), Duration::from_secs(1));
        assert_eq!(b.next_delay(), Duration::from_secs(1));
    }

    #[test]
    fn sesi_m2_mock_handshake_crud_reconnect() {
        let server = MockServer::start("admin", "uji-lokal").unwrap();
        let addr = server.addr.to_string();
        let mut session = SessionEngine::new();
        // Password salah ditolak.
        assert!(session.connect(&addr, "admin", "salah").is_err());
        assert!(!session.is_connected());
        // Login mock benar + info versi.
        let info = session.connect(&addr, "admin", "uji-lokal").unwrap();
        assert!(info.contains("7.25.2"), "{info}");
        assert!(session.is_connected());
        // CRUD lewat M2 terenkripsi melawan store mock server.
        let id1 = session.add_named("ether1").unwrap();
        let id2 = session.add_named("ether2").unwrap();
        assert!(id2 > id1);
        assert_eq!(session.list_names().unwrap(), vec!["ether1", "ether2"]);
        assert!(session.remove_id(id1).unwrap());
        assert_eq!(session.list_names().unwrap(), vec!["ether2"]);
        assert_eq!(server.rows().len(), 1);
        // Putus -> reconnect tanpa relog manual (alamat/user dipertahankan).
        session.simulate_drop();
        assert!(!session.is_connected());
        let info = session.reconnect("uji-lokal").unwrap();
        assert!(info.contains("mock"));
        assert_eq!(session.list_names().unwrap(), vec!["ether2"]);
        session.disconnect();
    }
}

// ================= Batch 54-56: transfer, grafik, RoMON (offline) =================

/// Batch 54: transfer file chunked mock lokal — progress, batal di
/// tengah tidak merusak tujuan (tujuan hanya ditulis saat selesai
/// + hash SHA-256 cocok), verifikasi ukuran+hash. Belum router
/// nyata: transport M2 Files menunggu login terbukti.
#[derive(Debug, Clone, PartialEq)]
pub enum TransferState {
    Idle,
    Running { done: usize, total: usize },
    Done { sha256: String },
    Cancelled,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct TransferEngine {
    pub state: TransferState,
    pub name: String,
    buffer: Vec<u8>,
    expected_sha256: String,
    pub log: Vec<String>,
}

impl Default for TransferEngine {
    fn default() -> Self {
        Self {
            state: TransferState::Idle,
            name: String::new(),
            buffer: Vec::new(),
            expected_sha256: String::new(),
            log: Vec::new(),
        }
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

impl TransferEngine {
    pub fn start(&mut self, name: &str, total: usize, expected_sha256: &str) {
        self.name = name.to_string();
        self.buffer.clear();
        self.expected_sha256 = expected_sha256.to_string();
        self.state = TransferState::Running { done: 0, total };
        self.log.push(format!("transfer {name} mulai (mock lokal)"));
    }
    /// Terima satu chunk; selesai bila total tercapai + hash cocok.
    pub fn push_chunk(&mut self, chunk: &[u8]) -> bool {
        let TransferState::Running { total, .. } = self.state else { return false };
        self.buffer.extend_from_slice(chunk);
        if self.buffer.len() < total {
            self.state = TransferState::Running { done: self.buffer.len(), total };
            return true;
        }
        self.buffer.truncate(total);
        let hash = sha256_hex(&self.buffer);
        if !self.expected_sha256.is_empty() && hash != self.expected_sha256 {
            self.state = TransferState::Failed("hash tidak cocok".into());
            self.buffer.clear();
            return false;
        }
        self.state = TransferState::Done { sha256: hash };
        self.log.push(format!("transfer {} selesai, hash terverifikasi (mock)", self.name));
        true
    }
    pub fn cancel(&mut self) {
        if matches!(self.state, TransferState::Running { .. }) {
            self.state = TransferState::Cancelled;
            self.buffer.clear();
            self.log.push("transfer dibatalkan, tujuan tidak disentuh".into());
        }
    }
    pub fn progress_pct(&self) -> u32 {
        match self.state {
            TransferState::Running { done, total } if total > 0 => {
                (done * 100 / total) as u32
            }
            TransferState::Done { .. } => 100,
            _ => 0,
        }
    }
    /// Isi hasil hanya tersedia sesudah Done terverifikasi.
    pub fn take_result(&mut self) -> Option<Vec<u8>> {
        if matches!(self.state, TransferState::Done { .. }) {
            self.state = TransferState::Idle;
            Some(std::mem::take(&mut self.buffer))
        } else {
            None
        }
    }
}

/// Batch 55: deret grafik live — retensi terbatas, downsampling
/// rentang panjang, pause/resume Torch. Data masuk dari query
/// streaming; engine ini murni penyimpanan+agregasi lokal.
#[derive(Debug, Clone)]
pub struct GraphSeries {
    pub points: Vec<(u64, f64, f64)>, // (detik, rx, tx)
    pub retention_secs: u64,
    pub paused: bool,
}

impl GraphSeries {
    pub fn new(retention_secs: u64) -> Self {
        Self { points: Vec::new(), retention_secs, paused: false }
    }
    pub fn push(&mut self, t: u64, rx: f64, tx: f64) {
        if self.paused {
            return;
        }
        self.points.push((t, rx, tx));
        let cutoff = t.saturating_sub(self.retention_secs);
        self.points.retain(|(pt, _, _)| *pt >= cutoff);
    }
    /// Rata-rata per bucket agar rentang panjang tetap ringan.
    pub fn downsample(&self, bucket_secs: u64) -> Vec<(u64, f64, f64)> {
        if bucket_secs <= 1 {
            return self.points.clone();
        }
        let mut out: Vec<(u64, f64, f64, u32)> = Vec::new();
        for (t, rx, tx) in &self.points {
            let bucket = t / bucket_secs * bucket_secs;
            match out.last_mut() {
                Some((bt, brx, btx, n)) if *bt == bucket => {
                    *brx += rx;
                    *btx += tx;
                    *n += 1;
                }
                _ => out.push((bucket, *rx, *tx, 1)),
            }
        }
        out.into_iter().map(|(t, rx, tx, n)| (t, rx / n as f64, tx / n as f64)).collect()
    }
    pub fn peak(&self) -> (f64, f64) {
        self.points.iter().fold((0.0, 0.0), |(prx, ptx), (_, rx, tx)| {
            (prx.max(*rx), ptx.max(*tx))
        })
    }
}

/// Batch 56: topologi RoMON offline — perangkat + jalur
/// connect-through (BFS), gabungan discovery neighbor. Belum
/// perangkat nyata: data masuk dari discovery/sesi sesudah login.
#[derive(Debug, Clone, PartialEq)]
pub struct RomonNode {
    pub identity: String,
    pub mac: String,
    pub version: String,
}

#[derive(Debug, Clone, Default)]
pub struct RomonTopology {
    pub nodes: Vec<RomonNode>,
    pub links: Vec<(String, String)>, // mac <-> mac
}

impl RomonTopology {
    pub fn add_node(&mut self, node: RomonNode) {
        if !self.nodes.iter().any(|n| n.mac == node.mac) {
            self.nodes.push(node);
        }
    }
    pub fn add_link(&mut self, a: &str, b: &str) {
        let pair = (a.to_string(), b.to_string());
        if !self.links.contains(&pair) && !self.links.contains(&(b.into(), a.into())) {
            self.links.push(pair);
        }
    }
    /// Jalur connect-through terpendek dari mac asal ke tujuan.
    pub fn path(&self, from: &str, to: &str) -> Option<Vec<String>> {
        use std::collections::{HashMap, VecDeque};
        let mut prev: HashMap<String, String> = HashMap::new();
        let mut queue = VecDeque::from([from.to_string()]);
        prev.insert(from.to_string(), String::new());
        while let Some(cur) = queue.pop_front() {
            if cur == to {
                let mut path = vec![cur.clone()];
                let mut at = cur;
                while let Some(p) = prev.get(&at) {
                    if p.is_empty() {
                        break;
                    }
                    path.push(p.clone());
                    at = p.clone();
                }
                path.reverse();
                return Some(path);
            }
            for (a, b) in &self.links {
                let next = if a == &cur {
                    Some(b)
                } else if b == &cur {
                    Some(a)
                } else {
                    None
                };
                if let Some(next) = next {
                    if !prev.contains_key(next) {
                        prev.insert(next.clone(), cur.clone());
                        queue.push_back(next.clone());
                    }
                }
            }
        }
        None
    }
}
