# Riset m2ir — referensi protokol WinBox/M2 untuk SMI WinBox Rust

> Sumber tunggal riset ini: clone lokal `~/workspace/smi-winbox/refs/m2ir/`
> (commit yang dinyatakan tugas: `b678ed9b22b9beea6babdc0166ce2fa75f638b5a`).
> Metode: **hanya membaca teks** (`muse.read`/grep teks). Tidak ada kode,
> script, build, test, atau perintah git dari repo itu yang dijalankan.
> Semua sitasi di bawah adalah path relatif terhadap root repo m2ir.
>
> Label: **[TEROBSERVASI]** = tertulis di teks repo (dengan scope versi/
> confidence repo sendiri bila ada). **[ASUMSI]** = inferensi/desain kita
> untuk SMI WinBox Rust, bukan klaim repo.

## 0. Kesimpulan eksekutif

- **[TEROBSERVASI]** m2ir adalah referensi YAML berbasis bukti untuk
  `nv::message` ("M2"), WinBox IPC TCP/8291, dan format terkait; skema
  YAML adalah deliverable kanonisnya, bukan kode client produksi
  (`README.md`, `DESIGN.md` §1–2). Materi yang ditulis m2ir sendiri
  CC0-1.0, tetapi materi pihak ketiga di dalamnya (disassembly/string
  RouterOS, strawman MIT, probe turunan GPL/MIT, kutipan upstream) tetap
  tunduk pada lisensinya masing-masing (`README.md` §License) — untuk
  clean-room kita, perlakukan YAML m2ir sebagai referensi fakta protokol,
  bukan sumber untuk menyalin aset MikroTik.
- **[TEROBSERVASI]** Bukti live terkuat repo terkonsentrasi di RouterOS
  **6.49.23 dan 7.25** (CHR), ditambah eksperimen atribut 7.26beta4,
  cek terpilih 7.26beta5, dan observasi hardware terbatas 7.16.2.
  Repo sendiri menegaskan ini **bukan matriks versi penuh** dan tidak
  membuktikan kompatibilitas semua client/handler/device/rilis
  berikutnya (`README.md`, `profiles/winbox-ipc/README.md`).
  Konsekuensinya untuk target kita (3.xx–masa depan di atas 7.25):
  m2ir menutup era ≥6.43 dengan baik di lapisan transport/auth/envelope,
  tetapi era <6.43 hanya disentuh sebagai legacy MD5, dan era >7.26beta
  belum ada buktinya sama sekali.
- **[TEROBSERVASI]** Temuan terpenting untuk desain dinamis: router
  **mengirim skema UI-nya sendiri** (`.jg` per paket) yang menamai menu,
  route `[process, handler]`, field id bertipe, dan enum — 498 route /
  ±9,3k field id di 7.25 paket dasar (`work/2026-11-jg-descriptors/README.md`).
  Ini jalur paritas lintas versi yang benar: bangun UI dari descriptor
  router yang sedang tersambung, bukan dari katalog statis.
- **[TEROBSERVASI]** Yang **tidak** dicakup repo: Safe Mode (eksplisit
  "m2ir does not cover Safe Mode yet",
  `work/2026-11-jg-descriptors/README.md` §Next steps), terminal secara
  mendalam (hanya seed), MAC-WinBox dan tunnel RoMON (hanya lead),
  descriptor `.jq` (tidak disebut sama sekali — grep teks `.jq` di
  seluruh repo: nol hasil), dan CDB address book (placeholder).
  Detail di §3.

---

## 1. Struktur repo & di mana tiap hal didokumentasikan

### 1.1 Lapisan repo

**[TEROBSERVASI]** (`DESIGN.md`, `AGENTS.md`, `llms.txt`, `profiles/README.md`)

| Lapisan | Isi | Catatan |
|---|---|---|
| `physical/` | Grammar wire agnostik-profil: `nv-message.yaml` (275 baris), `mndp.yaml` | Byte saja, tanpa nama semantik lokal |
| `profiles/<nama>/` | Makna dalam satu konteks pakai: `winbox-ipc/` (terisi), `dude-on-disk/` (awal), `mndp/` (terisi), `winbox-cdb/` (**placeholder**) | Satu direktori YAML per profil |
| `concepts/` | Identitas semantik lintas profil | Placeholder (`concepts/README.md`) |
| `fixtures/` | Bukti tersanitasi: ±100 JSON replay plaintext WinBox per versi (6.49/7.25/7.26beta4/5) + MNDP | Untuk replay test, bukan capture TCP |
| `work/` | Jejak riset eksploratori belum "dikeraskan": client RE, ekstraksi CHR, descriptor `.jg`, atribut, patch WinBox 3, dissector, CLI/WebFig, MNDP | Boleh berisi keyakinan lama yang sudah dikoreksi skema |
| `src/`, `test/` | Tooling Bun/TypeScript repo + anchor test | Bukan client WinBox |
| `llms.txt` | Peta baca per tugas (capture, kompatibilitas patch, backend native) | Titik masuk tercepat |

Prinsip format (`DESIGN.md` §1–5): **skema adalah dokumentasi** — prosa
hidup di dalam YAML (`notes:`, `evidence:`, `revision-history:`,
`investigation-trail:`, `aka:`), tidak ada pohon `docs/specs/`. YAML
kanonis; Kaitai `.ksy` di `profiles/winbox-ipc/strawman/` hanya bukti
seed. Setiap entitas membawa `confidence:` + `evidence:` (lihat §3.1).
Diskriminator makna (SYS_CMD, recordType, tag) satu mekanisme
`discriminator:`.

### 1.2 Peta dokumen per topik

**[TEROBSERVASI]**

