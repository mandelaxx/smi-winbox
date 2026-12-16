//! Safe Mode client per sesi (Batch 4, offline/mock).
//!
//! Semantik yang ditiru dari Safe Mode WinBox: selama ON, perubahan
//! CRUD tidak diterapkan; melepas Safe Mode = commit; sesi putus
//! sebelum lepas = rollback (semua perubahan tertahan dibuang).
//!
//! Batas jujur: belum ada router nyata. Commit menerapkan antrean ke
//! engine mock lokal (`MapStore`/`ItemStore` di `engine.rs`), bukan ke
//! RouterOS. Perilaku di router sungguhan (perubahan terlihat live di
//! router tetapi belum permanen sampai lepas) baru bisa dibuktikan
//! sesudah login ke target uji terbukti; modul ini membuktikan state
//! machine + antrean + commit/rollback di sisi client.
//!
//! State machine:
//! ```text
//! Off --enable--> On --begin_release--> PendingCommit --finish_commit--> Off
//! RolledBack --enable--> On        On/PendingCommit --disconnect--> RolledBack
//! RolledBack --acknowledge--> Off
//! ```
//! `release()` menjalankan begin+finish sekaligus (jalur UI toggle);
//! transisi PendingCommit tetap tercatat di `transitions` dan bisa
//! diamati/ditest terpisah lewat begin/finish.

use crate::engine::{DialogMode, EditDialog, ItemStore, MapStore};
use std::collections::{BTreeMap, HashMap};

/// Id sementara untuk baris yang ditambah saat Safe Mode ON. Barisnya
/// belum ada di store, jadi operasi lanjutan (edit/comment/disable/
/// move/remove) merujuk id sementara ini; saat commit id dipetakan ke
/// id asli hasil `MapStore::add`. Rentang atas u64 agar tidak pernah
/// bertabrakan dengan id store mock (mulai dari 1, naik).
const TEMP_ID_BASE: u64 = 1 << 63;

pub fn is_temp_id(id: u64) -> bool {
    id >= TEMP_ID_BASE
}

#[derive(Debug, Clone, PartialEq)]
pub enum SafeModeState {
    Off,
    On,
    /// Lepas sudah diminta, antrean sedang/akan diterapkan. Submit
    /// baru ditolak selama state ini agar commit atomik per antrean.
    PendingCommit { queued: usize },
    /// Sesi putus saat ON/PendingCommit: antrean dibuang. State ini
    /// bertahan sampai diakui pengguna atau Safe Mode dinyalakan lagi,
    /// supaya rollback tidak hilang diam-diam dari indikator.
    RolledBack { discarded: usize },
}

impl SafeModeState {
    pub fn label(&self) -> String {
        match self {
            SafeModeState::Off => "Safe Mode OFF".into(),
            SafeModeState::On => "Safe Mode ON".into(),
            SafeModeState::PendingCommit { queued } => {
                format!("Safe Mode COMMIT ({queued} perubahan)")
            }
            SafeModeState::RolledBack { discarded } => {
                format!("Safe Mode ROLLBACK ({discarded} perubahan dibuang)")
            }
        }
    }
}

/// Satu perubahan CRUD yang bisa tertahan di antrean.
#[derive(Debug, Clone)]
pub enum QueuedOp {
    Add {
        temp_id: u64,
        values: BTreeMap<String, String>,
        comment: String,
        disabled: bool,
    },
    Edit {
        id: u64,
        values: BTreeMap<String, String>,
    },
    Remove {
        id: u64,
    },
    SetDisabled {
        id: u64,
        disabled: bool,
    },
    SetComment {
        id: u64,
        comment: String,
    },
    /// Pindah ke indeks tujuan (drag-reorder UI menyusul; engine
    /// antrean sudah mendukung + teruji lewat submit langsung).
    #[allow(dead_code)]
    MoveTo {
        id: u64,
        target: usize,
    },
    MoveUp {
        id: u64,
    },
    MoveDown {
        id: u64,
    },
    /// Dialog add/edit map utuh (draft+comment+disabled atomik).
    /// Mode Add membawa temp_id agar operasi berikutnya bisa merujuknya.
    Dialog {
        temp_id: Option<u64>,
        dialog: EditDialog,
    },
    ItemApply {
        values: BTreeMap<String, String>,
    },
    MapUndo,
    ItemUndo,
}

