# PRD Blueprint — SMI WinBox Rust

Client WinBox clean-room murni Rust, brand **settingmikrotikindonesia.com**
(Muhammad Mandela). Permanen tanpa exe resmi MikroTik. Splash branding +
tombol WhatsApp order jasa tiap dibuka. Anti-relog by design. **Paritas
fitur 100%** layaknya WinBox resmi. **Dinamis lintas RouterOS 3.xx sampai
masa depan di atas 7.25** tanpa bug/crash/relog.

Perintah Del: 16 Des 2026 04:12 WIB (blueprint+inventaris+PoC), 04:14
(dinamis lintas versi), 04:16 (mandat penuh lanjut tanpa izin lagi),
nomor WA order diberikan, tanda tangan digital wajib di phase rilis.
Metode: blueprint → PoC berbukti → eksekusi per batch → QC → rollback siap.
Label: [TEROBSERVASI] = bukti nyata; [ASUMSI/PERLU CEK] = belum terbukti.

---

## 1. Referensi protokol terbuka (baca saja, clean-room)

| Referensi | Commit | Lisensi | Dipakai untuk |
|---|---|---|---|
| github.com/subixonfire/winbox-terminal-protocol | `a377741075a6bcc971e64c1653703b49c03bfb6d` (2 Feb 2026) | MIT | Spesifikasi M2 TLV, EC-SRP5, HKDF, frame AES/HMAC, legacy MD5, handler terminal |
| github.com/tikoci/m2ir | `b678ed9b22b9beea6babdc0166ce2fa75f638b5a` (22 Nov 2026) | CC0-1.0 | Skema protokol WinBox/M2, handler GUI, descriptor, riset 7.25 |

Clone lokal: `refs/` (hanya dibaca sebagai teks; tidak ada kode referensi
yang dijalankan/diimpor). Implementasi Rust ditulis sendiri dari
spesifikasi. Tidak ada kode/aset proprietary MikroTik yang disalin.
Descriptor `.jg` contoh di `inventaris/jg/` adalah data yang dikirim
router ke client mana pun, disalin baca-saja dari cache laptop Del untuk
analisa inventaris; tidak didistribusikan sebagai bagian produk.

Riset m2ir: `inventaris/RISET-M2IR.md`.

## 2. Inventaris paritas [TEROBSERVASI]

Sumber: cache WinBox laptop Del `%APPDATA%\Mikrotik\Winbox` (26 folder
ROS 6.45.9–7.25.2), disalin keluar baca-saja 3 set versi; tidak ada yang
diubah di laptop, `Addresses.cdb`/`sessions` tidak disentuh.
Detail lengkap: `inventaris/INVENTARIS-PARITAS.md` +
`inventaris/inventaris.json` (ekstraktor: `inventaris/ekstrak_inventaris.py`,
parser tanpa eval, 38/38 file ter-parse, 0 error).

| Versi ROS | File .jg | Menu | Group | Form | Field | Tipe node unik | Tipe field unik |
|---|---|---|---|---|---|---|---|
| 7.25.2 | 20 | 187 | 11 | 838 | 13.256 | 141 | 75 |
| 7.19.6 | 9 | 144 | 8 | 592 | 9.583 | 126 | 65 |
| 6.49.23 | 9 | 116 | 8 | 541 | 7.526 | 130 | 68 |

- Tipe form sama 8 di semua versi: `map` (587 di 7.25.2), `item` (125),
  `doit` (49), `action` (36), `query` (36), `setup` (3), `alias` (1),
  `termopen` (1). Renderer generik wajib menangani kedelapannya.
- Evolusi nyata: 15 tipe node baru muncul di 7.25.2 vs 6.49.23
  (`bigfixedpoint`, `bignumberrange`, `hyperlink`, `lookup`, `numbar`,
  `tags`, dll) dan 4 hilang — bukti descriptor berubah antar versi dan
  renderer hardcode pasti tertinggal. Inilah alasan arsitektur generik.
- Checklist paritas = inventaris per menu→form→field di file di atas,
  ditambah fitur client non-descriptor: address book, neighbor discovery
  (MNDP), MAC connect, RoMON, Safe Mode, terminal, Files drag-drop,
  grafik traffic, torch, ping/traceroute/bandwidth-test (sebagian sudah
  sebagai form query/action di descriptor), multi-window, undo/redo,
  comment, enable/disable, copy/move rule, export, session/workspaces
  ringan. Aplikasi baru dinyatakan pengganti permanen sesudah checklist
  100%; yang belum paritas dilabeli jujur.