| Topik | File kanonis | Pendamping |
|---|---|---|
| Grammar M2 (magic `M2`, header TLV 4 byte, 18 tcode, compact, nested) | `physical/nv-message.yaml` | `profiles/winbox-ipc/strawman/winbox-m2.ksy` (bukti) |
| Profil WinBox IPC (namespace byte-2, routing loader/Looper, klasifikasi SYS_CMD) | `profiles/winbox-ipc/profile.yaml` | `profiles/winbox-ipc/README.md` (ringkasan manusia; YAML menang bila beda) |
| Transport chunk TCP/8291 (tag 0x01/0x06/0xFF) | `profiles/winbox-ipc/transport.yaml` | `strawman/winbox-chunk.ksy` |
| Handshake/autentikasi EC-SRP5 (4 pesan + derivasi) | `profiles/winbox-ipc/ec-srp5-handshake.yaml` | `work/2026-10-chr-extraction/ucrypto-grounding.md`, `ws3c-prober-findings.md` §1–2 |
| Kripto sesi (derivasi kunci, AES-128-CBC+HMAC, padding) | `profiles/winbox-ipc/session-crypto.yaml` | idem §3/§6 |
| Kunci envelope SYS_* (0xFFxxxx) | `profiles/winbox-ipc/sys-keys.yaml` (322 baris) | — |
| Kunci STD_* (0xFExxxx: id, objs, cursor, filter, count, query…) | `profiles/winbox-ipc/std-keys.yaml` (586 baris) | — |
| Perintah standar STD_CMD 0xFE0000–0xFE0016 (+ model dispatch v6/v7) | `profiles/winbox-ipc/std-commands.yaml` (507 baris) | — |
| Error standar | `profiles/winbox-ipc/std-errors.yaml` | — |
| Perintah privat handler + legacy u8 (mepty, mproxy file, cmdLogin/dll.) | `profiles/winbox-ipc/commands.yaml` | — |
| Proses & pid per versi, registry handler, shim 1024–1030 | `profiles/winbox-ipc/processes.yaml` (1.168 baris) | `work/2026-10-chr-extraction/` (peta proses, tabel handler sys2/net) |
| **Handler GUI** (route, bentuk request/reply, peta field per handler) | `profiles/winbox-ipc/gui-handlers.yaml` (3.400 baris, terbesar) | `work/2026-11-jg-descriptors/` (cross-check `.jg`), `work/2026-11-winbox-attributes/` (handoff, harness, kandidat) |
| mproxy (front-end 8291, handler-2 file transfer) | `profiles/winbox-ipc/mproxy.yaml` (seed) | `commands.yaml` §handler-scoped-u8 |
| Undo/history `[17]` | `profiles/winbox-ipc/undo.yaml` | `work/2026-11-jg-descriptors/README.md` §undo oracle |
| **Descriptor `.jg`** | *Tidak ada YAML kanonis* — riset di `work/2026-11-jg-descriptors/README.md` + `conversation-census.md` + `gui-handlers-vs-jg.md` (generated) + `undo-oracle-mapping-*.md` | File `.jg` milik MikroTik, sengaja tidak di-commit (hanya laporan turunan) |
| **Descriptor `.jq`** | **Tidak ada** — nol penyebutan di repo | Gap kita, lihat §3 |
| **CDB address book** | `profiles/winbox-cdb/README.md` (30 baris, placeholder) | Lead WBX/CDB di `work/2026-05-winbox-nova-sources/winbox-nova-source-inventory.md`; implementasi eksternal centrs dirujuk, bukan kanonis |
| MNDP (discovery) | `physical/mndp.yaml` + `profiles/mndp/profile.yaml` | `work/2026-11-mndp-grounding/` |
| Patch WinBox 3 vs 7.25 | `work/2026-11-winbox3-patches/README.md` (review statis) | `work/2026-10-winbox-client-re/README.md` (WinBox 3.43) |
| Fixture replay | `fixtures/README.md` + `fixtures/winbox-ipc/*.json` | — |

---

## 2. Temuan protokol

### 2.1 Grammar M2 & envelope

**[TEROBSERVASI]** (`physical/nv-message.yaml`, `profiles/winbox-ipc/profile.yaml`)

- Blob = literal ASCII `M2` (0x4D 0x32) + entri TLV sampai akhir
  (nested message juga diawali `M2`, dibatasi length-prefix induk).
  Header entri 4 byte: `key_low, key_high, byte_2, tcode`; numerik
  payload **little-endian**. Transport chunk di luarnya big-endian —
  batas endian ini wajib eksplisit di kode.
- Di profil winbox-ipc, `byte_2` = namespace: `0x00` user (field
  per-handler), `0x01` ns-1 (field interface + control plane privat),
  `0xFE` standard (STD_*), `0xFF` system (SYS_*). Full key 24-bit =
  `(namespace<<16)|(key_high<<8)|key_low`.
- **Identitas atribut bertipe**: full key saja tidak unik. Atribut =
  `(full_key, type_class, is_array)`; satu baris bridge membawa
  `0x000010` sebagai u32 ("Region Revision") **dan** string
  ("Region Name") sekaligus. RouterOS menulisnya sebagai satu huruf
  tipe + hex: `u10006`, `sfe0010`, huruf besar = array
  (`b/u/q/a/s/m/r`, `B/U/Q/A/S/M/R`). Ini fondasi parser kita:
  map kunci harus typed-key, bukan u32 polos.
- 18 tcode: bool false/true (0x00/0x01, tanpa payload), u32 wide/compact
  (0x08/0x09), u64 (0x10), bytes16/IPv6 (0x18), string wide/compact
  (0x20/0x21), msg wide/compact (0x28/0x29), bytes wide/compact
  (0x30/0x31), array bool/u32/bytes16/u64/string/msg/bytes
  (0x80/0x88/0x98/0x90/0xA0/0xA8/0xB0). Compact = bit-0 tcode
  (panjang 1 byte vs 2 byte; u32 compact 1 byte nilai). Pilihan
  compact/wide mengikuti magnitudo, terkonfirmasi live.
- Tcode belum terkonfirmasi di wire: 0x80 bool-array, 0x90 u64-array,
  0xB0 bytes-array — baru dideklarasikan descriptor `.jg`
  (`B`/`Q`/`R`), payload-nya **belum terkonfirmasi**; repo menyarankan
  parser berhenti & menangkap byte bila ketemu. Untuk client produksi
  ini berarti: jangan crash, tapi juga jangan menebak panjang payload
  (lihat §4).
- Pengecualian endian per-handler: field IPv4 di `[20,1]` memakai tcode
  u32 yang sama tetapi byte **big-endian** (`be32`). Endianness adalah
  properti field, bukan hanya tcode.
- Routing: `SYS_TO=[process_id, handler_id, …]`; loader mengupas pid,
  menempelkan pemanggil ke `SYS_FROM`, Looper proses mengupas handler
  id berikutnya; reply menukar TO/FROM. Broadcast `[0xff0001]`,
  multicast prefix `0xff0002`, pseudo-pid `0xff0003` (fabric looper).
  Pid mati/zombie: satu pasang retry finite (±0,9 dtk, selesai <4 dtk)
  lalu diam — bukan loop tanpa akhir (koreksi live atas catatan lama).
  (`profiles/winbox-ipc/README.md`, `profile.yaml`,
  `std-commands.yaml` 0xFE0014.)
- Kunci SYS bernama: TO/FROM/TYPE/STATUS/REPLYEXP/REQID/CMD/ERRNO/
  ERRSTR/USER/POLICY/CTRL/CTRL_ARG/USER_ID/NOTIFYCMD/ORIGINATOR/
  RADDR6/DREASON/SNAPSHOT (0xFF0017)/PROXY_BANNER (0xFF001C)/
  OWNER_TOKEN (0xFF001E) (`sys-keys.yaml`). Kunci STD bernama termasuk
  ID/OBJS/GETALLID/GETALLNO/NEXTID/UNDOID/DYNAMIC/INACTIVE/DESCR/
  DISABLED/FINISHED/FILTER/PRESET/PAGENO/PAGE/NAME/INTERVAL/VERSION/
  DEAD/COUNT/GETALL_COOKIE/QUERY/QUERY_OP/MAXOBJS/OBJ_COUNT/CLASS/
  SNMP_QUERY/TAGS/FIRST_ROW (`std-keys.yaml`). Perhatian: namespace
  perintah/error/field **tumpang tindih numerik** — 0xFE000C sebagai
  SYS_CMD = CMD_SHUTDOWN, sebagai field = kata filter GETALL.
- Perintah standar 0xFE0000–0xFE0016: NOOP, GETPOLICIES, GETOBJ,
  SETOBJ, GETALL, ADDOBJ, REMOVEOBJ, MOVEOBJ, SETFORM, (0x09/0x0A
  tak terhandle), NOTIFY, SHUTDOWN, GET, SET, START, POLL, CANCEL,
  SUBSCRIBE, UNSUBSCRIBE, DISCONNECTED, GETCOUNT, RESET
  (`std-commands.yaml`). Di luar rentang itu = perintah privat handler
  (integer kecil, 0x100xx, 0x60001/0x70001, atau berawalan pid) yang
  **opak per handler**, tanpa skema global; plus bentuk legacy u8
  (cmdLogin=1, cmdChallenge=4, cmdOpen=5, cmdGet=7) yang maknanya
  tergantung konteks handler (`commands.yaml`, `profile.yaml`).
