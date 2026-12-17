<div align="center">

# 🔴⚪ SMI WinBox

### Classic WinBox 3, fixed · anti-relog · latest RouterOS

### ⚡ Classic WinBox 3, fixed for modern RouterOS — by **Muhammad Mandela**

**[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** — MikroTik & Remote Network Setup Service

**[🇮🇩 Bahasa Indonesia](README.md) · 🇬🇧 English**

[![WinBox](https://img.shields.io/badge/WinBox-3.43_patched-b91c1c?style=for-the-badge)](#-what-is-this)
[![RouterOS](https://img.shields.io/badge/RouterOS-7.25%2B_ready-1e40af?style=for-the-badge)](#-what-is-fixed)
[![Anti-Relog](https://img.shields.io/badge/anti--relog-by_patch-15803d?style=for-the-badge)](#-what-is-fixed)
[![Windows](https://img.shields.io/badge/Windows-32--bit_%2B_64--bit-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#-how-to-use)

<br/>

<a href="https://wa.me/6285156228106?text=Hello%2C%20I%20want%20to%20order%20MikroTik%20setup%20service%20from%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp-Order_MikroTik_Setup_Service-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>

**30-day warranty · Try first 24 hours, no down payment · Remote work 1–3 hours**

</div>

---

> [!IMPORTANT]
> RouterOS 7.25+ rejects WinBox 3 and forces WinBox 4. **SMI WinBox** is WinBox 3.43 with layered patches so it still connects, does not relog, and does not crash on new fields — with the exact WinBox v3 look, menus, terminal, and workflow you already know. Supports **32-bit and 64-bit** Windows.

## 🚀 What is this?

A portable package containing:

- 🩹 **Patched WinBox 3.43** — 11 verified patch layers applied in order to the official binary, for both 32-bit and 64-bit.
- 👋 **SMI splash branding** — every launch shows the [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com) splash with a direct WhatsApp order button.
- 🎨 **SMI icon** on the exe, taskbar, and shortcuts.

## 🩹 What is fixed

| WinBox 3 problem | Fix |
|---|---|
| Rejected by RouterOS 7.25+ (minimum version gate) | Passes the gate, connects normally |
| Skins/new field type parser crash | Tolerant parser, no crash |
| Exit/relog on login | Safe session and descriptor handling |
| Old WinBox 3 bugs | Fixed in layers |

## ✨ Full patch features

All WinBox 3.43 patch features for RouterOS 7.25+:

| Feature | Details |
|---|---|
| 🔓 **Connects to RouterOS 7.25+** | Minimum WinBox 4.3 gate bypassed |
| 🧯 **Skins parser disabled** | WinBox 4 skins no longer crash the client |
| 🖼️ **Icons embedded in exe** | Standard set, Switch, and CMR menu icons |
| 📊 **CMR works** | CMR tables, Dashboard, and fields render properly (RouterOS 7.26) |
| 🕐 **NTP Client → Peers** | Time/Offset/Delay fields render again |
| 🛣️ **Routing → Num Set → Range** | Apply no longer rejects Range input |
| 📜 **Policy Rules** | No red mark on first open |
| 🏓 **Ping & Traceroute** | Missing Interface/VRF fields restored |
| 💾 **bytes/bigbytes editors** | Parsing and Apply restored, including Container Shm Size |
| 🐳 **Container ENV** | Broken TZ widget hidden |
| 🔍 **ESR usability pack** | Ctrl+wheel zoom, dynamic window title, counter grouping, Log Entry selection |
| 📶 **WiFi Configuration** | Saving no longer submits empty values |
| 🌐 **Use UTF-8 option** | Compatibility for non-English data written by WinBox 4 |

## 📦 How to use

1. Download the portable package from the releases page, choose **32-bit** or **64-bit**.
2. Extract one folder and run **SMI WinBox**.
3. The SMI splash appears — click **Start**, patched WinBox 3 opens as usual.
4. Connect to your router like classic WinBox v3, including RouterOS 7.25 and above.

> [!TIP]
> **Seeing SmartScreen "Windows protected your PC"?** That is normal for an unsigned downloaded file (Mark of the Web). Make sure you downloaded from this repo, then choose **More info → Run anyway**. The SMI WinBox launcher also offers to unblock the WinBox file (same as **Unblock**) with your consent before launching. Cleanest manual way: before extracting, right-click `SMI-WinBox-Portable.zip` → **Properties** → tick **Unblock** → **OK**, then extract. Or in PowerShell: `Get-ChildItem .\SMI-WinBox-Portable -Recurse | Unblock-File`.

## 🔒 Safe

- Patches are transparent and deterministic; package SHA-256 hashes are published for verification.
- No extra telemetry; router credentials only go to the target router.
- Patcher and splash launcher source are open in this repo.

## ❓ FAQ

**Is this official MikroTik WinBox?**
It is based on official WinBox 3.43, patched and repackaged with SMI splash branding by Muhammad Mandela. WinBox and MikroTik are trademarks of MikroTik.

**Does it work on RouterOS 7.26 and above?**
The patches make WinBox 3 tolerant of the version gate and new fields, so versions above 7.25 connect as long as the protocol stays the same.

**Why not WinBox 4?**
Many technicians are faster and more comfortable with the WinBox v3 look and workflow. This package keeps that comfort on the latest RouterOS.

## ❤️ Donations

SMI WinBox is free to use. If this patch saved you from a forced migration to WinBox 4, buy a coffee via QRIS:

<div align="center">

<img src="qris-donasi.jpg" alt="QRIS Donation Mandela Cafe" width="320"/>

**Mandela Cafe** · NMID ID1021104951962 · One QRIS for all

</div>

## 🤝 Need MikroTik setup help?

Working on network setup and troubleshooting every day:

- 🌐 **NAP & ISP** — provider-scale network design and setup, BGP, OSPF, routing, bandwidth management
- 🏘️ **RT/RW Net** — PPPoE, hotspot vouchers, RADIUS, billing, automatic isolation
- ⚖️ **Load balancing & failover** — multi-WAN, PCC, NTH, ECMP, automatic path backup
- 🔌 **Fiber optics** — GPON/EPON OLT, ONT/ONU provisioning, GenieACS TR-069, FTTH design
- 🛡️ **Network security** — firewall, mangle, NAT, anti-bruteforce, L2TP/WireGuard/PPTP VPN
- 📶 **WiFi & hotspot** — access points, roaming, login portal, vouchers
- 🖥️ **Servers & software** — Linux, FreeRADIUS, ISP billing, 24/7 watchdog monitoring, ISP websites
- 🔧 **Remote troubleshooting** — log, traffic, latency and packet-loss analysis, until it's fixed

All work is remote, 30-day warranty, try first for 24 hours with no down payment.

<div align="center">

<a href="https://wa.me/6285156228106?text=Hello%2C%20I%20want%20to%20order%20MikroTik%20setup%20service%20from%20settingmikrotikindonesia.com">
<img src="https://img.shields.io/badge/%F0%9F%92%AC_Chat_WhatsApp_Now-25D366?style=for-the-badge&logo=whatsapp&logoColor=white" alt="Chat WhatsApp"/>
</a>

🌐 **[settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)** · 30-day warranty · Try first 24 hours, no down payment

</div>

## 📜 License & Credits

Following [github.com/mark99i/WinboxPatch](https://github.com/mark99i/WinboxPatch): WinBox is proprietary MikroTik software; the original binary is only the input of the patch, the patch itself is an interoperability fix for RouterOS 7.25+ plus bug fixes for older versions. Use at your own risk.

Credits: patch set by **mark99i/WinboxPatch**; ESR usability set from the community build by **@teslasystems** (MikroTik Forum). SMI splash launcher, packaging, and branding by Muhammad Mandela, settingmikrotikindonesia.com. Full details in the [NOTICE](NOTICE) file.

---

<div align="center">



**SMI WinBox** © Muhammad Mandela — [settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)

*WinBox and MikroTik are trademarks of MikroTik. This package is an independent patch and repackaging.*

</div>
