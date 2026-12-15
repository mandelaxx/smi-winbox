<div align="center">

# ⚡ SMI WinBox

### Client WinBox clean-room, murni Rust — buatan Muhammad Mandela

**[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** · Jasa Setting MikroTik & Jaringan Remote — NOC 24/7

[![Rust](https://img.shields.io/badge/Rust-murni-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![RouterOS](https://img.shields.io/badge/RouterOS-3.xx%20%E2%86%92%20masa%20depan-blue)](#dinamis-lintas-versi-routeros)
[![Paritas](https://img.shields.io/badge/paritas-187%20menu%20%C2%B7%20838%20form-green)](#inventaris-paritas)
[![Anti-Relog](https://img.shields.io/badge/anti--relog-by%20design-red)](#anti-relog-by-design)

**MTCINE #1905001 · Cisco CCNA Enterprise · Garansi 30 Hari · Coba Dulu 24 Jam Tanpa DP**

[💬 Chat WhatsApp — Order Jasa Setting MikroTik](https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com)

</div>

---

## Apa ini?

**SMI WinBox** adalah client manajemen MikroTik RouterOS yang ditulis ulang dari nol (*clean-room*) dalam **Rust murni** oleh **Muhammad Mandela**, pemilik jasa setting MikroTik [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com).

Bukan patch. Bukan launcher. Bukan modifikasi binary resmi. Aplikasi ini berdiri sendiri: protokol WinBox (M2, port 8291) diimplementasikan dari riset terbuka, antarmukanya dirender generik dari descriptor yang dikirim router, dan seluruh pengalamannya dirancang agar **layaknya memakai WinBox resmi — tanpa bug keluar/relog yang selama ini mengganggu**.

Setiap aplikasi dibuka, splash branding SMI menyambut: logo, kredensial, dan tombol langsung untuk chat WhatsApp order jasa setting. Siapa pun yang memakai aplikasi ini tahu siapa pembuatnya dan ke mana harus menghubungi.

## Kenapa dibuat?

WinBox versi 3 makin sering **keluar sendiri / relog saat login** ke MikroTik, terutama sesudah RouterOS 7.25 yang memaksa pindah ke WinBox 4. Penyebabnya berlapis: file session yang membengkak dan korup, cache menu yang basi antar versi, dan parser yang crash begitu ketemu field tipe baru dari RouterOS yang lebih muda.

SMI WinBox membunuh akar masalah itu dari desainnya, bukan menambalnya.

## Anti-relog by design

- **Tanpa file session raksasa** — state jendela disimpan ringan per router, tidak ada restore ratusan jendela yang menjatuhkan sesi.
- **Parser toleran total** — field, tipe data, atau menu baru yang belum dikenal di-skip dan dicatat di log, tidak pernah crash, keluar, atau relog.
- **Cache descriptor per versi + hash** — tidak ada lagi cache basi beda versi RouterOS.
- **Auto-reconnect** — koneksi putus disambung ulang otomatis tanpa login manual.
- **Fallback berlapis** — GUI native → terminal bawaan → API/REST, tetap bisa masuk dan bekerja.

## Dinamis lintas versi RouterOS

Targetnya terbuka tanpa bug dari **RouterOS 3.xx sampai versi masa depan** di atas 7.25:

- **Renderer generik murni dari descriptor router** — menu, tabel, form, dan field tidak di-hardcode. RouterOS menambah menu baru, otomatis tampil tanpa update aplikasi.
- **Negosiasi versi + capability detection** saat handshake; aplikasi yang menyesuaikan diri ke router.
- **Adapter protokol per era** — autentikasi legacy MD5 (RouterOS lama), EC-SRP5 Curve25519 (6.43+), dan era 7.25+.
- **Degradasi anggun per fitur** — satu fitur aneh tidak menjatuhkan seluruh sesi.

## Paritas fitur 100%

Seluruh fitur WinBox resmi ditargetkan hadir, tidak ada yang hilang: address book, neighbor discovery, MAC connect, RoMON, Safe Mode, terminal, Files drag-drop, grafik traffic, torch, ping/traceroute/bandwidth test, multi-window, undo/redo, comment, enable/disable, copy/move rule, export — dan semua menu RouterOS beserta form-nya.

### Inventaris paritas

Inventaris diekstrak dari descriptor RouterOS nyata dan menjadi checklist resmi proyek:

| RouterOS | Menu | Form | Field |
|---|---:|---:|---:|
| 7.25.2 | 187 | 838 | 13.256 |
| 7.19.6 | 144 | 592 | 9.583 |
| 6.49.23 | 116 | 541 | 7.526 |

Aplikasi baru dinyatakan pengganti permanen sesudah checklist paritas 100% terverifikasi berdampingan dengan WinBox resmi di router yang sama. Yang belum paritas dilabeli jujur, tidak diklaim selesai.

## Aman

- **Tanpa telemetri**, tanpa kirim data ke mana pun. Kredensial router hanya pergi ke router tujuan.
- **Tanpa packer/obfuscator**, tanpa injeksi proses, tanpa persistence tersembunyi.
- Setiap rilis **ditandatangani digital (Authenticode + timestamp)** dan hash SHA-256-nya dipublikasikan untuk verifikasi.
- Password address book tidak disimpan plaintext.

## Status pengembangan

| Phase | Isi | Status |
|---|---|---|
| 0 | Blueprint, inventaris paritas, PoC protokol Rust (codec M2, EC-SRP5, legacy MD5, parser descriptor toleran — 13/13 test lolos) | ✅ Selesai |
| 1 | MVP GUI: splash branding + tombol WhatsApp, address book, login anti-relog, renderer menu/tabel/form generik, terminal | 🔨 Berjalan |
| 2 | Paritas batch per menu: Safe Mode, Files, MAC connect, RoMON, grafik, tools | 📋 Antre |
| 3 | Uji lintas RouterOS (CHR + router nyata), adapter legacy 3.xx | 📋 Antre |
| 4 | Rilis bertanda tangan digital + installer | 📋 Antre |

Detail arsitektur dan phase ada di [BLUEPRINT.md](BLUEPRINT.md), checklist paritas di [inventaris/INVENTARIS-PARITAS.md](inventaris/INVENTARIS-PARITAS.md).

## Teknologi

- **Rust murni** — satu binary native, ringan, tanpa runtime tambahan.
- **egui** untuk antarmuka desktop.
- Protokol **M2** (TLV) di port 8291, autentikasi **EC-SRP5** (Curve25519) dan legacy MD5, enkripsi sesi AES + HMAC.
- Fondasi riset terbuka: [winbox-terminal-protocol](https://github.com/subixonfire/winbox-terminal-protocol) (MIT) dan [tikoci/m2ir](https://github.com/tikoci/m2ir) (CC0). Terima kasih kepada para penelitinya.

## Butuh jasa setting MikroTik?

Aplikasi ini dibuat oleh praktisi yang setiap hari menangani jaringan ISP, RT/RW Net, hotspot, PPPoE, load balancing, dan troubleshooting RouterOS.

- 🌐 **[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)**
- 💬 **[Chat WhatsApp — order jasa setting](https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com)**
- 🏅 MTCINE #1905001 · Cisco CCNA Enterprise
- 🛡️ Garansi 30 hari · coba dulu 24 jam tanpa DP · pengerjaan remote 1–3 jam

---

<div align="center">

**SMI WinBox** © Muhammad Mandela — [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)

*WinBox dan MikroTik adalah merek dagang MikroTik. Proyek ini adalah implementasi clean-room independen dan tidak berafiliasi dengan MikroTik.*

</div>