impl QueuedOp {
    pub fn label(&self) -> String {
        fn id_label(id: u64) -> String {
            if is_temp_id(id) {
                format!("baris baru (sementara #{})", id - TEMP_ID_BASE + 1)
            } else {
                format!("baris #{id}")
            }
        }
        match self {
            QueuedOp::Add { temp_id, .. } => format!("tambah {}", id_label(*temp_id)),
            QueuedOp::Edit { id, .. } => format!("edit {}", id_label(*id)),
            QueuedOp::Remove { id } => format!("hapus {}", id_label(*id)),
            QueuedOp::SetDisabled { id, disabled } => {
                format!("{} {}", if *disabled { "disable" } else { "enable" }, id_label(*id))
            }
            QueuedOp::SetComment { id, comment } => {
                format!("comment {}: \"{comment}\"", id_label(*id))
            }
            QueuedOp::MoveTo { id, target } => {
                format!("pindah {} ke posisi {target}", id_label(*id))
            }
            QueuedOp::MoveUp { id } => format!("pindah {} ke atas", id_label(*id)),
            QueuedOp::MoveDown { id } => format!("pindah {} ke bawah", id_label(*id)),
            QueuedOp::Dialog { dialog, .. } => match dialog.mode {
                DialogMode::Add => "tambah baris (dialog)".into(),
                DialogMode::Edit(id) => format!("edit {} (dialog)", id_label(id)),
            },
            QueuedOp::ItemApply { .. } => "apply item/settings".into(),
            QueuedOp::MapUndo => "undo perubahan map".into(),
            QueuedOp::ItemUndo => "undo item/settings".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SubmitOutcome {
    /// Safe Mode OFF: langsung diterapkan ke engine mock.
    Applied { id: Option<u64> },
    /// Safe Mode ON: tertahan; `position` 1-based di antrean.
    Queued { position: usize, temp_id: Option<u64> },
}

impl SubmitOutcome {
    pub fn is_queued(&self) -> bool {
        matches!(self, SubmitOutcome::Queued { .. })
    }
    /// Id baris hasil: id asli bila diterapkan, id sementara bila tertahan.
    pub fn row_id(&self) -> Option<u64> {
        match self {
            SubmitOutcome::Applied { id } => *id,
            SubmitOutcome::Queued { temp_id, .. } => *temp_id,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommitReport {
    pub applied: usize,
    /// Operasi yang gagal saat commit (mis. edit baris yang sudah
    /// dihapus operasi sebelumnya). Dicatat, tidak panic, commit lanjut.
    pub failed: Vec<String>,
    /// Pemetaan id sementara -> id asli store hasil commit.
    pub id_map: HashMap<u64, u64>,
}

#[derive(Debug, Clone)]
pub struct SafeMode {
    state: SafeModeState,
    queue: Vec<QueuedOp>,
    /// Form pemilik antrean (runtime_key UI). Antrean satu form tidak
    /// boleh ter-commit ke store form lain; submit beda scope saat
    /// antrean terisi ditolak sampai lepas/rollback.
    scope: Option<String>,
    next_temp: u64,
    pub audit: Vec<String>,
    /// Jejak transisi state untuk indikator/test ("Off->On", dst).
    pub transitions: Vec<String>,
}

impl Default for SafeMode {
    fn default() -> Self {
        Self::new()
    }
}

impl SafeMode {
    pub fn new() -> Self {
        Self {
            state: SafeModeState::Off,
            queue: Vec::new(),
            scope: None,
            next_temp: 0,
            audit: Vec::new(),
            transitions: Vec::new(),
        }
    }

    pub fn state(&self) -> &SafeModeState {
        &self.state
    }

    pub fn is_on(&self) -> bool {
        matches!(self.state, SafeModeState::On)
    }

    pub fn queued_len(&self) -> usize {
        self.queue.len()
    }

    pub fn queue_labels(&self) -> Vec<String> {
        self.queue.iter().map(|op| op.label()).collect()
    }

    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    fn set_state(&mut self, next: SafeModeState) {
        let from = match &self.state {
            SafeModeState::Off => "Off",
            SafeModeState::On => "On",
            SafeModeState::PendingCommit { .. } => "PendingCommit",
            SafeModeState::RolledBack { .. } => "RolledBack",
        };
        let to = match &next {
            SafeModeState::Off => "Off",
            SafeModeState::On => "On",
            SafeModeState::PendingCommit { .. } => "PendingCommit",
            SafeModeState::RolledBack { .. } => "RolledBack",
        };
        self.transitions.push(format!("{from}->{to}"));
        self.state = next;
    }

    /// Nyalakan Safe Mode. Dari Off/RolledBack saja; ON/PendingCommit
    /// adalah no-op (false) agar toggle ganda tidak mengosongkan antrean.
    pub fn enable(&mut self) -> bool {
        match self.state {
            SafeModeState::Off | SafeModeState::RolledBack { .. } => {
                self.set_state(SafeModeState::On);
                self.audit
                    .push("Safe Mode ON (mock/offline — perubahan akan tertahan di antrean)".into());
                true
            }
            SafeModeState::On | SafeModeState::PendingCommit { .. } => false,
        }
    }

    fn alloc_temp_id(&mut self) -> u64 {
        let id = TEMP_ID_BASE + self.next_temp;
        self.next_temp += 1;
        id
    }

    /// Jalur tunggal semua perubahan CRUD. OFF/RolledBack = terapkan
    /// sekarang ke engine mock; ON = tahan di antrean; PendingCommit
    /// = tolak. `scope` = identitas form pemilik store tujuan.
    pub fn submit(
        &mut self,
        op: QueuedOp,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        match self.state {
            SafeModeState::PendingCommit { .. } => {
                Err("Safe Mode sedang commit; perubahan baru ditolak sampai commit selesai".into())
            }
            SafeModeState::On => {
                if let Some(owner) = &self.scope {
                    if owner != scope && !self.queue.is_empty() {
                        return Err(format!(
                            "antrean Safe Mode milik form '{owner}'; lepas (commit) atau putus sesi (rollback) dulu sebelum mengubah form lain"
                        ));
                    }
                }
                if self.queue.is_empty() {
                    self.scope = Some(scope.to_string());
                }
                let temp_id = match &op {
                    QueuedOp::Add { temp_id, .. } => Some(*temp_id),
                    QueuedOp::Dialog { temp_id, .. } => *temp_id,
                    _ => None,
                };
                self.audit.push(format!("tertahan: {}", op.label()));
                self.queue.push(op);
                Ok(SubmitOutcome::Queued { position: self.queue.len(), temp_id })
            }
            SafeModeState::Off | SafeModeState::RolledBack { .. } => {
                let mut id_map = HashMap::new();
                match apply_op(&op, store, item, &mut id_map) {
                    Ok(id) => Ok(SubmitOutcome::Applied { id }),
                    Err(e) => Err(e),
                }
            }
        }
    }

    // ---- Pembungkus CRUD per operasi (dipakai UI) ----

    pub fn add(
        &mut self,
        values: BTreeMap<String, String>,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        let temp_id = self.alloc_temp_id();
        self.submit(
            QueuedOp::Add { temp_id, values, comment: String::new(), disabled: false },
            scope,
            store,
            item,
        )
    }

    pub fn edit(
        &mut self,
        id: u64,
        values: BTreeMap<String, String>,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::Edit { id, values }, scope, store, item)
    }

    pub fn remove(
        &mut self,
        id: u64,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::Remove { id }, scope, store, item)
    }

    pub fn set_disabled(
        &mut self,
        id: u64,
        disabled: bool,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::SetDisabled { id, disabled }, scope, store, item)
    }

    pub fn set_comment(
        &mut self,
        id: u64,
        comment: String,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::SetComment { id, comment }, scope, store, item)
    }

    pub fn move_up(
        &mut self,
        id: u64,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::MoveUp { id }, scope, store, item)
    }

    pub fn move_down(
        &mut self,
        id: u64,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::MoveDown { id }, scope, store, item)
    }

