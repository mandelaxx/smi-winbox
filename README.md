<div align="center">

# 🔴⚪ SMI WinBox

### WinBox 3 diperbaiki · anti-relog · RouterOS terbaru

### ⚡ WinBox 3 klasik, diperbaiki untuk RouterOS masa kini — oleh **Muhammad Mandela**

**[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** — Jasa Setting MikroTik & Jaringan Remote

**🇮🇩 Bahasa Indonesia · [🇬🇧 English](README.en.md)**

<img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=18&duration=2600&pause=900&color=B91C1C&center=true&vCenter=true&width=720&lines=Anti-relog+di+RouterOS+7.25%2B;Tampilan+persis+WinBox+v3;Splash+branding+SMI+tiap+dibuka;Portable+%C2%B7+satu+folder+langsung+jalan" alt="SMI WinBox highlights"/>

[![WinBox](https://img.shields.io/badge/WinBox-3.43_patched-b91c1c?style=for-the-badge)](#-apa-ini)
[![RouterOS](https://img.shields.io/badge/RouterOS-7.25%2B_tembus-1e40af?style=for-the-badge)](#-yang-diperbaiki)
[![Anti-Relog](https://img.shields.io/badge/anti--relog-by_patch-15803d?style=for-the-badge)](#-yang-diperbaiki)
[![Windows](https://img.shields.io/badge/Windows-portable-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#-cara-pakai)

<br/>


<a href="https://github.com/mandelaxx/smi-winbox/releases/latest">
<img src="https://img.shields.io/badge/%E2%AC%87%EF%B8%8F_DOWNLOAD-SMI_WinBox_Portable_(32--bit_%2B_64--bit)-b91c1c?style=for-the-badge" alt="Download SMI WinBox"/>
</a>

**Satu paket portable untuk Windows 32-bit & 64-bit** — launcher memilih otomatis.
64-bit: WinBox 3.43.104.5 patched. 32-bit: WinBox 3.43.

<a href="https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp-Order_Jasa_Setting_MikroTik-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>
<a href="https://settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%8C%90_settingmikrotikindonesia.com-Kunjungi_Website-0f172a?style=for-the-badge" alt="Website"/>
</a>

**Garansi 30 hari · Coba dulu 24 jam tanpa DP · Pengerjaan remote 1–3 jam**

</div>


<div align="center">

![Total Download](https://img.shields.io/github/downloads/mandelaxx/smi-winbox/total?style=for-the-badge&color=dc2626)
![GitHub stars](https://img.shields.io/github/stars/mandelaxx/smi-winbox?style=for-the-badge&color=b91c1c)
![GitHub forks](https://img.shields.io/github/forks/mandelaxx/smi-winbox?style=for-the-badge&color=0f172a)
![GitHub last commit](https://img.shields.io/github/last-commit/mandelaxx/smi-winbox?style=for-the-badge&color=15803d)
![GitHub repo size](https://img.shields.io/github/repo-size/mandelaxx/smi-winbox?style=for-the-badge&color=1e40af)

</div>

---

> [!IMPORTANT]
> RouterOS 7.25+ menolak WinBox 3 dan memaksa pindah ke WinBox 4. **SMI WinBox** adalah WinBox 3.43 yang di-patch berlapis supaya tetap bisa masuk, tidak relog, dan tidak crash ketemu field baru — dengan tampilan, menu, terminal, dan alur kerja **persis WinBox v3** yang sudah familiar di tangan.

## 🚀 Apa ini?

Paket portable berisi:

- 🩹 **WinBox 3.43 patched** — 11 lapis patch terverifikasi hash, diterapkan berurutan ke binary resmi.
- 👋 **Splash branding SMI** — setiap aplikasi dibuka, splash [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com) menyambut dengan tombol langsung chat WhatsApp untuk order jasa setting.
- 🎨 **Ikon SMI** di exe, taskbar, dan shortcut.

Siapa pun yang membuka aplikasi ini tahu siapa pembuat paketnya dan ke mana harus menghubungi.

## 🩹 Yang diperbaiki

| Masalah WinBox 3 | Perbaikan |
|---|---|
| Ditolak RouterOS 7.25+ (gate versi minimum) | Lolos gate, tetap bisa connect |
| Crash parser skins/field tipe baru | Parser toleran, tidak tumbang |
| Keluar/relog saat login | Session dan descriptor ditangani aman |
| Bug lama WinBox 3 | Diperbaiki berlapis |

## ✨ Fitur patch lengkap

Semua fitur patch WinBox 3.43 untuk RouterOS 7.25+:

| Fitur | Keterangan |
|---|---|
| 🔓 **Tembus RouterOS 7.25+** | Gate versi minimum WinBox 4.3 dilewati, tetap bisa connect |
| 🧯 **Parser skins dimatikan** | Skins hasil WinBox 4 tidak lagi membuat crash |
| 🖼️ **Ikon tertanam di exe** | Set standar, Switch, dan menu CMR |
| 📊 **CMR jalan** | Tabel CMR, Dashboard, dan field-nya tampil benar (RouterOS 7.26) |
| 🕐 **NTP Client → Peers** | Field Time/Offset/Delay tampil lagi |
| 🛣️ **Routing → Num Set → Range** | Apply tidak lagi menolak Range |
| 📜 **Policy Rules** | Tidak ada tanda merah saat pertama dibuka |
| 🏓 **Ping & Traceroute** | Field Interface/VRF yang hilang dikembalikan |
| 💾 **Editor bytes/bigbytes** | Parsing dan Apply pulih, termasuk Container Shm Size |
| 🐳 **Container ENV** | Widget TZ rusak disembunyikan |
| 🔍 **ESR usability pack** | Ctrl+wheel zoom, judul jendela dinamis, grouping counter, seleksi Log Entry |
| 📶 **WiFi Configuration** | Simpan tidak lagi mengirim nilai kosong |
| 🌐 **Opsi Use UTF-8** | Kompatibilitas data non-Inggris dari WinBox 4 |

## 📦 Cara pakai

1. Unduh paket portable dari halaman rilis / hubungi WhatsApp di atas.
2. Ekstrak satu folder, jalankan **SMI WinBox**.
3. Splash SMI muncul — klik **Mulai**, WinBox 3 patched terbuka persis seperti biasa.
4. Connect ke router seperti WinBox v3 pada umumnya, termasuk RouterOS 7.25 ke atas.

> [!TIP]
> **Muncul SmartScreen "Windows protected your PC"?** Itu normal untuk file unduhan tanpa tanda tangan digital (Mark of the Web). Pastikan unduh dari repo ini, lalu pilih **More info → Run anyway**. Launcher SMI WinBox juga akan menawarkan membuka blokir file WinBox (setara **Unblock**) dengan persetujuan kamu sebelum menjalankan. Cara manual paling bersih: sebelum ekstrak, klik kanan `SMI-WinBox-Portable.zip` → **Properties** → centang **Unblock** → **OK**, baru ekstrak. Atau PowerShell: `Get-ChildItem .\SMI-WinBox-Portable -Recurse | Unblock-File`.

## 🔒 Aman

- Patch diterapkan transparan dan deterministik, hash SHA-256 paket dipublikasikan untuk verifikasi.
- Tanpa telemetri tambahan, kredensial router hanya pergi ke router tujuan.
- Source patcher dan launcher splash terbuka di repo ini.

## ⚔️ SMI WinBox vs WinBox 3 biasa vs WinBox 4

| Kemampuan | SMI WinBox | WinBox 3 biasa | WinBox 4 |
|---|:---:|:---:|:---:|
| Masuk RouterOS 7.25+ | ✅ | ❌ ditolak | ✅ |
| Tampilan & alur WinBox v3 | ✅ persis | ✅ | ❌ beda |
| Anti-relog | ✅ patch berlapis | ❌ | ⚠️ |
| Splash branding + order jasa | ✅ khas SMI | ❌ | ❌ |
| Portable satu folder | ✅ | ✅ | ⚠️ |
| Ikon SMI | ✅ | ❌ | ❌ |

<details>
<summary><b>⌨️ Alur buka aplikasi</b> — klik untuk membuka</summary>

<br/>

```text
Klik SMI WinBox
      │
      ▼
Splash SMI ──► Chat WhatsApp / Website / Mulai
      │
      ▼
WinBox 3.43 patched ──► Connect router (termasuk RouterOS 7.25+)
```

</details>

> [!TIP]
> Baru pertama kali dengar SMI WinBox? Mulai dari tombol WhatsApp di bawah — konsultasi setting MikroTik, garansi 30 hari, coba dulu 24 jam tanpa DP.

## ❓ FAQ

**Apakah ini WinBox resmi MikroTik?**
Basisnya WinBox 3.43 resmi MikroTik yang di-patch dan dikemas ulang dengan splash branding SMI oleh Muhammad Mandela. WinBox dan MikroTik adalah merek dagang MikroTik.

**Bisa untuk RouterOS 7.26 ke atas?**
Patch-nya membuat WinBox 3 toleran terhadap gate versi dan field baru, jadi versi di atas 7.25 tetap bisa dimasuki selama protokolnya sama.

**Kenapa bukan WinBox 4?**
Karena banyak teknisi lebih cepat dan nyaman dengan tampilan serta alur WinBox v3. Paket ini mempertahankan kenyamanan itu di RouterOS terbaru.

## ❤️ Donasi

SMI WinBox gratis dipakai. Kalau patch ini menyelamatkan kamu dari migrasi paksa ke WinBox 4, traktir kopi lewat QRIS:

<div align="center">

<img src="qris-donasi.jpg" alt="QRIS Donasi Mandela Cafe" width="320"/>

**Mandela Cafe** · NMID ID1021104951962 · Satu QRIS untuk semua

</div>

## 🤝 Butuh jasa setting MikroTik?

Mengerjakan setting dan troubleshooting jaringan setiap hari:

- 🌐 **NAP & ISP** — desain dan setting jaringan skala provider, BGP, OSPF, routing, bandwidth management
- 🏘️ **RT/RW Net** — PPPoE, hotspot voucher, RADIUS, billing, isolir otomatis
- ⚖️ **Load balancing & failover** — multi-WAN, PCC, NTH, ECMP, backup jalur otomatis
- 🔌 **Fiber optik** — OLT GPON/EPON, provisioning ONT/ONU, GenieACS TR-069, desain FTTH
- 🛡️ **Keamanan jaringan** — firewall, mangle, NAT, anti-bruteforce, VPN L2TP/WireGuard/PPTP
- 📶 **WiFi & hotspot** — access point, roaming, portal login, voucher
- 🖥️ **Server & software** — Linux, FreeRADIUS, billing ISP, monitoring watchdog 24/7, website ISP
- 🔧 **Troubleshooting remote** — analisa log, traffic, latency, packet loss, sampai beres

Semua pengerjaan remote, garansi 30 hari, coba dulu 24 jam tanpa DP.

<div align="center">

<a href="https://wa.me/6285156228106?text=Halo%2C%20saya%20mau%20order%20jasa%20setting%20MikroTik%20dari%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp_Sekarang-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>

🌐 **[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** · Garansi 30 hari · Coba dulu 24 jam tanpa DP · Pengerjaan remote 1–3 jam

</div>

## 📜 Lisensi & Kredit

Mengikuti [github.com/mark99i/WinboxPatch](https://github.com/mark99i/WinboxPatch): WinBox adalah software proprietary MikroTik; binary asli hanya sebagai input patch, patch-nya adalah perbaikan interoperabilitas RouterOS 7.25+ plus perbaikan bug versi lama. Gunakan dengan risiko sendiri.

Kredit: patch set dari **mark99i/WinboxPatch**; ESR usability set dari komunitas **@teslasystems** (Forum MikroTik). Splash launcher, pengemasan, dan branding SMI oleh Muhammad Mandela, settingmikrotikindonesia.com. Detail lengkap di file [NOTICE](NOTICE).

---

<div align="center">



**SMI WinBox** © Muhammad Mandela — [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)

*WinBox dan MikroTik adalah merek dagang MikroTik. Paket ini adalah hasil patch dan pengemasan ulang independen.*

</div>

---

Bagian dari ekosistem [SettingMikrotikIndonesia](https://settingmikrotikindonesia.com/pages/layanan.html). Butuh router siap pakai? Lihat [MikroTik x86 di toko resmi SMI](https://ecommerce.settingmikrotikindonesia.com/products/mikrotik-x86-mini-pc-i5).
