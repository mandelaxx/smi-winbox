<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0f172a,50:b91c1c,100:0f172a&height=180&section=header&text=SMI%20WinBox&fontSize=64&fontColor=ffffff&fontAlignY=38&desc=Client%20WinBox%20clean-room%20%C2%B7%20murni%20Rust%20%C2%B7%20anti-relog&descAlignY=58&descSize=16" width="100%"/>

### ⚡ Ditulis ulang dari nol dalam Rust murni oleh **Muhammad Mandela**

**[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** — Jasa Setting MikroTik & Jaringan Remote

[![Rust](https://img.shields.io/badge/Rust-murni-DEA584?style=for-the-badge&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![RouterOS](https://img.shields.io/badge/RouterOS-3.xx_%E2%86%92_masa_depan-1e40af?style=for-the-badge)](#-dinamis-lintas-versi-routeros)
[![Paritas](https://img.shields.io/badge/paritas-187_menu_%C2%B7_838_form-15803d?style=for-the-badge)](#-inventaris-paritas)
[![Anti-Relog](https://img.shields.io/badge/anti--relog-by_design-b91c1c?style=for-the-badge)](#-anti-relog-by-design)
[![Platform](https://img.shields.io/badge/Windows-native-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#-status-pengembangan)


<img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=18&duration=2600&pause=900&color=B91C1C&center=true&vCenter=true&width=720&lines=Anti-relog+by+design;Dinamis+RouterOS+3.xx+sampai+masa+depan;187+menu+%C2%B7+838+form+%C2%B7+paritas+100%25;Murni+Rust+%C2%B7+satu+binary+native" alt="SMI WinBox highlights"/>

<a href="https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp-Order_Jasa_Setting_MikroTik-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>
<a href="https://settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%8C%90_settingmikrotikindonesia.com-Kunjungi_Website-0f172a?style=for-the-badge" alt="Website"/>
</a>

**Garansi 30 hari · Coba dulu 24 jam tanpa DP · Pengerjaan remote 1–3 jam**

</div>


<div align="center">

![GitHub stars](https://img.shields.io/github/stars/mandelaxx/smi-winbox?style=for-the-badge&color=b91c1c)
![GitHub forks](https://img.shields.io/github/forks/mandelaxx/smi-winbox?style=for-the-badge&color=0f172a)
![GitHub last commit](https://img.shields.io/github/last-commit/mandelaxx/smi-winbox?style=for-the-badge&color=15803d)
![GitHub repo size](https://img.shields.io/github/repo-size/mandelaxx/smi-winbox?style=for-the-badge&color=1e40af)

</div>

---

## 📖 Daftar Isi

- [Apa ini?](#-apa-ini)
- [Kenapa dibuat?](#-kenapa-dibuat)
- [Anti-relog by design](#-anti-relog-by-design)
- [Dinamis lintas versi RouterOS](#-dinamis-lintas-versi-routeros)
- [Paritas fitur 100%](#-paritas-fitur-100)
- [Arsitektur](#-arsitektur)
- [Aman](#-aman)
- [Status pengembangan](#-status-pengembangan)
- [Teknologi](#-teknologi)
- [FAQ](#-faq)
- [Butuh jasa setting MikroTik?](#-butuh-jasa-setting-mikrotik)

---

> [!IMPORTANT]
> **SMI WinBox** bukan patch dan bukan modifikasi binary resmi. Ini client clean-room murni Rust yang berdiri sendiri — anti-relog, dinamis lintas versi RouterOS, dan dirancang layaknya WinBox resmi.

## 🚀 Apa ini?

**SMI WinBox** adalah client manajemen MikroTik RouterOS yang ditulis ulang dari nol (*clean-room*) dalam **Rust murni** oleh **Muhammad Mandela**, pemilik jasa setting MikroTik [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com).

> Bukan patch. Bukan launcher. Bukan modifikasi binary resmi.

Aplikasi ini berdiri sendiri sepenuhnya:

- 🔌 Protokol WinBox (**M2**, port 8291) diimplementasikan dari riset terbuka.
- 🧩 Antarmuka dirender **generik dari descriptor yang dikirim router** — bukan hardcode.
- 🎨 Pengalaman pakai dirancang **layaknya WinBox resmi**, tanpa bug keluar/relog yang selama ini mengganggu.
- 👋 Setiap aplikasi dibuka, **splash branding SMI** menyambut: logo, identitas pembuat, dan tombol langsung chat WhatsApp untuk order jasa setting.

Siapa pun yang memakai aplikasi ini tahu siapa pembuatnya dan ke mana harus menghubungi.

## 😤 Kenapa dibuat?

WinBox versi 3 makin sering **keluar sendiri / relog saat login** ke MikroTik, terutama sesudah RouterOS 7.25 yang memaksa pindah ke WinBox 4. Penyebabnya berlapis:

| Biang masalah | Akibatnya |
|---|---|
| File session membengkak & korup | Restore ratusan jendela menjatuhkan sesi saat login |
| Cache menu basi antar versi RouterOS | Menu rusak, form tidak cocok dengan router |
| Parser crash ketemu field tipe baru | RouterOS lebih muda = client tumbang |
| Gate versi minimum di RouterOS 7.25+ | WinBox 3 ditolak mentah-mentah |

SMI WinBox membunuh akar masalah itu dari desainnya — bukan menambalnya.

## 🛡️ Anti-relog by design

| Fitur | Cara kerja |
|---|---|
| 🪶 **Session ringan** | State jendela disimpan ramping per router, tanpa file session raksasa |
| 🧯 **Parser toleran total** | Field/tipe/menu baru yang belum dikenal di-skip + dicatat log, tidak pernah crash |
| 🗂️ **Cache per versi + hash** | Descriptor divalidasi per versi RouterOS, tidak ada cache basi |
| 🔁 **Auto-reconnect** | Koneksi putus disambung ulang otomatis, tanpa login manual |
| 🪜 **Fallback berlapis** | GUI native → terminal bawaan → API/REST, tetap bisa masuk & bekerja |

## 🔮 Dinamis lintas versi RouterOS

Targetnya: **terbuka tanpa bug dari RouterOS 3.xx sampai versi masa depan** — 7.26, 7.27, dan seterusnya.

```text
RouterOS 3.xx ── 5.xx ── 6.49 ── 7.19 ── 7.25 ── 7.26 ── 7.27 ──► masa depan
     │            │        │        │        │        │        │
     └────────────┴────────┴────────┴────────┴────────┴────────┘
                    satu aplikasi, menyesuaikan diri
```

- 🧩 **Renderer generik murni dari descriptor router** — menu, tabel, form, field tidak di-hardcode. RouterOS menambah menu baru? **Otomatis tampil, tanpa update aplikasi.**
- 🤝 **Negosiasi versi + capability detection** saat handshake.
- 🔐 **Adapter protokol per era** — legacy MD5 (RouterOS lama), EC-SRP5 Curve25519 (6.43+), era 7.25+.
- 🎚️ **Degradasi anggun per fitur** — satu fitur aneh tidak menjatuhkan seluruh sesi.

## 🎯 Paritas fitur 100%

Seluruh fitur WinBox resmi ditargetkan hadir, **tidak ada yang hilang**:

<div align="center">

| 🗂️ Navigasi | 🛠️ Operasi | 📊 Monitoring | 🔧 Tools |
|---|---|---|---|
| Address book | Safe Mode | Grafik traffic | Ping / Traceroute |
| Neighbor discovery | Files drag-drop | Torch | Bandwidth test |
| MAC connect | Undo / Redo | Log viewer | Terminal |
| RoMON | Comment, Copy, Move | Interface stats | Export / Backup |
| Multi-window | Enable / Disable | Queue stats | Packet sniffer |

</div>

### 📋 Inventaris paritas

Inventaris diekstrak dari descriptor RouterOS nyata dan menjadi checklist resmi proyek:

| RouterOS | Menu | Form | Field |
|---|---:|---:|---:|
| **7.25.2** | **187** | **838** | **13.256** |
| 7.19.6 | 144 | 592 | 9.583 |
| 6.49.23 | 116 | 541 | 7.526 |

> Aplikasi baru dinyatakan pengganti permanen sesudah checklist paritas **100% terverifikasi** berdampingan dengan WinBox resmi di router yang sama. Yang belum paritas dilabeli jujur — tidak diklaim selesai.

## ✨ Fitur khas SMI

Di atas paritas WinBox, SMI WinBox membawa fitur yang lahir dari kebutuhan kerja lapangan:

| Fitur | Kegunaan |
|---|---|
| 🗂️ **Multi-router tab** | Banyak router terbuka sekaligus dalam satu jendela, pindah dengan Ctrl+Tab, label warna per router |
| 🏢 **Workspace per klien** | Satu klik membuka set jendela favorit untuk tiap jaringan yang ditangani |
| ⌨️ **Command palette Ctrl+K** | Ketik nama menu, router, atau aksi — langsung lompat, tanpa klik berlapis |
| ↩️ **Riwayat perubahan + undo visual** | Lihat apa yang barusan diubah di router, rollback satu klik |
| 📜 **Audit log lokal** | Catatan login dan perubahan per router, tersimpan lokal |
| 🔄 **Update otomatis** | Rilis baru terdeteksi dan diunduh dari settingmikrotikindonesia.com |
| 💾 **Portable satu file** | Jalan dari flashdisk di PC mana pun tanpa install, splash branding tetap menyambut |
| 🖱️ **Geser tabel pakai mousepad** | Tabel panjang digeser kanan-kiri dua jari, kolom pertama bisa di-freeze |
| ⌨️ **Shortcut kaya & bisa diubah** | Setara WinBox 4, ditambah khas SMI, rebind sesuka hati |

## 🏗️ Arsitektur

```mermaid
flowchart LR
    A["🖥️ GUI Rust<br/>splash SMI · address book"] --> B["🧩 Renderer generik<br/>menu · tabel · form dari descriptor"]
    B --> C["🔌 Protokol M2<br/>port 8291 · TLV"]
    C --> D["🔐 Autentikasi<br/>EC-SRP5 · legacy MD5"]
    D --> E["📡 RouterOS<br/>3.xx → masa depan"]
    B -.-> F["💻 Terminal bawaan"]
    B -.-> G["🌐 Fallback API/REST"]
```

Satu binary native, ringan, tanpa runtime tambahan. State per router ringan, cache descriptor tervalidasi, dan setiap penulisan konfigurasi diverifikasi dengan *read-back* — tidak ada sukses palsu.

## 🔒 Aman

- 🚫 **Tanpa telemetri** — tidak ada data yang dikirim ke mana pun. Kredensial router hanya pergi ke router tujuan.
- 🚫 **Tanpa packer/obfuscator**, tanpa injeksi proses, tanpa persistence tersembunyi.
- ✍️ Setiap rilis **ditandatangani digital (Authenticode + timestamp)**, hash SHA-256 dipublikasikan untuk verifikasi.
- 🔑 Password address book **tidak disimpan plaintext**.

## 🗺️ Status pengembangan

| Phase | Isi | Status |
|---|---|---|
| **0** | Blueprint, inventaris paritas, PoC protokol Rust — codec M2, EC-SRP5, legacy MD5, parser descriptor toleran (**14/14 test lolos**) | ✅ Selesai |
| **1** | MVP GUI: splash branding + tombol WhatsApp, address book, renderer menu/tabel/form generik, terminal, tema terang/gelap, shortcut, grafik | ✅ Selesai |
| **1b** | Fondasi paritas: loader descriptor + pred (187 menu/838 form/13.256 field cocok inventaris), **75/75 tipe field** widget+validasi+round-trip, renderer kondisional tab/tuple/cond/deck/union/graph/statusbar/toolbar, engine form map/item/doit/query/action/setup/termopen, engine sesi M2 + CRUD melawan mock lokal, auto-reconnect backoff (**33/33 test aplikasi lolos**, semua 838 form ter-render uji) | ✅ Selesai (offline/mock) |
| **1c** | Login + operasi router nyata (target uji/CHR) | 🔨 Menunggu target uji |
| **2** | Paritas batch per menu: Safe Mode, Files, MAC connect, RoMON, grafik, tools | 📋 Antre |
| **3** | Uji lintas RouterOS (CHR + router nyata), adapter legacy 3.xx | 📋 Antre |
| **4** | Rilis bertanda tangan digital + installer | 📋 Antre |

Checklist paritas lengkap: [inventaris/INVENTARIS-PARITAS.md](inventaris/INVENTARIS-PARITAS.md)

## 🧰 Teknologi

| Lapisan | Pilihan |
|---|---|
| Bahasa | **Rust murni** — satu binary native |
| GUI | egui |
| Protokol | M2 (TLV) port 8291 |
| Autentikasi | EC-SRP5 (Curve25519) + legacy MD5 |
| Enkripsi sesi | AES + HMAC |

Fondasi riset terbuka: [winbox-terminal-protocol](https://github.com/subixonfire/winbox-terminal-protocol) (MIT) dan [tikoci/m2ir](https://github.com/tikoci/m2ir) (CC0). Terima kasih kepada para penelitinya. 🙏

## ⚔️ SMI WinBox vs WinBox 3 vs WinBox 4

| Kemampuan | SMI WinBox | WinBox 3 | WinBox 4 |
|---|:---:|:---:|:---:|
| RouterOS 7.25+ | ✅ | ❌ ditolak gate versi | ✅ |
| Menu RouterOS masa depan otomatis tampil | ✅ renderer generik | ❌ crash/relog | ⚠️ nunggu update |
| Anti-relog | ✅ by design | ❌ session raksasa | ⚠️ |
| Geser tabel pakai mousepad | ✅ | ❌ | ✅ |
| Shortcut kaya + bisa diubah | ✅ | ⚠️ | ✅ |
| Splash branding + order jasa | ✅ khas SMI | ❌ | ❌ |
| Murni Rust, satu binary ringan | ✅ | ❌ | ❌ |
| RouterOS jadul 3.xx | ✅ adapter legacy | ⚠️ | ❌ |

<details>
<summary><b>📸 Pratinjau antarmuka</b> — klik untuk membuka</summary>

<br/>

Splash branding SMI menyambut setiap aplikasi dibuka, address book multi-router dengan tab berwarna, menu tree generik dari descriptor router, tabel panjang yang digeser mulus pakai mousepad, dan terminal bawaan. Screenshot rilis pertama menyusul di sini.

</details>

<details>
<summary><b>⌨️ Shortcut favorit</b> — klik untuk membuka</summary>

<br/>

| Shortcut | Aksi |
|---|---|
| `Ctrl+K` | Command palette — cari menu, router, aksi |
| `Ctrl+Tab` | Pindah tab router |
| `Ctrl+N` | Koneksi baru |
| `Ctrl+W` | Tutup tab/jendela |
| `Shift+Scroll` | Geser tabel ke kanan/kiri |
| Dua jari mousepad | Geser tabel horizontal mulus |

Semua shortcut bisa diubah di pengaturan.

</details>

## ❓ FAQ

**Apakah ini WinBox resmi MikroTik?**
Bukan. Ini implementasi clean-room independen buatan Muhammad Mandela, tidak berafiliasi dengan MikroTik.

**Apakah bisa untuk RouterOS versi terbaru nanti, misalnya 7.26 ke atas?**
Bisa — menu dan form dirender dari descriptor router, jadi menu baru otomatis tampil tanpa update aplikasi. Field tipe baru yang belum dikenal di-skip aman, tidak crash.

**Apakah bug relog WinBox 3 masih ada di sini?**
Tidak by design: tanpa file session raksasa, parser toleran, cache tervalidasi, auto-reconnect.

**Apakah aman?**
Tanpa telemetri, kredensial hanya ke router tujuan, rilis ditandatangani digital dan hash-nya dipublikasikan.

**Gratis?**
Aplikasinya gratis dipakai. Kalau butuh bantuan setting jaringan, jasa profesionalnya ada di bawah ini. 👇

> [!TIP]
> Baru pertama kali dengar SMI WinBox? Mulai dari tombol WhatsApp di bawah — konsultasi setting MikroTik, garansi 30 hari, coba dulu 24 jam tanpa DP.

## 🤝 Butuh jasa setting MikroTik?

Aplikasi ini dibuat oleh praktisi yang setiap hari menangani jaringan ISP, RT/RW Net, hotspot, PPPoE, load balancing, dan troubleshooting RouterOS.

<div align="center">

<a href="https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp_Sekarang-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>

🌐 **[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** · Garansi 30 hari · Coba dulu 24 jam tanpa DP · Pengerjaan remote 1–3 jam

</div>

---

<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:0f172a,50:b91c1c,100:0f172a&height=120&section=footer" width="100%"/>

**SMI WinBox** © Muhammad Mandela — [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)

*WinBox dan MikroTik adalah merek dagang MikroTik. Proyek ini adalah implementasi clean-room independen dan tidak berafiliasi dengan MikroTik.*

</div>