## 3. Arsitektur

```
┌────────────────────────────────────────────────────────────┐
│ GUI Rust (egui) — splash SMI, address book, menu tree,     │
│ tabel/form generik, terminal, multi-window                 │
├────────────────────────────────────────────────────────────┤
│ Renderer generik descriptor .jg (nol menu/field hardcode)  │
│ 8 tipe form × 75+ tipe field, tipe asing = skip + log      │
├────────────────────────────────────────────────────────────┤
│ Sesi anti-relog: state ringan per router, auto-reconnect,  │
│ cache descriptor per versi+hash tervalidasi                │
├────────────────────────────────────────────────────────────┤
│ Adapter protokol per era (negosiasi + capability detect):  │
│  LegacyMd5 (3.xx–6.42) │ EcSrp5 (6.43–7.24) │ Future (7.25+)│
│ Codec M2 TLV toleran │ Frame AES-128-CBC+HMAC │ plaintext  │
├────────────────────────────────────────────────────────────┤
│ Fallback berlapis: GUI M2 → terminal M2 (mepty) → API/REST │
└────────────────────────────────────────────────────────────┘
```

Keputusan desain (musyawarah 3 manager, mandat Del 04:16):
- **GUI: egui/eframe** (Rust murni, satu binary, cross-build Windows dari
  VM terbukti pola cargo-zigbuild; tema terang SMI).
- **Kredensial**: tidak pernah dicatat ke file polos; address book
  menyimpan password hanya terenkripsi dengan kunci lokal pengguna
  (opsi), default tidak menyimpan.
- **Session**: format JSON ringan per router (jendela terbuka + posisi),
  batas ukuran keras, validasi skema; korup = dibuang anggun, bukan relog.
- **Update**: cek versi opsional ke settingmikrotikindonesia.com, tanpa
  telemetri.

## 4. Dinamis lintas versi RouterOS (perintah Del 04:14)

1. **Renderer generik murni** dari descriptor yang dikirim router saat
   login; menu/field baru di RouterOS masa depan otomatis tampil.
2. **Negosiasi versi + capability detection** saat handshake: versi ROS,
   arsitektur, paket terpasang, `msg-proxy` version → memilih adapter era
   dan mengaktifkan/menonaktifkan fitur sesuai `pred` descriptor
   (arch/syscap), bukan tebakan.
3. **Adapter per era**: Legacy MD5 + frame plaintext (3.xx–6.42),
   EC-SRP5 + AES/HMAC (6.43–7.24), era 7.25+ (EC-SRP5, descriptor/tipe
   baru). Versi tak dikenal di masa depan TIDAK ditolak: diperlakukan
   era terbaru + parser toleran.
4. **Parser toleran total**: tipe TLV/descriptor/field/menu tak dikenal
   di-skip + log; input terpotong/rusak = Err anggun; batas nesting;
   tidak pernah panic/crash/relog. Dibuktikan PoC (suntik tipe asing +
   fuzz input rusak).
5. **Cache descriptor** per versi ROS + hash isi, divalidasi sebelum
   pakai; hash beda = unduh ulang dari router.
6. **Fallback berlapis**: GUI M2 gagal → terminal M2 → API/REST (ROS 7+)
   → pesan jujur ke pengguna, sesi tidak putus diam-diam.
7. **Matriks uji CHR** lintas versi (6.49, 7.19, 7.24, 7.25+, dan
   legacy bila image tersedia) + fuzz parser descriptor di CI.

## 5. Splash branding + WhatsApp (wajib tiap dibuka)

- Logo SMI + wordmark settingmikrotikindonesia.com, tema terang.
- Teks: buatan Muhammad Mandela, murni Rust, aman (tanpa telemetri,
  kredensial hanya ke router tujuan), SHA-256 build ditampilkan.
- Kredensial: MTCINE #1905001, Cisco CCNA Enterprise, NOC 24/7,
  garansi 30 hari, coba dulu 24 jam tanpa DP.