- Model dispatch berubah v6→v7: jump table handleCmd v6 23 entri
  (DEFAULT = slot 19 cmdUnknown) vs v7 batas 0x1A/27 kasus (DEFAULT =
  slot 24; perintah baru 0xFE0017 cmdNotifyAck, 0xFE0018 cmdStopGetAll,
  0xFE001A cmdRemoveBundle; 0xFE0019 jatuh ke DEFAULT). Ini bukti
  konkret bahwa rentang perintah standar **bertambah antar era** —
  client tidak boleh menganggap 0xFE0016 batas akhir selamanya.

### 2.2 Transport, handshake, autentikasi

**[TEROBSERVASI]** (`transport.yaml`, `ec-srp5-handshake.yaml`,
`session-crypto.yaml`, `mproxy.yaml`, `commands.yaml`)

- TCP/8291 ke mproxy; framing chunk: `[len:u1][tag:u1][payload]`,
  `len=0xFF` = chunk penuh & berlanjut, chunk lanjutan selalu tag
  0xFF. Tag chunk pertama memilih mode: 0x01 plaintext
  (`[body_length:u2be][M2]`), 0x06 terenkripsi/handshake
  (`[enc_length:u2be][iv:16][ciphertext]`).
- Era autentikasi terbagi tegas di **6.43**: RouterOS <6.43 hanya mode
  plaintext legacy MD5 (tag 0x01); ≥6.43 EC-SRP5 + sesi terenkripsi.
  Alur legacy (dari implementasi pihak ketiga privat yang didrain,
  confidence observed-only): CMD=7 ke `[2,2]` field1="list" (bootstrap
  session id) → CMD=5 cmdOpen ke `[2,2]` → CMD=4 cmdChallenge ke
  `[13,4]` (reply field 9 raw = salt) → CMD=1 cmdLogin ke `[13,4]`
  dengan username field 1, salt field 9, dan field 10 =
  `0x00 || MD5(0x00 || password || salt)` (17 byte). Catatan: nilai u8
  yang sama berarti lain di handler lain (7 = fileOpen & 4 = fileRead
  di mproxy handler-2 era CVE-2018-14847, 6.30.1–6.42.x).
- EC-SRP5: 4 pesan pra-enkripsi, semuanya dibungkus chunk tag 0x06;
  **0x06 hanya tag chunk, tidak diulang di payload** (keyakinan lama
  yang menyisipkannya terbukti ditolak server). Bentuk payload hasil
  dechunk: client1 = `username||0x00||pubkeyX:32||parity:1`;
  server1 = `pubkeyX:32||parity:1||salt:16` (49 byte); client2 &
  server2 = konfirmasi SHA-256 32 byte. Identitas pesan posisional/
  berbasis ukuran, tanpa header panjang di dalam payload.
- Derivasi (tergrounding ganda: disassembly libucrypto 6.49.23+7.25 dan
  900+ login live): Curve25519 bentuk Weierstrass, titik dikirim
  sebagai X Montgomery big-endian + bit paritas Y; skalar ephemeral
  **tidak di-clamp**; `i = SHA256(salt || SHA256(user||':'||pass))`;
  embedding REDP-1 dan nilai bersama `z` memakai encoding
  **minimal-length** (tanpa padding 32 byte — implementasi padded
  gagal ±1/256 login; terbukti 11/900 login divergen diterima server);
  `j = SHA256(clientX || serverX)` selalu client-first di kedua sisi;
  `u=(i·j+sA) mod order`; `secret=SHA256(z)`;
  `clientConfirm=SHA256(j||z)`, `serverConfirm=SHA256(j||clientConfirm||z)`.
  Klien wajib memverifikasi serverConfirm; mismatch = kredensial salah.
- Siklus salt terbagi versi: v7 persisten per user (dibuat saat
  user-create/password-set, stabil lintas reboot); v6 ephemeral
  berputar setelah idle 15–20 detik. Jangan cache salt lintas login
  dengan asumsi salah satu perilaku.
- Dispatch MSCHAP vs SRP berdasarkan panjang reply server1 (33 vs 49
  byte) hidup di **sisi klien** libucrypto (mproxy-sebagai-klien,
  btest, MAC-Telnet keluar); server RouterOS selalu SRP (49 byte) pada
  ±950 login live. Relevan bila kita nanti bicara ke peer non-RouterOS
  atau RADIUS-user — repo tidak mendokumentasikan alur MSCHAP WinBox
  untuk user RADIUS secara tuntas.