    pub fn dialog_apply(
        &mut self,
        dialog: EditDialog,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        let temp_id = match dialog.mode {
            DialogMode::Add => Some(self.alloc_temp_id()),
            DialogMode::Edit(_) => None,
        };
        self.submit(QueuedOp::Dialog { temp_id, dialog }, scope, store, item)
    }

    pub fn item_apply(
        &mut self,
        values: BTreeMap<String, String>,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<SubmitOutcome, String> {
        self.submit(QueuedOp::ItemApply { values }, scope, store, item)
    }

    /// Undo: saat ON dan antrean terisi, undo membuang operasi
    /// tertahan terakhir (belum pernah diterapkan). Saat ON antrean
    /// kosong, undo perubahan lama ikut tertahan sebagai operasi.
    /// Saat OFF, undo langsung ke store.
    pub fn undo_map(
        &mut self,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<Option<String>, String> {
        if self.is_on() && !self.queue.is_empty() {
            let op = self.queue.pop().unwrap();
            if self.queue.is_empty() {
                self.scope = None;
            }
            let label = format!("undo membuang antrean: {}", op.label());
            self.audit.push(label.clone());
            return Ok(Some(label));
        }
        match self.submit(QueuedOp::MapUndo, scope, store, item)? {
            SubmitOutcome::Applied { .. } => Ok(Some("undo diterapkan ke store mock".into())),
            SubmitOutcome::Queued { position, .. } => {
                Ok(Some(format!("undo tertahan di antrean #{position}")))
            }
        }
    }

    pub fn undo_item(
        &mut self,
        scope: &str,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<Option<String>, String> {
        match self.submit(QueuedOp::ItemUndo, scope, store, item)? {
            SubmitOutcome::Applied { .. } => Ok(Some("undo item diterapkan ke store mock".into())),
            SubmitOutcome::Queued { position, .. } => {
                Ok(Some(format!("undo item tertahan di antrean #{position}")))
            }
        }
    }

    // ---- Lepas = commit, putus = rollback ----

    /// Mulai lepas: On -> PendingCommit. False bila tidak ON.
    pub fn begin_release(&mut self) -> bool {
        if self.is_on() {
            let queued = self.queue.len();
            self.set_state(SafeModeState::PendingCommit { queued });
            true
        } else {
            false
        }
    }

    /// Selesaikan commit: terapkan antrean berurutan ke engine mock,
    /// petakan id sementara, lalu Off. Hanya sah dari PendingCommit.
    pub fn finish_commit(
        &mut self,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<CommitReport, String> {
        if !matches!(self.state, SafeModeState::PendingCommit { .. }) {
            return Err("commit hanya bisa diselesaikan dari PendingCommit".into());
        }
        let queue = std::mem::take(&mut self.queue);
        self.scope = None;
        let mut report = CommitReport::default();
        for op in &queue {
            match apply_op(op, store, item, &mut report.id_map) {
                Ok(_) => report.applied += 1,
                Err(e) => report.failed.push(format!("{}: {e}", op.label())),
            }
        }
        self.audit.push(format!(
            "Safe Mode OFF — commit {} perubahan ke engine mock ({} gagal)",
            report.applied,
            report.failed.len()
        ));
        self.set_state(SafeModeState::Off);
        Ok(report)
    }

    /// Lepas Safe Mode = commit seluruh antrean (begin+finish).
    /// No-op (laporan kosong) bila tidak ON.
    pub fn release(
        &mut self,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<CommitReport, String> {
        if !self.begin_release() {
            return Ok(CommitReport::default());
        }
        self.finish_commit(store, item)
    }

    /// Toggle satu tombol/shortcut: Off/RolledBack -> On (laporan
    /// kosong), On -> commit -> Off.
    pub fn toggle(
        &mut self,
        store: &mut MapStore,
        item: &mut ItemStore,
    ) -> Result<CommitReport, String> {
        if self.is_on() {
            self.release(store, item)
        } else if matches!(self.state, SafeModeState::PendingCommit { .. }) {
            Err("Safe Mode sedang commit; tunggu selesai".into())
        } else {
            self.enable();
            Ok(CommitReport::default())
        }
    }

    /// Sesi putus (disconnect/drop/reconnect paksa): antrean dibuang,
    /// store tidak disentuh sama sekali = rollback. Mengembalikan
    /// jumlah perubahan yang dibuang. Saat OFF tidak ada yang dibuang
    /// dan state tetap Off.
    pub fn on_disconnect(&mut self) -> usize {
        match self.state {
            SafeModeState::On | SafeModeState::PendingCommit { .. } => {
                let discarded = self.queue.len();
                self.queue.clear();
                self.scope = None;
                self.audit.push(format!(
                    "sesi putus — rollback Safe Mode: {discarded} perubahan tertahan dibuang, store mock tidak berubah"
                ));
                self.set_state(SafeModeState::RolledBack { discarded });
                discarded
            }
            SafeModeState::Off | SafeModeState::RolledBack { .. } => 0,
        }
    }

    /// Pengguna mengakui pemberitahuan rollback: RolledBack -> Off.
    pub fn acknowledge_rollback(&mut self) -> bool {
        if matches!(self.state, SafeModeState::RolledBack { .. }) {
            self.set_state(SafeModeState::Off);
            true
        } else {
            false
        }
    }
}

/// Terapkan satu operasi ke engine mock. Id sementara diterjemahkan
/// lewat `id_map` (diisi operasi Add/Dialog-Add yang mendahului).
fn apply_op(
    op: &QueuedOp,
    store: &mut MapStore,
    item: &mut ItemStore,
    id_map: &mut HashMap<u64, u64>,
) -> Result<Option<u64>, String> {
    let resolve = |id: u64, id_map: &HashMap<u64, u64>| -> Result<u64, String> {
        if is_temp_id(id) {
            id_map
                .get(&id)
                .copied()
                .ok_or_else(|| "baris sementara tidak ditemukan (add-nya gagal/dibuang)".to_string())
        } else {
            Ok(id)
        }
    };
    match op {
        QueuedOp::Add { temp_id, values, comment, disabled } => {
            let id = store.add(values.clone());
            if !comment.is_empty() {
                store.set_comment(id, comment.clone());
            }
            if *disabled {
                store.set_disabled(id, true);
            }
            id_map.insert(*temp_id, id);
            Ok(Some(id))
        }
        QueuedOp::Edit { id, values } => {
            let id = resolve(*id, id_map)?;
            if store.edit(id, values.clone()) {
                Ok(Some(id))
            } else {
                Err(format!("baris #{id} tidak ada"))
            }
        }
        QueuedOp::Remove { id } => {
            let id = resolve(*id, id_map)?;
            if store.remove(id) {
                Ok(Some(id))
            } else {
                Err(format!("baris #{id} tidak ada"))
            }
        }
        QueuedOp::SetDisabled { id, disabled } => {
            let id = resolve(*id, id_map)?;
            if store.set_disabled(id, *disabled) {
                Ok(Some(id))
            } else {
                Err(format!("baris #{id} tidak ada"))
            }
        }
        QueuedOp::SetComment { id, comment } => {
            let id = resolve(*id, id_map)?;
            if store.set_comment(id, comment.clone()) {
                Ok(Some(id))
            } else {
                Err(format!("baris #{id} tidak ada"))
            }
        }
        QueuedOp::MoveTo { id, target } => {
            let id = resolve(*id, id_map)?;
            if store.move_to(id, *target) {
                Ok(Some(id))
            } else {
                Err(format!("baris #{id} tidak ada"))
            }
        }
        QueuedOp::MoveUp { id } => {
            let id = resolve(*id, id_map)?;
            // Sudah paling atas bukan kegagalan commit.
            store.move_up(id);
            Ok(Some(id))
        }
        QueuedOp::MoveDown { id } => {
            let id = resolve(*id, id_map)?;
            store.move_down(id);
            Ok(Some(id))
        }
        QueuedOp::Dialog { temp_id, dialog } => {
            // Edit atas baris sementara: arahkan dialog ke id asli.
            let mut dialog = dialog.clone();
            if let DialogMode::Edit(id) = dialog.mode {
                dialog.mode = DialogMode::Edit(resolve(id, id_map)?);
            }
            let id = dialog.apply(store);
            if let Some(temp_id) = temp_id {
                id_map.insert(*temp_id, id);
            }
            Ok(Some(id))
        }
        QueuedOp::ItemApply { values } => {
            item.apply(values.clone());
            Ok(None)
        }
        QueuedOp::MapUndo => {
            store.undo();
            Ok(None)
        }
        QueuedOp::ItemUndo => {
            item.undo();
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCOPE: &str = "IP>Addresses:Address";

    fn values(name: &str) -> BTreeMap<String, String> {
        [("name".to_string(), name.to_string()), ("mtu".to_string(), "1500".to_string())]
            .into_iter()
            .collect()
    }

    fn fixture() -> (SafeMode, MapStore, ItemStore) {
        let store = MapStore::seeded(&values("ether1"), 3);
        let item = ItemStore::new(values("ether1"));
        (SafeMode::new(), store, item)
    }

    #[test]
    fn off_langsung_terapkan_tanpa_antrean() {
        let (mut sm, mut store, mut item) = fixture();
        assert_eq!(sm.state(), &SafeModeState::Off);
        let out = sm.add(values("baru"), SCOPE, &mut store, &mut item).unwrap();
        assert!(!out.is_queued());
        assert_eq!(store.rows.len(), 4);
        let id = out.row_id().unwrap();
        sm.set_comment(id, "uplink".into(), SCOPE, &mut store, &mut item).unwrap();
        assert_eq!(store.rows.last().unwrap().comment, "uplink");
        sm.item_apply(values("item-baru"), SCOPE, &mut store, &mut item).unwrap();
        assert_eq!(item.committed["name"], "item-baru");
        sm.remove(id, SCOPE, &mut store, &mut item).unwrap();
        assert_eq!(store.rows.len(), 3);
        // MoveTo (drag-reorder) lewat submit langsung juga jalan.
        let last = store.rows.last().unwrap().id;
        sm.submit(QueuedOp::MoveTo { id: last, target: 0 }, SCOPE, &mut store, &mut item)
            .unwrap();
        assert_eq!(store.rows[0].id, last);
        assert_eq!(sm.queued_len(), 0);
        // Lepas saat OFF = no-op, bukan error.
        assert_eq!(sm.release(&mut store, &mut item).unwrap(), CommitReport::default());
        assert_eq!(sm.state(), &SafeModeState::Off);
    }

    #[test]
    fn on_semua_crud_tertahan_store_tidak_berubah() {
        let (mut sm, mut store, mut item) = fixture();
        let rows_before = store.rows.clone();
        let item_before = item.committed.clone();
        assert!(sm.enable());
        assert!(!sm.enable(), "enable ganda no-op");
        assert_eq!(sm.state(), &SafeModeState::On);

        let out = sm.add(values("tertahan"), SCOPE, &mut store, &mut item).unwrap();
        assert!(out.is_queued());
        let temp = out.row_id().unwrap();
        assert!(is_temp_id(temp));
        // Operasi lanjutan atas baris sementara + baris lama + item.
        sm.edit(temp, values("tertahan-edit"), SCOPE, &mut store, &mut item).unwrap();
        sm.set_comment(temp, "catatan".into(), SCOPE, &mut store, &mut item).unwrap();
        sm.set_disabled(temp, true, SCOPE, &mut store, &mut item).unwrap();
        sm.move_up(rows_before[1].id, SCOPE, &mut store, &mut item).unwrap();
        sm.remove(rows_before[2].id, SCOPE, &mut store, &mut item).unwrap();
        let mut dialog = EditDialog::add(values("dialog-baru"));
        dialog.comment = "dari dialog".into();
        let out = sm.dialog_apply(dialog, SCOPE, &mut store, &mut item).unwrap();
        assert!(out.is_queued() && is_temp_id(out.row_id().unwrap()));
        sm.item_apply(values("item-tertahan"), SCOPE, &mut store, &mut item).unwrap();

        assert_eq!(sm.queued_len(), 8);
        assert_eq!(sm.queue_labels().len(), 8);
        // Bukti tertahan: store + item persis seperti sebelum ON.
        assert_eq!(store.rows, rows_before);
        assert_eq!(item.committed, item_before);
    }

    #[test]
    fn lepas_commit_berurutan_dan_petakan_id_sementara() {
        let (mut sm, mut store, mut item) = fixture();
        let first_id = store.rows[0].id;
        let second_id = store.rows[1].id;
        sm.enable();
        let temp = sm.add(values("baru"), SCOPE, &mut store, &mut item).unwrap().row_id().unwrap();
        sm.edit(temp, values("baru-edit"), SCOPE, &mut store, &mut item).unwrap();
        sm.set_comment(temp, "uplink utama".into(), SCOPE, &mut store, &mut item).unwrap();
        sm.set_disabled(temp, true, SCOPE, &mut store, &mut item).unwrap();
        sm.move_up(second_id, SCOPE, &mut store, &mut item).unwrap();
        sm.item_apply(values("item-commit"), SCOPE, &mut store, &mut item).unwrap();
        assert_eq!(store.rows.len(), 3, "belum commit: store utuh");

        // PendingCommit teramati dan menolak submit baru.
        assert!(sm.begin_release());
        assert_eq!(sm.state(), &SafeModeState::PendingCommit { queued: 6 });
        assert!(sm.add(values("terlambat"), SCOPE, &mut store, &mut item).is_err());
        assert_eq!(sm.queued_len(), 6);

        let report = sm.finish_commit(&mut store, &mut item).unwrap();
        assert_eq!(report.applied, 6);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(sm.state(), &SafeModeState::Off);
        assert_eq!(sm.queued_len(), 0);
        // Id sementara terpetakan ke id asli; isi hasil edit/comment/disable.
        let real = report.id_map[&temp];
        assert!(!is_temp_id(real));
        let row = store.rows.iter().find(|r| r.id == real).unwrap();
        assert_eq!(row.values["name"], "baru-edit");
        assert_eq!(row.comment, "uplink utama");
        assert!(row.disabled);
        // Move ikut ter-commit: baris kedua naik ke posisi pertama.
        assert_eq!(store.rows[0].id, second_id);
        assert_eq!(store.rows[1].id, first_id);
        assert_eq!(item.committed["name"], "item-commit");
        assert_eq!(
            sm.transitions,
            vec!["Off->On", "On->PendingCommit", "PendingCommit->Off"]
        );
        // finish_commit di luar PendingCommit ditolak.
        assert!(sm.finish_commit(&mut store, &mut item).is_err());
    }

    #[test]
    fn putus_sesi_rollback_antrean_dibuang_store_persis_semula() {
        let (mut sm, mut store, mut item) = fixture();
        let rows_before = store.rows.clone();
        let item_before = item.committed.clone();
        sm.enable();
        let temp = sm.add(values("hilang"), SCOPE, &mut store, &mut item).unwrap().row_id().unwrap();
        sm.edit(rows_before[0].id, values("berubah"), SCOPE, &mut store, &mut item).unwrap();
        sm.remove(rows_before[1].id, SCOPE, &mut store, &mut item).unwrap();
        sm.set_comment(temp, "tidak jadi".into(), SCOPE, &mut store, &mut item).unwrap();
        sm.item_apply(values("item-hilang"), SCOPE, &mut store, &mut item).unwrap();
        assert_eq!(sm.queued_len(), 5);

        // Putus sesi = rollback terbukti: antrean kosong, store/item
        // identik byte-per-byte dengan sebelum Safe Mode.
        assert_eq!(sm.on_disconnect(), 5);
        assert_eq!(sm.state(), &SafeModeState::RolledBack { discarded: 5 });
        assert_eq!(sm.queued_len(), 0);
        assert_eq!(store.rows, rows_before);
        assert_eq!(item.committed, item_before);
        assert!(sm.audit.iter().any(|a| a.contains("rollback")));

        // Putus lagi saat RolledBack/OFF: tidak ada yang dibuang.
        assert_eq!(sm.on_disconnect(), 0);
        assert!(sm.acknowledge_rollback());
        assert_eq!(sm.state(), &SafeModeState::Off);
        assert_eq!(sm.on_disconnect(), 0);
        assert_eq!(sm.state(), &SafeModeState::Off);

        // Sesudah rollback bisa ON lagi dan commit normal (sesi baru).
        sm.enable();
        sm.add(values("sesi-baru"), SCOPE, &mut store, &mut item).unwrap();
        let report = sm.release(&mut store, &mut item).unwrap();
        assert_eq!(report.applied, 1);
        assert_eq!(store.rows.len(), rows_before.len() + 1);
    }

    #[test]
    fn putus_saat_pending_commit_juga_rollback() {
        let (mut sm, mut store, mut item) = fixture();
        let rows_before = store.rows.clone();
        sm.enable();
        sm.add(values("x"), SCOPE, &mut store, &mut item).unwrap();
        sm.add(values("y"), SCOPE, &mut store, &mut item).unwrap();
        assert!(sm.begin_release());
        assert_eq!(sm.on_disconnect(), 2);
        assert_eq!(sm.state(), &SafeModeState::RolledBack { discarded: 2 });
        assert_eq!(store.rows, rows_before);
        // Enable langsung dari RolledBack sah (sesi sambung lagi).
        assert!(sm.enable());
        assert_eq!(sm.state(), &SafeModeState::On);
    }

    #[test]
    fn toggle_dan_undo_antrean_dan_scope() {
        let (mut sm, mut store, mut item) = fixture();
        // Toggle ON lalu OFF kosong: commit 0, state kembali Off.
        assert_eq!(sm.toggle(&mut store, &mut item).unwrap().applied, 0);
        assert!(sm.is_on());
        sm.add(values("a"), SCOPE, &mut store, &mut item).unwrap();
        sm.add(values("b"), SCOPE, &mut store, &mut item).unwrap();
        // Undo saat ON membuang antrean terakhir, bukan store.
        let msg = sm.undo_map(SCOPE, &mut store, &mut item).unwrap().unwrap();
        assert!(msg.contains("membuang antrean"), "{msg}");
        assert_eq!(sm.queued_len(), 1);
        assert_eq!(store.rows.len(), 3);
        // Submit form lain saat antrean terisi ditolak, antrean utuh.
        let err = sm
            .add(values("form-lain"), "System>Identity:Identity", &mut store, &mut item)
            .unwrap_err();
        assert!(err.contains(SCOPE), "{err}");
        assert_eq!(sm.queued_len(), 1);
        // Toggle OFF = commit sisa antrean.
        let report = sm.toggle(&mut store, &mut item).unwrap();
        assert_eq!(report.applied, 1);
        assert_eq!(sm.state(), &SafeModeState::Off);
        assert_eq!(store.rows.len(), 4);
        assert!(store.rows.iter().any(|r| r.values["name"] == "a"));
        assert!(!store.rows.iter().any(|r| r.values["name"] == "b"));
    }

    #[test]
    fn commit_operasi_gagal_dicatat_tidak_panic() {
        let (mut sm, mut store, mut item) = fixture();
        let victim = store.rows[0].id;
        sm.enable();
        sm.remove(victim, SCOPE, &mut store, &mut item).unwrap();
        // Edit sesudah remove baris yang sama: gagal saat commit.
        sm.edit(victim, values("zombie"), SCOPE, &mut store, &mut item).unwrap();
        sm.edit(9999, values("tidak-ada"), SCOPE, &mut store, &mut item).unwrap();
        sm.add(values("tetap-jalan"), SCOPE, &mut store, &mut item).unwrap();
        let report = sm.release(&mut store, &mut item).unwrap();
        assert_eq!(report.applied, 2, "{report:?}");
        assert_eq!(report.failed.len(), 2, "{report:?}");
        assert_eq!(sm.state(), &SafeModeState::Off);
        assert!(store.rows.iter().any(|r| r.values["name"] == "tetap-jalan"));
        assert!(!store.rows.iter().any(|r| r.id == victim));
    }
}