- Tombol **Chat WhatsApp — Order Jasa Setting MikroTik** →
  `https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com`
  (nomor diberikan Del 16 Des 2026; placeholder tertutup).
- Tombol **Kunjungi settingmikrotikindonesia.com**, tombol **Mulai**.
  Splash tidak menghalangi auto-reconnect.

## 6. PoC protokol — hasil [TEROBSERVASI]

Crate: `poc/` (Rust murni). `cargo test`: **13 lolos, 0 gagal**.

| Bukti | Hasil |
|---|---|
| Codec M2 round-trip semua tipe (bool/u8/u32/u64/string/raw/msg/array) | lolos |
| Vektor byte Initial Request persis contoh spesifikasi | lolos |
| Tipe TLV masa depan 0x77 di-skip, entri valid tetap terbaca, tanpa crash | lolos |
| Kurva: generator x Montgomery=9, lift konsisten, r·G = ∞ | lolos |
| EC-SRP5 klien↔server sepakat (konfirmasi + kunci sesi silang cocok) | lolos |
| Password salah ditolak server mock | lolos |
| Legacy MD5 hash (era ROS lama) | lolos |
| Klasifikasi era 3.30/6.42/6.43/6.49/7.19/7.24/7.25/9.99 | lolos |
| Frame AES/HMAC round-trip + chunking 2000 byte + HMAC salah ditolak + plaintext legacy | lolos |
| Parser .jg file nyata gps 7.25.2 (menu/form/field terhitung) | lolos |
| Suntik menu/field tipe asing `hologram2099`/`quantumfield` → di-skip + warning, tidak crash | lolos |
| Input rusak/terpotong/nesting 5000 → Err anggun, tanpa panic | lolos |
| **Mock handshake TCP lokal penuh**: hello EC-SRP5 → challenge → konfirmasi dua arah → request M2 terenkripsi [13,4] cmdGet → balasan info versi terdekripsi | lolos |

Parser Rust juga dijalankan atas 20 file .jg 7.25.2 nyata: semua
ter-parse tanpa crash. (Hitungan analyzer PoC adalah subset; inventaris
Python di §2 adalah acuan paritas resmi.)

**Batas jujur PoC**: belum login ke RouterOS nyata/CHR (tidak ada target
uji aman yang disediakan; login ke router produksi/klien dilarang).
Kebenaran interoperabilitas terhadap router sungguhan baru terbukti di
phase uji CHR. Kriptografi diverifikasi konsistensi dua arah
klien↔server mock + vektor spesifikasi, belum lawan implementasi
MikroTik langsung. [PERLU CEK di CHR]

## 7. Phase + confidence (berbasis bukti)

| Phase | Isi | Confidence | Dasar |
|---|---|---|---|
| 0. Blueprint+inventaris+PoC | Dokumen ini, inventaris 187 menu/838 form, PoC 13 test | **98%** | Bukti §2+§6 |
| 1. MVP GUI | Splash SMI+WA, address book, login anti-relog, menu tree descriptor, tabel generik (map/item), terminal mepty | 90% | PoC protokol terbukti; GUI egui pola terbukti; risiko: handler GUI [24,x] belum dipetakan penuh [PERLU CEK m2ir/CHR] |
| 2. Paritas batch per menu | 8 tipe form, 75 tipe field, form edit, Safe Mode, Files, MAC connect, RoMON, grafik, torch | 85% | Inventaris lengkap; sebagian handler belum terpetakan |
| 3. Uji lintas ROS | Matriks CHR 6.49/7.19/7.24/7.25+ + fuzz parser + legacy | 80% | Butuh image CHR + lisensi uji dari Del |
| 4. Rilis bertanda tangan | Authenticode + timestamp, installer, QC verifikasi tanda tangan | 85% | Pipeline siap colok; sertifikat keputusan pembelian Del |

Confidence phase 1–4 di bawah 97% karena bukti CHR belum ada; sesuai
metode Del, tiap phase dimatangkan dengan PoC/uji nyata sebelum
dinyatakan selesai — bukan diklaim di muka. Mandat penuh Del 04:16:
lanjut per batch tanpa izin lagi, laporan per milestone.

## 8. Phase rilis — tanda tangan digital (perintah Del)