- Kripto sesi: dari `secret`, dua pre-key SHA-1 dengan magic string
  Inggris 84 byte (send/receive, byte-identik 6.49.23 & 7.25),
  dipotong 16 byte, diperluas HKDF-SHA1 (RFC 5869, salt/info kosong)
  36 byte → AES key 16 + HMAC key 20 per arah. Plaintext yang
  dienkripsi = `M2 || HMAC-SHA1(msg):20 || padding` dengan padding
  khas: `padLen = 15-((len+20) mod 16)`, ditulis `padLen+1` byte
  bernilai `padLen` (bukan PKCS#7 murni). AES-128-CBC, IV acak 16 byte
  per pesan. Server menegakkan MAC + seluruh byte padding; klien
  **wajib** memverifikasi MAC sebelum percaya isi (implementasi privat
  yang didrain tidak menegakkannya — jangan ditiru).
- Sesudah auth, klien melakukan *source-id adoption*: GET (CMD=7
  legacy) ke `[13,4]` dengan `SYS_FROM=[0, tebakan]`; server
  **menggemakan** tebakan itu apa adanya (terbukti 6.49.23 & 7.25,
  termasuk tabrakan antar sesi) dan nilai itu dipakai di SYS_FROM
  sepanjang sesi (`gui-handlers.yaml` §source-id-adoption). Reply
  adoption juga membawa info sesi/versi (lihat §2.3). `[13,4]` berperan
  ganda: GET = adoption, GETALL = daftar sesi aktif.

### 2.3 Negosiasi versi & capability

**[TEROBSERVASI]** — temuan negatif yang penting: **tidak ada negosiasi
versi/capability formal** yang didokumentasikan repo (tidak ada
handshake "klien menawarkan versi X, server memilih Y"). Yang ada:

1. **Iklan versi minimum di reply login.** Review patch WinBox 3:
   reply login 7.25 mengiklankan minimum WinBox 4.3 dan **klien 3.43
   sendirilah yang menolak sesi**; server tetap bicara protokol lama
   (`work/2026-11-winbox3-patches/README.md` break #1). Di katalog
   kanonis, reply adoption `[13,4]` memuat field string `0x16='4.3'`
   di 7.25/7.26beta4 vs `'3.30'` di 6.49.23, tetapi maknanya masih
   dilabeli **OPEN** ("no reading claimed") di `gui-handlers.yaml`.
   [ASUMSI] Keduanya hampir pasti field yang sama; tetapi secara
   disiplin bukti kita harus memperlakukannya sebagai kandidat kuat,
   bukan fakta terpromosi, sampai diuji sendiri.
2. **Scalar adoption lain yang belum terdekode**: `0x0b` u32 (655358 di
   7.25 & 7.26beta4; 393214 di 6.49.23), banner `0x18='default'`
   (v7 saja), `0x17` arsitektur, `0x15` board, `0x11` platform, dan
   **pesan nested `0x28` khusus v7** (32 entri: array u32 + bank bool
   0x0B–0x1F + skalar) yang seluruh makna fieldnya UNKNOWN — kandidat
   capability bitmap yang belum terbaca (`gui-handlers.yaml`).
3. **Versi RouterOS dibaca, bukan dinegosiasikan**: `[24,1]` field 13
   dan `[24,2]` field 22 (format beda era: "6.49.23 (stable)" vs
   "7.25"), `[24,2]` field 45 minimum-version (v7; kosong/absen di v6
   CHR) (`gui-handlers.yaml` system-identity/system-resource).
4. **Capability per dialog dinyatakan descriptor**: predikat gating
   `.jg` (`pred:{type:'board',value:'CHR'}` memilih dialog License
   CHR vs non-CHR di route sama `[65]`, field 12 dipakai berbeda),
   `nonpublic:1` untuk field pembantu tersembunyi, dan perintah
   CMD_GETPOLICIES (0xFE0001) yang dikirim WinBox 4 saat pertama
   membuka list (`work/2026-11-jg-descriptors/README.md`).
   Semantik reply GETPOLICIES sendiri belum didokumentasikan dalam.
5. **Capability dibuktikan dengan probing, bukan diiklankan**: pola
   repo di mana-mana adalah kirim verb → baca error
   (NOTIMP/UNKNOWNID/BRKPATH/FAILED) → simpulkan dukungan per
   route/versi. Contoh: GETCOUNT menjawab di route yang GETALL/GETOBJ-nya
   NOTIMP; slot jawaban GETCOUNT sendiri terbagi versi (v6: 0xFE0014,
   v7: 0xFE0019).

**[ASUMSI] Implikasi:** desain kita tidak bisa "negosiasi lalu percaya";
harus *detect-and-adapt*: baca versi + field adoption, muat `.jg` dari
router itu sendiri, lalu perlakukan setiap verb/field sebagai
terbukti-hanya-setelah-reply, dengan fallback error yang anggun.

### 2.4 Perubahan RouterOS 7.25 (minimum WinBox 4.3)

**[TEROBSERVASI]** (`README.md`, `work/2026-11-winbox3-patches/README.md`
— review statis atas dua proyek patch + forum; **tidak ada binary patch
yang dijalankan** oleh review itu)

Lima break yang disepakati kedua proyek patch, semuanya di lapisan
**gate/parser klien**, bukan grammar wire M2:

1. Reply login mengiklankan minimum WinBox 4.3; klien 3.x menolak
   sendiri (server tetap protokol lama) — lihat §2.3.1.
2. Skin router diregenerasi dengan konstruk JSON baru yang meng-crash
   parser skin 3.x; 7.25 tidak pernah menjawab `skins/<nama>.json`
   sehingga login menggantung di "Downloading skin...". WinBox 4.4
   pun menerima "cannot open source file" untuk `skins/default.json`
   (`work/2026-11-jg-descriptors/README.md` §WinBox 4).
3. Generator descriptor `.jg` membuang field `title` redundan
   (minifikasi) → WinBox 3.43 `strlen(NULL)` di tiga tempat; fallback
   yang benar `title ?: name`.
4. Tipe field descriptor baru (`bigfixedpoint`, `bignumberrange`,
   `biginterval`, `tags`/`tag`, `enmbools`), tipe konversi baru
   `u32_u32vector`, dan konstruk Power-Cycle (`multinumber` tanpa id,
   `multicmdsrc` referensi-per-nomor-slot) menabrak assert 3.43.
5. Router tidak lagi mengirim sprite ikon WinBox (WinBox 4 membawa
   sendiri).

Repo menegaskan: transport, handshake, dan kripto sesi **tidak
terpengaruh** sejauh kedua proyek menunjukkan; login/query native yang
berhasil di 7.25 **tidak** membuktikan kompatibilitas GUI penuh.
Untuk kita ini kabar baik sekaligus peringatan: protokol intinya
stabil, tetapi permukaan descriptor/skin/ikon adalah tempat drift
antar rilis benar-benar terjadi — parser descriptor wajib toleran
terhadap tipe/konstruk tak dikenal (skip/degrade, jangan crash).

Konteks versi lain yang relevan lintas era **[TEROBSERVASI]**:

- Pid proses version-scoped: v6 dari konfigurasi loader `.x3`
  (layout per-paket `nova/etc/loader/<pkg>.x3`), v7 terkompilasi di
  registry PR/HD libumsg (138 entri pid 2–172, 296 binding menu/98
  menu); tidak ada tabel alias statis — alias/shim adalah state
  boot-time loader; worker PPP/IPsec/sertifikat hidup di blok shim
  persisten pid 1024–1030. Jangan hard-code pid lintas versi;
  pid 61 adalah contoh perbedaan v6/v7 yang diketahui
  (`processes.yaml`, `profiles/winbox-ipc/README.md`).
- `user`=13 stabil sejak 6.43.45; `[13,6]`=UserPrefs WinBox vs
  `[13,7]`=WebUserPrefs WebFig; `[120]`=quickset; mepty=76.
- Drift perilaku terukur v6↔v7: salt (§2.2), `count=0` GETALL
  (v7: nol baris; v6 `[20,0]`: semua baris), slot jawaban GETCOUNT,
  notifikasi ke sesi pengubah (v7: ya; v6: tidak + SYS_ORIGINATOR),
  kata filter pada SUBSCRIBE (v7 memilih grup status; v6 diabaikan),
  MOVEOBJ before-id (v7 mengurutkan ulang; v6 ack tapi diam),
  format build-time/board-name/version-string, sumber history
  `api:` (7.25) → `rest:` (7.26beta4).

### 2.5 Handler GUI & path `[24,x]` dkk.

**[TEROBSERVASI]** (`gui-handlers.yaml`, `processes.yaml`,
`profiles/winbox-ipc/README.md`)

- Katalog kanonis: **50 handler GUI** terkatalog, 34 di antaranya punya
  ≥1 field terpetakan, 355 entri field (180 bernama, 175 `unknown-*`
  pada hitungan 2026-11-02/06; sesudah promosi `.jg`, 51 `unknown-*`
  tersisa yang tidak muncul di dialog `.jg` mana pun). Bandingkan
  dengan 296 binding menu registry v7 dan 466 alamat handler yang
  di-probe — katalog ini dalam di handler yang paling dipakai WinBox,
  tipis secara keseluruhan (<1% proksi dari 37.240 argumen CLI).
- Handler terkatalog (nama → route): system-resource `[24,2]`,
  system-identity `[24,1]`, routerboard `[24,17]` (atribusi suspect),
  license `[65]`, interface `[20,0]`, ip-address `[20,1]`,
  ipv6-address `[20,37]`, bridge-port `[16,2]`, bridge-host `[16,3]`,
  bridge-vlan, system-clock `[24,0]`, default-config `[24,8]`,
  updater `[24,24]`, neighbor-discovery-settings (bagian `[20,17]`),
  packet/connection-mark registry, sim `[20,107]`, QoS
  `[20,114/115/120/121/122/126]`, sms `[20,125]`, boot-flags `[24,10]`,
  unknown `[24,14]`, `[24,16]`, ros-mode/safepkgs `[24,31]`,
  sysnote `[24,33]`, dbrd-holder `[24,35]`, fcc `[24,38]`,
  security-advisory `[24,34]`, user-list `[13,1]`, user-group `[13,2]`,
  policy-catalog `[13,3]`, active-sessions `[13,4]`, user-prefs
  `[13,6]`/`[13,7]`, modem-aux `[20,61]`, dns-settings `[14,2]`,
  snmp-settings `[34]`, address-list `[20,35]`, filter `[20,3]`,
  nat `[20,5]`, raw `[20,87]`, calea `[20,39]`, dan beberapa unknown
  `[20,32/124/134]`, `[13,5/8/9]`, `[2,1]`.
- Keluarga `[24,x]` = proses sys2/"management" (pid 0x18): clock 0,
  identity 1, resource 2, default-config 8, boot-flags 10,
  unknown 14/16, routerboard 17, updater 24, ros-mode 31, sysnote 33,
  security-advisory 34, dbrd-holder 35, fcc 38. Beberapa masih
  `role-open`/`homeless`/`identified-chr-empty` — bahkan di keluarga
  yang paling digali, belum semua handler teridentifikasi.
- Satu route bisa melayani banyak menu: `[20,17]` adalah singleton
  net-settings bersama untuk /ip settings, /ipv6 settings, conntrack,
  discovery-settings, dan bridge settings (dibuktikan oracle undo +
  dialog `.jg`). Sebaliknya satu menu bisa tersebar ke beberapa route
  lewat enum dinamis `values:{type:'dynamic',path:[...]}`.
- Template descriptor: `{path:[20,0],generic:'iface'}` + sub-dialog
  `inherit:'iface', typevalue:N` (bridge=12, VLAN=30; pola sama untuk
  ppp/file/file2/route). Field namespace-0 pada route template
  bertabrakan antar sub-dialog — identitas field harus menyertakan
  konteks dialog/typevalue, bukan hanya route+nomor.
- Menulis: baris tabel dialamatkan row-id `0xFE0001` via verb slot-7
  (SETOBJ/ADDOBJ/REMOVEOBJ/MOVEOBJ); singleton via CMD_SET 0xFE000E.
  **SET dengan field salah tipe diabaikan diam-diam** (tanpa error pada
  kasus teruji); ack SET berbentuk SYS-only yang identik untuk tulis
  efektif maupun yang diabaikan — **wajib read-back** untuk membuktikan
  tulisan. WinBox 4 mengirim SETOBJ berisi *semua* field dialog yang
  tidak `ro` (termasuk field status tersembunyi), hanya bila berubah.
- Persistensi jebakan: baris yang dibuat via M2 **tanpa** owner token
  `0xFF001E` persisten lintas reboot (konfigurasi sungguhan); **dengan**
  token = ephemeral, di-tombstone saat boot berikutnya oleh sstore
  (`/rw/store/cfg.*`). Row-id tombstone tidak dipakai ulang otomatis.
  Untuk client kita: setiap ADDOBJ harus keputusan sadar soal token.

### 2.6 Membaca tabel/form: query, pagination, notifikasi

**[TEROBSERVASI]** (`gui-handlers.yaml` §request-shape,
`std-commands.yaml`, `std-keys.yaml`, `work/2026-11-jg-descriptors/README.md`
§WebFig/Native/WinBox 4 — terkonfirmasi di 6.49.23, 7.25, 7.26beta4
untuk workflow Bridge)

- Bentuk dasar: request membawa SYS_TO, SYS_FROM=`[0,source_id]`,
  SYS_REPLYEXP=true, SYS_REQID pilihan klien (digemakan), SYS_CMD.
  Singleton: CMD_GET 0xFE000D → satu pesan flat. List: CMD_GETALL
  0xFE0004 → baris di `0xFE0002` (msg-array tcode 0xA8), tiap baris
  pesan M2 sendiri dengan row-id `0xFE0001` (render `*<hex>`).
  Dialog edit: CMD_GETOBJ 0xFE0002 `{0xFE0001=row}` (WinBox 4 mengulang
  tiap 1 dtk selama dialog terbuka). Defaults baris baru: GETALL
  dengan bit29 `0x20000000` + count/maxobjs 0 → `0xFE001D`
  STD_FIRST_ROW + `0xFE0019` count, tanpa baris.
- **Pagination**: GETALL polos bekerja di semua list handler teruji.
  `0xFE0004` count = head-limit (di-clamp ≤1000; `count=0` beda era,
  hindari). Trunkasi oleh count atau cap ±16 KB menyertakan token
  lanjutan `0xFE0003`; **ikuti token terbitan server** (menamai baris
  berikutnya yang belum terkirim; memakai baris terakhir terkirim bisa
  mengulang). Validasi start per-handler: `[20,1]` memvalidasi row-id
  inklusif, `[20,0]` lower-bound tanpa validasi dalam urutan pohon
  (class, name) — urutan reply bukan urutan buat/nama sederhana;
  urutkan sendiri by row-id bila membandingkan. Total `0xFE0019`
  hadir per-handler (absen di `[20,0]` termasuk reply tertrunkasi),
  bukan universal. Cookie paging `0xFE0015` dan PAGENO/PAGE
  `0xFE000E/0xFE000F` bernama di skema tetapi belum teramati dipakai
  klien nyata (WebFig mengikuti `0xFE0003`; `mfe0015` tidak terlihat).
- **Kata filter `0xFE000C`** (default 5): bit `0x2` memilih grup
  status (field id ≥0xC8) di baris GETALL maupun notifikasi (7.x);
  tanpa bit itu baris config-only. WebFig mengirim
  `0x10000005|refetchonopen|refreshfilter` dari `.jg`; WinBox 4
  mengirim kata dialog yang sama (mis. `[16,2]` 0x10000007,
  `[20,0]` 0x1004000F). Bit 0x8/0x40000 tidak mengubah apa pun di CHR
  (mungkin grup khusus hardware). Kata yang sama di route lain bisa
  jadi selektor per-handler (bit28 di `[24,31]`). Filter baris khusus
  `[20,0]`: `0x10001` exact type, pasangan bitmask
  `0x10002/0x10011` dan `0x10003/0x10012`.
- **Query**: dialog `.jg` bertipe `query` ada 21/29/46 dialog
  (6.49.23/7.25/7.26beta4) — pola start/poll/cancel dengan perintah
  privat handler (mis. IP Scan `[101,1]` startcmd=1 cancelcmd=2),
  di samping tipe `action` (CMD_START/POLL/CANCEL standar), `map`
  (list), `item` (singleton), `doit` (one-shot), `lookup`, `statusbar`
  (`conversation-census.md`). Kunci STD_QUERY `0xFE0016` (nested msg)
  dan STD_QUERY_OP `0xFE0017` bernama `documented` tetapi semantik
  operandnya **belum terdekode** di repo. Jadi "query" untuk
  ping/traceroute/scan dsb. adalah keluarga perintah privat per
  dialog yang dideklarasikan `.jg`, bukan satu verb universal yang
  sudah terpetakan.
- **Notifikasi**: CMD_SUBSCRIBE 0xFE0012 per path (sekali per sesi per
  path di WebFig; WinBox 4 subscribe ulang tiap reopen, dengan kata
  filter dialog + `0xFF0017=true` snapshot + `0xFF0012=1000`).
  Perubahan tiba sebagai CMD_NOTIFY 0xFE000B ±0,2 dtk sesudahnya,
  FROM=path, tanpa SYS_REQID, TO=alamat subscriber native
  (`[0,source_id]`; WebFig melihat TO=[] via long-poll /jsproxy).
  Baris notifikasi = config-only kecuali ada subscription ber-bit
  status di path itu (berlaku untuk *semua* subscriber path tsb. di
  7.x). Map terurut menyertakan `0xFE0005` next-id (0xFFFFFFFF =
  terakhir); penghapusan = baris `{0xFE0001, 0xFE0013=1}` (u32, bukan
  bool); ADD/MOVE hanya menotifikasi baris itu sendiri. Snapshot:
  SUBSCRIBE dengan `0xFF0017=true` langsung dijawab satu NOTIFY berisi
  semua baris + count (kunci pemulihan WinBox 4 sesudah reconnect);
  subscribe pengulangan kunci yang sama tidak mengirim snapshot lagi.
  Kunci subscription = (sesi, path, kata filter); UNSUBSCRIBE hanya
  melepas kata yang cocok; tutup sesi melepas semua. Perbedaan era:
  v6 tidak menotifikasi sesi pengubah + menyertakan SYS_ORIGINATOR;
  v7 menotifikasi juga pengubahnya.
- **Autorefresh** berdampingan dengan notifikasi: 96/430 dialog map
  7.25 mendeklarasikan `autorefresh` (umumnya 1000 ms); WinBox 4 dan
  WebFig sama-sama polling GETALL berkala di atas subscription.
  Keepalive WebFig: CMD_NOOP ke `[1]` tiap 20 dtk.
- **Undo `[17]`** sebagai oracle: subscribe `[17]` memutar ulang
  history (hanya subscriber pertama; cap 100 baris; GETALL paging
  20/halaman), tiap baris membawa teks CLI, inversnya, sumber, dan
  request M2 native `m1` + invers `m2`. Undo/redo = perintah privat
  0x80001/0x80002, peek 0x80007/0x80008 (`undo.yaml`). Ini juga
  mekanisme yang memungkinkan pemetaan menu→route/field secara
  sistematis, dan kandidat fondasi fitur undo kita — dengan catatan
  perilaku 6.49 belum dicek.

### 2.7 Descriptor `.jg` (dan `.jq`)

**[TEROBSERVASI]** (`work/2026-11-jg-descriptors/README.md`,
`conversation-census.md`)

- Router mengirim skema UI-nya sendiri: `roteros.jg` + satu `.jg` per
  paket terpasang. WinBox menerimanya lewat sesi (route `[2,2]`
  `list` lalu file `.jg.gz` yang belum ada di cache
  `~/.cache/MikroTik/WinBox/guifiles`, dikunci nama unik ber-hash);
  WebFig mengambil `/webfig/list` (tanpa login) lalu
  `/webfig/<unique>.jg`. Sembilan nama unik sama antara WinBox 4.4 dan
  WebFig pada build 7.25 yang sama.
- Sintaks: literal objek JavaScript (kunci tak berkuot/numerik, string
  kuot tunggal) — bukan JSON/JSON5; harus diparse tanpa `eval`.
- Node dialog: `path:[sys,handler]` + `type`
  (item/map/action/doit/query/lookup/statusbar/…); field id = huruf
  tipe + kunci hex (identitas bertipe §2.1); enum bisa statis atau
  dinamis dari route lain; template/inherit/typevalue (§2.5);
  predikat gating board/dll.; `nonpublic` untuk field tersembunyi.
  Yang **tidak** ada di file: aturan layout dan perilaku klien —
  "how WinBox reads each attribute is not sent over the network".
- Skala: route 465 (6.49.23) / 498 (7.25) / 667 (7.26beta4 semua
  paket); field id ±7,1k/9,3k/11,8k. Pada sembilan file yang sama-sama
  disajikan 7.25 & 7.26beta4: route sama 498, field +99. Paket ekstra
  menambah route (dude 42, wlan6 36, iot 30, cmr 22, container 14,
  userman5 14, dst.) — katalog menu **bergantung paket terpasang**,
  bukan hanya versi.
- Akurasi: diff bertipe terhadap katalog manual — sesudah promosi,
  201 agree, 25 name-differs (sengaja: nama CLI dipertahankan, teks
  `.jg` jadi `label:`), 17 jg-unnamed, 113 yaml-only (terlihat di wire,
  tak ada di dialog `.jg`), 0 type-differs. Semua enum YAML yang juga
  ada di `.jg` sepakat di semua nilai; `.jg` menambah nilai yang belum
  pernah teramati. Kesimpulan repo: klaim "`.jg` menamai hampir semua
  yang dipetakan manual" **berlaku untuk penamaan & enum**, tidak untuk
  field wire-only, perilaku versi, semantik tulis, atau notifikasi —
  itu tetap butuh probe.
- Sensus percakapan dialog 7.25: 430 map, 105 item, 32 action,
  59 doit, 29 query; perintah standar terdeklarasi semuanya ada di
  `std-commands.yaml`; mayoritas perintah terdeklarasi adalah opcode
  privat handler yang dinamai `.jg` (mis. `[20,0]`: 2 Blink, 10 Reset
  Traffic Counters, 1006 Cable Test start/poll/cancel).
  `0xFFFFFFFF` = langkah dinonaktifkan dialog.
- Drift descriptor 7.25: minifikasi `title`, tipe field/konversi baru
  (§2.4). Rencana repo sendiri: diff `.jg` antar versi untuk melacak
  field yang ditambah/dibuang tiap rilis.
- **`.jq`: tidak ditemukan.** Grep teks `.jq` di seluruh repo nol
  hasil; tidak ada file, skema, atau penyebutan format descriptor
  kedua. [ASUMSI] Bila `.jq` adalah format descriptor era lain
  (mis. WinBox 3/RouterOS lama) atau ekstensi cache klien, m2ir tidak
  bisa jadi sumbernya — perlu riset terpisah dari artefak klien/router
  era tersebut, dan parser kita sebaiknya memperlakukan ekstensi tak
  dikenal sebagai varian descriptor yang di-skip aman sampai terbukti.

### 2.8 Safe Mode, terminal, MAC connect, RoMON, CDB

- **Safe Mode: [TEROBSERVASI] belum dicakup.** Satu-satunya penyebutan
  substantif: rencana membaca `wfig.js` WebFig untuk perilaku query/
  subscription/terminal/Safe Mode; "m2ir does not cover Safe Mode yet"
  (`work/2026-11-jg-descriptors/README.md` §Next steps #4). Tidak ada
  route, perintah, atau semantik Safe Mode di YAML kanonis. Ini gap
  paritas yang harus kita riset sendiri (kandidat: perilaku WebFig/
  WinBox 4 teramati + oracle `[17]`).
- **Terminal: [TEROBSERVASI] hanya seed.** Proses mepty pid 76 di
  kedua versi teruji; terminal bicara perintah privat pada path polos
  `[76]` (tanpa handler bernomor 0–6; GET default NOTIMP). Dua nama
  perintah terdokumentasi: `meptyLogin=0x0A0065`, `meptyData=0x0A0067`
  (`commands.yaml`, `processes.yaml`). Byte atas 0x0A tidak cocok pid
  mepty v6 (0x4C; 0x0A = discover di 6.49.23) — fosil/dispatch bersama
  yang belum terjelaskan dan butuh sesi terminal untuk dijawab.
  Payload login/data, resize, sinyal, dan siklus hidup sesi **tidak**
  didokumentasikan; repo menyebutnya "separate protocol, only seeded"
  dan memarkirnya. Konsumen eksternal centrs pun menandai
  winbox-terminal `not-started` (`profiles/winbox-ipc/README.md`).
- **MAC connect / MAC-WinBox: [TEROBSERVASI] hanya lead.** Tidak ada
  profil kanonis; inventaris sumber menunjuk skrip MAC-WinBox/MACServer
  pendamping blog n0p sebagai kandidat bila layer-2 dimodelkan
  terpisah (`profiles/README.md`,
  `work/2026-05-winbox-nova-sources/winbox-nova-source-inventory.md`).
  Yang terhubung: EC-SRP5 yang sama dipakai MAC-Telnet/bandwidth-test
  di centrs (autentikasi bersama ≠ transport MAC-WinBox terpetakan),
  dan enum `via` sesi aktif `[13,4]` memuat nilai `romon`/`tikapp`.
  Discovery MNDP sendiri terdokumentasi baik (TLV 1–19, scope
  6.49–7.26beta5) sebagai fondasi daftar neighbor.
- **RoMON: [TEROBSERVASI] hanya bentuk tersimpan, bukan protokol
  tunnel.** CDB memuat record neighbor/target RoMON — "one of the few
  places RoMON has a public, parseable shape" — tetapi struktur record
  tersimpan tidak membuktikan protokol tunnel-nya; tidak ada profil
  kanonis (`profiles/winbox-cdb/README.md`, `profiles/README.md`,
  `DESIGN.md` menyebut "suspected RoMON tunneling"). WinBox 4 punya
  opsi "RoMON agent" di login; capture RoMON/MAC belum pernah
  dijalankan dalam riset `.jg` step 5.
- **CDB address book: [TEROBSERVASI] placeholder.** Diketahui: grammar
  `nv::message` yang sama, semantik field beda, varian terenkripsi RC4
  opsional; magic `0d f0 1d c0` (terbuka) vs `0d f0 11 40`
  (terenkripsi); diskriminator `recordType` di tag 1 dengan tipe
  termasuk MAC target, IP admin, IP user, RoMON neighbor/target
  (`profiles/winbox-cdb/README.md`). Belum ada YAML field kanonis;
  rujukan implementasi eksternal centrs (reader+test, revisi terpin)
  dan lead WBX: magic WBX `0f10c0be`, CDB `0df01dc0`, prefix record
  `M2`, field CDB 1/2/3/4/8/9/11/12 dari host/login/pwd/note/group;
  WBX-tools memarse separator `00 00`, tiga layout TLV L2/L1/L0, field
  group/host/login/password/keep/note/type/secure-mode
  (`work/2026-05-winbox-nova-sources/winbox-nova-source-inventory.md`).
  [ASUMSI] Untuk paritas address book kita perlu drain sendiri dari
  file CDB/WBX hasil WinBox 3 & 4 (termasuk varian terenkripsi dan
  field workspace/RoMON), dengan fixture tersanitasi — jangan
  mengandalkan placeholder ini.

---

## 3. Gap & hal belum diketahui menurut repo sendiri

### 3.1 Sistem confidence/evidence

**[TEROBSERVASI]** (`DESIGN.md` §4) Setiap entitas berlabel:
`documented` (dinamai sumber publik), `inferred` (turunan fakta
terdokumentasi), `observed-only` (stabil di capture nyata, tak ada
sumber yang menjelaskan), `guessed` (tebakan tanpa grounding, jangan
dipercaya), `superseded` (keyakinan lama yang kini diketahui salah,
disimpan sebagai revision-history). Hitungan grep teks saat riset ini
di `physical/`+`profiles/`: 346 documented, 198 observed-only,
10 inferred, 5 guessed (termasuk MNDP/Dude). Hitungan historis profil
WinBox (2026-11-02): 288 entri ber-confidence (150 documented,
135 observed-only, 3 inferred), 623 referensi evidence, 72
revision-history. Artinya: **mayoritas pengetahuan handler/field
bersifat observed-only dengan scope versi sempit** — bukan spesifikasi
vendor. Sebagian evidence bersumber implementasi privat tak publik
atau sumber privat yang tidak tersedia publik (`llms.txt`), sehingga
tidak semua klaim bisa direproduksi dari repo saja.

### 3.2 Gap cakupan yang diakui

**[TEROBSERVASI]**

- Envelope nyaris lengkap (51 kunci SYS/STD, 23 perintah, 13 error),
  tetapi field konfigurasi per-handler adalah ekor panjang: 355 field
  terpetakan vs 296 binding menu / 466 alamat ter-probe / ±9,3k field
  id `.jg` 7.25. Gap-nya handler & field yang belum di-probe, bukan
  kunci karangan (`profiles/winbox-ipc/README.md` §Coverage).
- Diparkir eksplisit: bentuk baris RouterBOARD penuh (butuh hardware
  asli; lead `[24,35]`), driver handler-134 (40 probe negatif; butuh
  peer LTE/CAPsMAN/PPP atau capture WinBox-native), bukti lisensi
  trial `nlevel` (butuh kredensial), terminal mendalam, dan
  nano-residu (motif ssld, pesan pengaktif hid-100, situs append
  alias-vector, periode persis timer GC, keanggotaan zombie-set).
- Belum teruji/terbuka di permukaan yang sudah disentuh: semantik
  STD_QUERY/QUERY_OP, cookie paging `0xFE0015`, error GETALL &
  refetch baris kosong, kunci Q/R (hardware), perilaku WinBox di
  7.26beta4 & build Mac, RoMON/MAC, makna field adoption
  `0x16/0x0b`/nested `0x28`, semantik reply GETPOLICIES, apakah router
  mengabaikan field status yang ditulis balik WinBox di SETOBJ,
  `[17]` di 6.49, perintah undo 0x80003–0x80006, cap history tetap
  atau setting, STD_UNDOID diisi aliran apa, route `[17]` dimiliki
  binary apa.
- Profil placeholder: `winbox-cdb` (tanpa YAML field), `concepts`
  (tanpa identitas semantik). Dude on-disk baru katalog awal.
  Dissector Wireshark & session-secret exporter masih proposal
  (capture pasif + password umumnya tidak cukup mendekripsi sesi
  karena skalar ephemeral).
- Review patch 7.25 bersifat statis: binary patch tidak dijalankan,
  konfirmasi dinamis tidak ada, ada kontradiksi terbuka
  (`interworking.realms-raw`). Native query di 7.25 ≠ kompatibilitas
  GUI WinBox 3.
- Scope bukti: CHR x86 dominan; hardware asli hanya sentuhan terbatas
  (7.16.2 mipsbe LTE, observasi MNDP board). Arsitektur lain
  (ARM/MIPS RouterBOARD), paket ekstra, dan peer nyata
  (LTE/CAPsMAN/PPP) adalah wilayah tipis. Era <6.43 hanya legacy MD5
  dari drain pihak ketiga; era 3.xx–6.42 praktis belum terpetakan
  selain permukaan mproxy CVE dan pid contoh. Era >7.26beta5: kosong.

---

## 4. Implikasi desain dinamis lintas versi untuk SMI WinBox Rust

Semua butir di bab ini **[ASUMSI]** (keputusan desain kita yang
diturunkan dari temuan §2–3), kecuali ditandai lain.

### 4.1 Adapter per era protokol, digerakkan deteksi — bukan tebakan versi

Pisahkan lapisan yang terbukti stabil dari yang terbukti drift:

1. **Inti stabil (satu implementasi):** grammar M2 bertipe
   (typed-key), framing chunk, EC-SRP5 + kripto sesi (≥6.43),
   envelope SYS/STD, verb standar, model subscribe/notify/pagination.
   [TEROBSERVASI] Lapisan ini tidak berubah di 7.25 dan konsisten
   6.49.23↔7.26beta4 pada workflow teruji.
2. **Adapter era autentikasi:** `<6.43` legacy MD5 plaintext
   (alur cmdGet/cmdOpen/cmdChallenge/cmdLogin) vs `≥6.43` EC-SRP5.
   Pemilihan era jangan hanya dari string versi: coba jalur aman
   dulu, baca bentuk reply (tag chunk, panjang server1 33 vs 49),
   dan gagal secara eksplisit — jangan pernah menurunkan ke plaintext
   diam-diam pada router yang mendukung SRP.
3. **Adapter perilaku v6 vs v7** sebagai flag capability hasil deteksi,
   bukan `if version >= 7` tersebar: slot jawaban GETCOUNT, `count=0`,
   notifikasi-ke-pengubah + SYS_ORIGINATOR, kata filter di SUBSCRIBE,
   MOVEOBJ before-id, siklus salt, registry pid (`.x3` vs libumsg),
   rentang perintah standar (0xFE0017+). Setiap flag diisi dari
   probe/reply pertama dan di-cache per sesi.
4. **Era descriptor:** parser `.jg` toleran-minifikasi (`title ?: name`),
   tipe field/konversi tak dikenal → kontrol degrade/skip dengan
   label mentah, bukan crash; skin & ikon jangan diasumsikan disajikan
   router (bawa sendiri); `.jq`/ekstensi asing → skip aman sampai
   formatnya terbukti. Cache descriptor dikunci nama unik ber-hash
   dari router, diinvalidasi per koneksi/build.
5. **Masa depan >7.25:** perlakukan field adoption `0x16` (kandidat
   minimum-version) dan nested `0x28` sebagai sinyal yang dibaca &
   dicatat, bukan gerbang keras yang menolak router lebih baru;
   perintah/field/tcode baru harus jatuh ke jalur unknown yang anggun
   (§4.2), dan katalog route dibangun dari `.jg` router itu sendiri
   sehingga menu/paket baru muncul tanpa rilis klien baru.

### 4.2 Parser toleran & pelestarian unknown

- Kunci map = `(full_key, type_class, is_array)`; duplikat typed-key
  yang sama dipertahankan sebagai daftar (nested `0x28` memuat `0x66`
  berulang), bukan ditimpa.
- Field tak dikenal di baris/form: simpan mentah (typed-key + nilai
  terdekode generik) dan tampilkan sebagai baris mentah bila perlu;
  saat SETOBJ meniru WinBox (kirim semua field non-`ro`), jangan
  mengarang field yang tidak dibaca — dan uji read-back selalu,
  karena ack tidak membuktikan tulisan (§2.5).
- Tcode tak dikenal (0x80/0x90/0xB0 dan seterusnya): karena panjang
  payload tak diketahui, pesan itu tidak bisa di-skip dengan aman di
  tengah stream — gagalkan pesan tersebut, catat byte mentahnya untuk
  diagnosis, jaga sesi tetap hidup bila framing chunk masih sinkron,
  dan jangan menebak layout array. Ini titik di mana "toleran" berarti
  *gagal terisolasi*, bukan *lanjut membabi buta*.
- String/bytes: hormati length-prefix, validasi batas nested,
  cap kedalaman rekursi & ukuran pesan (cap server ±16 KB untuk
  GETALL bukan janji untuk semua reply), UTF-8 lossy hanya untuk
  tampilan — simpan byte asli untuk round-trip.
- Error adalah data: NOTIMP/UNKNOWNID/BRKPATH/FAILED + errstr
  dipetakan ke keadaan UI per dialog (mis. dialog tutup saat
  UNKNOWNID + removal-notify), bukan dialog error global. Korelasi
  reply wajib SYS_REQID; frame tak diminta (NOTIFY, pasangan
  DISCONNECTED zombie) dirutekan terpisah dan tidak boleh
  disalahartikan sebagai reply.
- Kripto: verifikasi MAC + padding penuh sebelum parse; skalar
  ephemeral dari CSPRNG; encoding REDP-1/`z` minimal-length persis;
  jangan cache salt/secret lintas sesi.

### 4.3 Model data/UI dinamis dari descriptor

- Bangun pohon menu/dialog dari `.jg` router tersambung (route, tipe
  dialog, field bertipe, enum statis/dinamis, template/inherit/
  typevalue, predikat gating, autorefresh/refreshfilter/ordered/
  removable, perintah privat bernama). Katalog statis hasil riset
  (termasuk m2ir) hanya jadi *overlay* penamaan/semantik tulis untuk
  field wire-only dan handler tanpa dialog — bukan sumber menu utama.
- Siklus list meniru perilaku teramati WinBox 4: defaults-GETALL →
  GETPOLICIES → SUBSCRIBE(berkata + snapshot) → GETALL; notifikasi
  merge by row-id (`0xFE0013` hapus, `0xFE0005` pindah-sebelum);
  autorefresh GETALL sesuai descriptor; UNSUBSCRIBE saat jendela
  tutup; reconnect = login ulang + snapshot untuk membangun ulang
  list (perubahan selama putus tidak dinotifikasi).
- Pagination selalu mengikuti token server `0xFE0003`, count eksplisit
  >0, dan jangan mengandalkan `0xFE0019`/urutan reply.
- Tulis: SETOBJ/SETOBJ/ADDOBJ/REMOVEOBJ/MOVEOBJ dengan keputusan
  owner-token eksplisit; verifikasi read-back; tampilkan errstr
  server apa adanya. Undo `[17]` layak jadi fitur kelas-satu
  (peek/undo/redo) sesudah perilaku v6-nya kita buktikan sendiri.
- Fallback berlapis bila descriptor/verb tidak tersedia: dialog
  generik dari baris mentah (typed-key + nilai) → form dari overlay
  statis → pesan "tidak didukung di RouterOS ini" yang menyebut
  route/verb/error persis. Tidak ada tombol mati tanpa penjelasan.

### 4.4 Yang wajib riset/PoC sendiri sebelum klaim paritas

Diurutkan dari risiko paritas terbesar, semuanya di luar bukti m2ir:

1. Safe Mode (route/perintah/semantik, interaksi dengan undo).
2. Terminal mepty `[76]` tuntas (login/data/resize/sinyal, byte-atas
   0x0A, perilaku lintas era).
3. MAC connect & RoMON tunnel (transport layer-2, discovery,
   agent), plus CDB/WBX address book penuh (terenkripsi, workspace,
   record RoMON) dan format `.jq` bila memang ada di era target.
4. Era <6.43 secara live (legacy MD5, pid/handler lama, descriptor
   era itu) dan sampel hardware asli lintas arsitektur/paket.
5. Makna field adoption `0x16/0x0b`/nested `0x28`, semantik
   GETPOLICIES, STD_QUERY, dan perilaku router >7.26 (begitu tersedia)
   — dengan fixture replay tersanitasi gaya m2ir untuk tiap era yang
   kita dukung, supaya regresi lintas versi terdeteksi otomatis.

---

## 5. Daftar sumber utama yang dibaca

`README.md` · `DESIGN.md` · `AGENTS.md` · `llms.txt` ·
`profiles/README.md` · `profiles/winbox-ipc/README.md` ·
`profiles/winbox-ipc/{profile,transport,ec-srp5-handshake,session-crypto,gui-handlers,std-commands,commands,mproxy,undo}.yaml` ·
`profiles/winbox-ipc/{sys-keys,std-keys,processes}.yaml` (grep terarah) ·
`physical/nv-message.yaml` · `profiles/winbox-cdb/README.md` ·
`work/2026-11-jg-descriptors/README.md` ·
`work/2026-11-jg-descriptors/conversation-census.md` (kepala) ·
`work/2026-11-winbox3-patches/README.md` ·
`work/2026-05-winbox-nova-sources/winbox-nova-source-inventory.md` (grep terarah).