- Authenticode signing + RFC3161 timestamp untuk tiap exe/installer,
  pipeline otomatis (signtool/osslsigncode di CI), QC memverifikasi
  `Get-AuthenticodeSignature` = Valid + timestamp ada sebelum rilis.
- Sertifikat = keputusan pembelian Del: OV code-signing CA worldwide
  (Azure Artifact Signing individu hanya US/Kanada, tidak eligible dari
  Indonesia). Tidak membeli apa pun; pipeline disiapkan siap colok
  sertifikat (PFX dari Secure Vault / HSM token).
- Reputasi SmartScreen tetap tumbuh bertahap walau sudah ditandatangani;
  sampaikan jujur ke pengguna awal.

## 9. Risiko + rollback

- **Interoperabilitas handler GUI** belum terpetakan penuh → mitigasi:
  riset m2ir + probe CHR read-only dulu sebelum write.
- **Perubahan protokol masa depan** → parser toleran + fallback terminal.
- **Keamanan kredensial** → tidak dicatat; enkripsi lokal opsional.
- **Rollback**: proyek baru terpisah; tidak menyentuh WinBox resmi,
  session, atau router produksi. Tiap batch: commit git + binary
  sebelumnya disimpan; gagal QC = kembali ke binary/commit sehat.
  Perubahan di laptop Del hanya untuk tes aplikasi ini, dengan
  backup+rollback.

## 10. Blocker yang butuh Del

1. Target CHR/router uji aman untuk bukti login nyata lintas versi.
2. Sertifikat code-signing OV (pembelian) saat phase rilis.
3. (Tertutup) Nomor WhatsApp order: +6285156228106.

## 11. Addendum riset m2ir (773 baris: `inventaris/RISET-M2IR.md`)

- [TEROBSERVASI] Bukti live m2ir terkuat di ROS 6.49.23 + 7.25 (CHR),
  eksperimen 7.26beta; bukan matriks versi penuh. Era <6.43 hanya legacy
  MD5; era >7.26beta belum ada bukti — parser toleran + fallback kita
  yang menutupnya.
- [TEROBSERVASI] Router mengirim skema UI-nya sendiri (.jg per paket):
  498 route / ±9,3k field id di 7.25 paket dasar menurut m2ir — sejalan
  inventaris kita (187 menu/838 form/13.256 field di 7.25.2 semua paket).
- [TEROBSERVASI] Gap diakui m2ir: Safe Mode belum dicakup, terminal
  hanya seed, MAC-WinBox/RoMON hanya lead, .jq tidak disebut, CDB
  placeholder. Item-item ini wajib PoC sendiri di phase paritas.
- Handler GUI terpetakan di `gui-handlers.yaml` m2ir (3.400 baris) +
  STD_CMD/STD keys — bahan phase 1 membaca tabel/form generik.

## Phase 1 Batch A — encoding minimal-length [TEROBSERVASI]
REDP-1 preimage loop dan `z` diubah dari padded-32 ke minimal-length
bin() sesuai bukti live m2ir (11/900 login divergen diterima RouterOS);
seed REDP-1 tetap fixed-32B, pubkey wire tetap 32 byte. Test vektor
leading-zero ditambah; cargo test 14/14 lolos.

## Phase 1 Batch B+C — GUI + renderer generik [TEROBSERVASI]
Crate `app/` egui 0.29 murni Rust: splash SMI tiap dibuka (logo/wordmark,
buatan Muhammad Mandela, MTCINE/CCNA/NOC/garansi, tombol WhatsApp
wa.me/6285156228106 template order, website, Mulai), address book lokal
(password default tidak disimpan; opsional AES-128-CBC+HMAC, tidak pernah
plaintext), layar login, renderer generik descriptor .jg nyata (menu tree
group>menu, form generik per tipe, tabel field, enm static, bool),
parser toleran tipe asing skip+warning, sesi JSON ringan anti-relog
(korup=jadi bersih), auto-reconnect backoff, terminal mock berlabel jujur.
cargo test app 5/5. Login/terminal M2 nyata BELUM terbukti (menunggu CHR);
connect saat ini mock dan dilabeli begitu di UI. Screenshot VM terhalang
libxkbcommon-x11; QC visual dilakukan di laptop node build.
Pipeline signing siap-colok di `signing/` (belum diuji jalan, menunggu
sertifikat Del; tidak ada pembelian/self-signed rilis).
