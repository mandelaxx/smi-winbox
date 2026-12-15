# BATCH-PLAN — Antrean Batch Paritas SMI WinBox Rust

> Sumber angka: [TEROBSERVASI] `inventaris/INVENTARIS-PARITAS.md` + `inventaris/inventaris.json`, RouterOS **7.25.2**: **187 menu, 838 form, 13.256 field** (field = node ber-`id`+`type`; 9.944 field bernama; 12.900 unik-per-form; 20.226 c-node di form; 141 tipe node unik; 75 tipe field unik; 8 tipe form: `map`×587, `item`×125, `doit`×49, `query`×36, `action`×36, `setup`×3, `alias`×1, `termopen`×1). Semua estimasi waktu berlabel **[ASUMSI]**.
>
> Aturan main: batch **numerik berurutan** — dispatch selalu dari nomor terkecil yang belum dimulai; paralel hanya berarti beberapa batch berurutan yang dependensinya sudah lulus dikerjakan sub-tim berbeda bersamaan, **bukan** melompati nomor. Batch belum lulus QC = belum selesai, nomor berikutnya yang bergantung padanya tidak boleh dinyatakan tuntas.
>
> Prinsip paritas: **descriptor-driven**. 838 form tidak di-hardcode satu-satu; yang dibangun adalah handler generik per tipe form/field/node, lalu tiap batch area membuktikan handler itu benar di menu nyata area tersebut (termasuk pengecualian/keanehan descriptor area itu). Klaim "paritas 100%" hanya sah sesudah Batch 58: checklist 187/838/13.256 tercentang semua dengan bukti.

## Peta beban per group inventaris [TEROBSERVASI]

| Group | Menu | Form | Field | Catatan |
|---|---:|---:|---:|---|
| (top-level, tanpa group) | 29 | 258 | 4.644 | Quick Set 1.164, WiFi 711, Interfaces 696, Bridge 584, PPP 424 — menu raksasa dipecah per form |
| IP | 30 | 104 | 1.968 | Firewall 731 (14 form) |
| System | 35 | 121 | 1.099 | menu terbanyak, field per menu kecil |
| Wireless | 2 | 67 | 946 | Wireless 675 (50 form, banyak varian hardware 0-field), CAPsMAN 271 |
| IPv6 | 10 | 31 | 887 | Firewall IPv6 665 (11 form) |
| Switch | 14 | 39 | 883 | 4 menu duplikat nama (Ports/QoS/Settings/VLAN ×2, varian pred syscap) — dihitung dua-duanya, QC wajib buktikan hanya varian yang cocok yang tampil |
| Tools | 24 | 60 | 875 | Packet Sniffer 195, Traffic Generator 147 |
| Routing | 15 | 70 | 815 | Filters 184, BGP 180 |
| Dude | 18 | 42 | 686 | RouterOS Info 272 (16 form) |
| IoT | 6 | 29 | 251 | LoRa 108 |
| MPLS | 4 | 17 | 202 | |
| **Total** | **187** | **838** | **13.256** | |

Versi lain di inventaris (untuk Batch 57, bukan penyebut paritas 7.25.2): 7.19.6 = 144 menu/592 form/9.583 field; 6.49.23 = 116 menu/541 form/7.526 field.

## Kode handler (dependensi)

| Kode | Handler | Bukti beban inventaris |
|---|---|---|
| H-DESC | Loader descriptor `.jg` + evaluasi pred (`syscap`×107, `arch`×27, `board`×106, `not`/`or`) + pohon menu/group | 187 menu, 11 group, 20 file .jg |
| H-SESS | Sesi protokol: login, request/response, streaming, reconnect, multi-window | prasyarat semua batch area |
| H-MAP | Form `map`: tabel/list, tambah/edit/hapus, enable/disable, comment, urutan (move), filter/kolom | 587 form |
| H-ITEM | Form `item`: singleton/settings, apply/cancel | 125 form |
| H-DOIT | Form `doit`: aksi sekali jalan + konfirmasi | 49 form |
| H-QUERY | Form `query`: hasil streaming live (ping/torch/scan/monitor), stop/cancel | 36 form |
| H-ACTION | Form `action`: aksi berparameter + hasil | 36 form |
| H-SETUP | Form `setup`: wizard (DHCP/Hotspot/App) | 3 form |
| H-TERM | Form `alias`/`termopen`: terminal tertanam | 1+1 form |
| H-FIELD | Widget 75 tipe field: inti `number`×2.146, `enm`×2.040, `string`×1.859, `bool`×1.280, `opt`×747, `not`×492, `interval`×387, `flag`×342, `ipaddr`×318, `macaddr`×248, `set`×206, `multi`×208 + keluarga `big*`/`multi*`/range/secret/password/script/raw/dll | 13.256 field |
| H-COND | Node struktural & kondisional: `tab`×643, `tuple`×636, `separator`×1.064, `slot`×730, `cond`×972, `dynamic`×1.440, `static`×1.722, `opt`, `union`×183, `deck`×71, `graph`/`graphbox`×91/42, `statusbar`×44, `toolbar`×121, `contextmenu`×317, panes/request/views | 20.226 c-node |

## QC wajib tiap batch (QC-STD)

Setiap batch di bawah wajib **ketiganya**, tanpa kecuali:

1. **Test otomatis** — unit/integration test handler + fixture descriptor area itu; untuk `map`: tambah/edit/hapus/enable/comment/move terbukti tertulis di router uji lalu dibaca balik; untuk `item`/`doit`/`action`/`setup`: apply terbukti berubah di router; untuk `query`: stream mulai–berhenti bersih tanpa sesi bocor. Test di router/simulator uji, **bukan** router produksi pelanggan.
2. **Screenshot** — tangkapan full-window tiap form batch itu (list + detail/dialog), dibandingkan berdampingan dengan WinBox referensi pada router & data yang sama; selisih label/urutan/tab/field dicatat sebagai temuan, bukan dibiarkan.
3. **Uji berdampingan (side-by-side)** — operasi yang sama dijalankan di SMI WinBox dan WinBox referensi terhadap router uji yang sama: hasil akhir di router harus identik (nilai field, urutan rule, status enable), termasuk kasus tepi area itu (nilai kosong/default, enum, range, secret tersamar).

Batch dinyatakan lulus hanya bila ketiganya hijau dan checklist form batch itu tercentang di inventaris paritas. Estimasi `pd` = person-day sub-tim termasuk QC-STD **[ASUMSI]**.

## Fase 0 — Fondasi + fitur client inti (Batch 1–6)

Batch 1–6 tidak menambah hitungan menu/form/field (0/0/0) — mereka membangun handler yang membuat 47 batch area berikutnya murah. Urutan ini wajib: batch area tidak dimulai sebelum Batch 1–2 + 5–6 lulus, karena semua batch area bergantung padanya.

| # | Batch | Menu | Form | Field | Dependensi handler | QC wajib | Estimasi [ASUMSI] |
|---|---|---:|---:|---:|---|---|---|
| 1 | **H-DESC: loader descriptor + pred + pohon menu** — parse 20 file .jg 7.25.2, evaluasi pred syscap/arch/board, menu tree 11 group/187 menu, harness screenshot otomatis untuk QC-STD | 0 | 0 | 0 | — | QC-STD (test parse 187/838/13.256 cocok inventaris; screenshot pohon menu vs referensi; berdampingan: menu tampil/sembunyi sama di 2 tipe board) | 5 pd |
| 2 | **H-SESS + H-MAP/H-ITEM engine** — sesi/login/reconnect, CRUD map (add/edit/remove/enable/comment/move), apply item, multi-window, undo lokal dialog | 0 | 0 | 0 | H-DESC | QC-STD (test CRUD di router uji; screenshot list+dialog; berdampingan 1 menu map + 1 item) | 6 pd |
| 3 | **Client: discovery neighbor + MAC connect** (non-descriptor) — dengar neighbor discovery, daftar perangkat (identitas/MAC/IP/versi), connect via IP dan via MAC (L2), simpan sesi/alamat tersimpan | 0 | 0 | 0 | H-SESS | QC-STD + uji L2 nyata: connect MAC tanpa IP, perangkat yang sama tampil sekali, berdampingan daftar neighbor vs referensi | 5 pd |
| 4 | **Client: Safe Mode** (non-descriptor) — toggle Safe Mode per sesi, indikator visual mencolok, perubahan tertahan, lepas = commit, putus sesi = rollback terbukti di router uji | 0 | 0 | 0 | H-SESS, H-MAP/H-ITEM | QC-STD + uji putus-paksa di tengah perubahan: konfigurasi router uji kembali persis seperti sebelum Safe Mode | 4 pd |
| 5 | **H-FIELD inti** — number/integer/decimal/fixedpoint, string/multilinestring, bool/flag/numflag, enm/defenum, opt, ipaddr/ip6addr/network/network6/netmask, macaddr, interval/age/dateandtime, secret/password (samar+toggle), unit/bitrate/bytes | 0 | 0 | 0 | H-DESC | QC-STD (test round-trip tiap tipe: tampil→edit→simpan→baca balik identik; screenshot galeri widget vs referensi) | 6 pd |
| 6 | **H-FIELD lanjutan + H-COND + H-DOIT/H-QUERY/H-ACTION/H-SETUP/H-TERM engine** — keluarga big*/multi*/range/set/union/tuple/script/raw; tab/panes/deck/cond/dynamic/static; streaming query + cancel; wizard setup; terminal tertanam dasar | 0 | 0 | 0 | H-FIELD, H-SESS | QC-STD (test cond show/hide + dynamic; screenshot form bertab kompleks; berdampingan 1 query streaming + 1 doit) | 7 pd |

Subtotal Fase 0: **33 pd [ASUMSI]**.

## Fase 1 — Batch area descriptor (Batch 7–53)

47 batch, total persis **187 menu / 838 form / 13.256 field** — setiap menu/form inventaris masuk tepat satu batch (menu raksasa dipecah per rentang form `form[a:b]` sesuai urutan inventaris; menu pada batch lanjutan dihitung 0 karena sudah dihitung di batch pertamanya). Urutan: area harian ISP dulu (Interfaces→Bridge→IP→Firewall→Queues→PPP→Hotspot→System→Tools), lalu nirkabel, IPv6, routing/switch, lanjutan, Quick Set, IoT, Dude terakhir (paling jarang dipakai harian, beban 686 field).

| # | Batch — cakupan | Menu | Form | Field | Dependensi handler | QC wajib | Estimasi [ASUMSI] |
|---|---|---:|---:|---:|---|---|---|
| 7 | **Interfaces I — Ethernet/PWR/list** — Interfaces form[0:10]: Interface, Detect Internet State, Detect Internet, Interface Lists, Interface List, Ethernet, PWR, Power Cycle, Cable Test, EoIP Tunnel | 1 | 10 | 393 | H-MAP+H-ITEM+H-DOIT+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 8 | **Interfaces II — tunnel/VLAN/VRRP/bonding** — Interfaces form[10:25]: IP Tunnel, GRE Tunnel, VLAN, VXLAN, VTEP, FDB, VRRP, VETH, MACsec, Profiles, MACVLAN, Bonding, Monitor Slaves, Loopback, VRF | 0 | 15 | 168 | H-MAP+H-QUERY+H-FIELD+H-COND | QC-STD | 2 pd |
| 9 | **Interfaces III — LTE/modem + 6to4/gre6/WireGuard/PortMapping/LTE eSIM** — Interfaces form[25:36]: LTE, LTE Firmware Upgrade, LTE Cell Monitor, LTE APNs, LTE Scanner, LTE Bands, NR Bands, LTE Network Modes, Modem, Antenna Scan, PWR Configure; 6to4; gre6; WireGuard; Port Mapping; LTE eSIM | 5 | 25 | 247 | H-MAP+H-ITEM+H-DOIT+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 10 | **Bridge I — bridge/port/VLAN/MST/Filters** — Bridge form[0:8]: Bridge, Settings, Ports, VLANs, MSTIs, Port MST Overrides, MVRP Attributes, Filters | 1 | 8 | 393 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 11 | **Bridge II — NAT/host + Mesh/Dot1X/Marks** — Bridge form[8:13]: (tanpa judul), NAT, (tanpa judul), Hosts, MDB; Mesh; Dot1X; Marks | 3 | 15 | 265 | H-MAP+H-QUERY+H-FIELD+H-COND | QC-STD | 2 pd |
| 12 | **IP dasar — Addresses/Routes/Pool/ARP/VRF/Settings** — IP > Addresses; IP > Routes; IP > Pool; IP > ARP; IP > VRF; IP > Settings | 6 | 8 | 111 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 13 | **IP DHCP — Client/Server/Relay** — IP > DHCP Client; IP > DHCP Server; IP > DHCP Relay | 3 | 12 | 166 | H-MAP+H-ITEM+H-SETUP+H-FIELD+H-COND | QC-STD | 2 pd |
| 14 | **IP DNS/Neighbors/Services/SNMP/TFTP** — IP > DNS; IP > Neighbors; IP > Services; IP > SNMP; IP > TFTP | 5 | 15 | 195 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 15 | **IP Firewall I — Filter** — Firewall form[0:2]: Filter Rules, (tanpa judul) | 1 | 2 | 174 | H-MAP+H-FIELD+H-COND | QC-STD | 2 pd |
| 16 | **IP Firewall II — NAT/Mangle** — Firewall form[2:6]: NAT, (tanpa judul), Mangle, (tanpa judul) | 0 | 4 | 355 | H-MAP+H-FIELD+H-COND | QC-STD | 2 pd |
| 17 | **IP Firewall III — Raw/conn/tracking/addr-list/L7** — Firewall form[6:14]: Raw, (tanpa judul), Service Ports, Connections, Tracking, Address Lists, (tanpa judul), Layer7 Protocols | 0 | 8 | 202 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 18 | **Queues** — Queues | 1 | 4 | 141 | H-MAP+H-FIELD+H-COND | QC-STD | 2 pd |
| 19 | **PPP I — interface/server/client/PPTP/SSTP** — PPP form[0:14]: Interface, PPP Server, PPP Client, PPP Scanner, PPP Info, PPTP Server, PPTP Server Binding, PPTP Client, SSTP Server, SSTP Server Binding, SSTP Client, L2TP Server, L2TP Server Binding, L2TP Client | 1 | 14 | 187 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 2 pd |
| 20 | **PPP II — L2TP/OVPN/PPPoE/secrets/profiles/active** — PPP form[14:29]: Export .ovpn, OVPN Server Binding, OVPN Client, Import .ovpn, PPPoE Server Binding, PPPoE Client, PPPoE Scan, PPPoE Servers, OVPN Servers, Secrets, PPP Authentication & Accounting, Profiles, Active Connections, L2TP Ethernet, L2TP Secrets | 0 | 15 | 237 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 2 pd |
| 21 | **Hotspot** — IP > Hotspot | 1 | 12 | 201 | H-MAP+H-SETUP+H-FIELD+H-COND | QC-STD | 2 pd |
| 22 | **System I — identity/clock/resources/license/packages/health** — System > Identity; System > Regulatory; System > Note; System > Clock; System > Resources; System > License; System > Packages; System > Health; About | 9 | 23 | 169 | H-MAP+H-ITEM+H-ACTION+H-FIELD+H-COND | QC-STD | 2 pd |
| 23 | **System II — users/password/certs** — System > Users; System > Password; System > Certificates | 3 | 25 | 239 | H-MAP+H-ITEM+H-DOIT+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 24 | **System III — logging/history/console/scripts/scheduler/watchdog/ports/special-login** — System > Logging; System > History; System > Console; System > Scripts; System > Scheduler; System > Watchdog; System > Ports; System > Special Login; Log | 9 | 17 | 121 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 25 | **System IV — routerboard/LED/LCD/disks/partition/BTRFS/supout/reboot/shutdown/reset** — System > RouterBOARD; System > LEDs; System > Disks; LCD; Partition; BTRFS; Make Supout.rif; System > Reboot; System > Shutdown; System > Reset Configuration | 10 | 46 | 360 | H-MAP+H-ITEM+H-DOIT+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 4 pd |
| 26 | **Files/Log/Terminal descriptor** — Files; New Terminal | 2 | 29 | 81 | H-MAP+H-ITEM+H-DOIT+H-ACTION+H-TERM+H-FIELD+H-COND | QC-STD | 2 pd |
| 27 | **Tools I — ping/traceroute/profile/IP scan/netwatch/WoL** — Tools > Ping; Tools > Traceroute; Tools > Profile; Tools > IP Scan; Tools > Netwatch; Tools > WoL; Tools > Flood Ping; Tools > Ping Speed | 8 | 8 | 139 | H-MAP+H-DOIT+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 2 pd |
| 28 | **Tools II — bandwidth/speed/traffic-monitor/torch** — Tools > Bandwidth Test; Tools > BTest Server; Tools > Speed Test; Tools > Traffic Monitor; Tools > Torch | 5 | 6 | 101 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 2 pd |
| 29 | **Tools III — sniffer/traffic-generator(+stats)/apptraffic** — Tools > Packet Sniffer; Tools > Traffic Generator; Tools > Traffic Generator Stats; Tools > Apptraffic | 4 | 20 | 458 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 30 | **Tools IV — graphing/email/SMS/telnet/MAC-server/RoMON/netinstall** — Tools > Graphing; Tools > Email; Tools > SMS; Tools > Telnet; Tools > MAC Server; Tools > RoMON; Tools > Netinstall | 7 | 26 | 177 | H-MAP+H-ITEM+H-DOIT+H-QUERY+H-TERM+H-FIELD+H-COND | QC-STD | 3 pd |
| 31 | **WiFi (wave2) I — interface/CAP/scan/config** — WiFi form[0:13]: WiFi, CAP, CAPsMAN, WPS Client, Scan, Freq. Usage, Spectral Scan, Sniffer, Flat Snoop, Network, Network Radios, Labels, Configuration | 1 | 13 | 481 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 32 | **WiFi (wave2) II — channel/security/datapath/registration/ACL/provisioning** — WiFi form[13:33]: Channel, Security, Multi Passphrase Group, (tanpa judul), AAA, Datapath, Interworking, Steering, Neighbor Group, Registration, Access List, Provisioning, Radios, Regulatory Info, Radios Settings, Remote CAP, Set Identity, Connect, Countries, All Countries | 0 | 20 | 230 | H-MAP+H-ITEM+H-DOIT+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 33 | **Wireless legacy I — interface/hardware/virtual/WDS/scan** — Wireless form[0:33]: WiFi Interfaces, CAP, Wireless, Wireless (Hardware), Wireless (Atheros AR5212), Wireless (Atheros AR5211), Wireless (Prism), Wireless (Atheros AR5213), Wireless (Atheros AR5413), Wireless (Atheros 11N), Wireless (Atheros AR9271), Wireless (Atheros AR9300), Wireless (Atheros AR92xx), Wireless (Atheros AR9888), Wireless (IPQ4019), Wireless (QCA9984), Wireless (QCA9888), Virtual, WDS, WPS Client, Setup Repeater, Scanner, Freq. Usage, Spectral Scan, Alignment, Wireless Alignment Settings, Wireless Sniffer, Wireless Sniffer Settings, Wireless Sniffed Packets, Wireless Snooper, Wireless Frequency, Wireless Network, Wireless Station | 1 | 33 | 402 | H-MAP+H-ITEM+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 4 pd |
| 34 | **Wireless legacy II — station/W60G/access/registration/security/interworking + CAPsMAN** — Wireless form[33:50]: Wireless Snooper Settings, W60G, Align, W60G Scanner, W60G Station, Nstreme Dual, Access List, Registration, Connect List, Security Profiles, Channels, Interworking Profiles, Channel Lists, Countries, All Countries, Freq. Modes, Connect; Wireless > CAPsMAN | 1 | 34 | 544 | H-MAP+H-ITEM+H-DOIT+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 4 pd |
| 35 | **IPv6 dasar — addr/routes/ND/neighbors/pool/settings/DHCPv6** — IPv6 > Addresses; IPv6 > Routes; IPv6 > ND; IPv6 > Neighbors; IPv6 > Pool; IPv6 > Settings; IPv6 > DHCPv6 Client; IPv6 > DHCPv6 Server; IPv6 > DHCPv6 Relay | 9 | 20 | 222 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 36 | **IPv6 Firewall I — filter/NAT** — Firewall form[0:4]: Filter Rules, (tanpa judul), NAT, (tanpa judul) | 1 | 4 | 319 | H-MAP+H-FIELD+H-COND | QC-STD | 2 pd |
| 37 | **IPv6 Firewall II — mangle/raw/conn/addr-list** — Firewall form[4:11]: Mangle, Raw, (tanpa judul), Connections, Address Lists, (tanpa judul), (tanpa judul) | 0 | 7 | 346 | H-MAP+H-FIELD+H-COND | QC-STD | 2 pd |
| 38 | **Routing I — RIP/OSPF/BFD/router-id/tables/nexthops/rules/settings** — Routing > RIP; Routing > OSPF; Routing > BFD; Routing > Router ID; Routing > Tables; Routing > Nexthops; Routing > Rules; Routing > Settings | 8 | 24 | 212 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 39 | **Routing II — BGP/ISIS/filters/RPKI** — Routing > BGP; Routing > ISIS; Routing > Filters; Routing > RPKI | 4 | 30 | 470 | H-MAP+H-DOIT+H-FIELD+H-COND | QC-STD | 4 pd |
| 40 | **Routing III — IGMP/PIM/GMP + MPLS/VPLS/TE/settings** — Routing > IGMP Proxy; Routing > PIM SM; Routing > GMP; MPLS > MPLS; MPLS > VPLS; MPLS > Traffic Eng; MPLS > Settings | 7 | 33 | 335 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 41 | **Switch I — settings/ports/VLAN/rule/host/isolation/L3HW (varian A+B)** — Switch > Settings; Switch > Ports; Switch > VLAN; Switch > Rule; Switch > Host; Switch > Port Isolation; Switch > L3HW; Switch > Settings; Switch > Ports; Switch > VLAN | 10 | 19 | 358 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 42 | **Switch II — QoS A+B/FDB/ACL** — Switch > QoS; Switch > QoS; Switch > FDBs; Switch > ACL | 4 | 20 | 525 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 4 pd |
| 43 | **IP lanjutan I — IPsec/SSH/cloud** — IP > IPsec; IP > SSH; IP > Cloud | 3 | 16 | 239 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 44 | **IP lanjutan II — web-proxy/kid-control/traffic-flow/UPnP/SMB/socks/socksify/packing/media/NAT-PMP/reverse-proxy** — IP > Web Proxy; IP > Kid Control; IP > Traffic Flow; IP > UPnP; IP > SMB; IP > Socks; IP > Socksify; IP > Packing; IP > Media; IP > NAT PMP; IP > Reverse Proxy | 11 | 27 | 325 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 45 | **RADIUS/UserMan/TR069/ZeroTier/OpenFlow** — RADIUS; User Manager; TR069; ZeroTier; OpenFlow | 5 | 28 | 277 | H-MAP+H-ITEM+H-DOIT+H-FIELD+H-COND | QC-STD | 3 pd |
| 46 | **Container/App** — Container; App | 2 | 16 | 273 | H-MAP+H-ITEM+H-DOIT+H-SETUP+H-FIELD+H-COND | QC-STD | 3 pd |
| 47 | **Quick Set I — CPE/PTP/WISP/Home AP** — Quick Set form[0:9]: CPE, PTP Bridge AP, PTP Bridge CPE, WISP AP, Home AP, Home AP, Home AP Dual, Home AP Dual, Home Mesh | 1 | 9 | 617 | H-ITEM+H-FIELD+H-COND | QC-STD | 3 pd |
| 48 | **Quick Set II — LTE/W60G/ethernet/CAP/doit** — Quick Set form[9:26]: LTE, LTE AP, LTE AP, LTE AP Dual, LTE AP Dual, LTE Mesh, W60G, Ethernet, CAP, CPE Connect, PTP Connect, Copy To ACL, Remove From ACL, Upgrade, Countries, Countries, (tanpa judul) | 0 | 17 | 547 | H-MAP+H-ITEM+H-DOIT+H-FIELD+H-COND | QC-STD | 4 pd |
| 49 | **System lanjutan — NTP/PTP/GPS/UPS/SwOS/CMR/Figman/device-mode/keymat** — System > NTP Client; System > NTP Server; System > PTP; System > GPS; System > UPS; System > SwOS; System > CMR Client; System > Figman; System > Device Mode; System > Keymat Provider | 10 | 30 | 317 | H-MAP+H-ITEM+H-DOIT+H-QUERY+H-ACTION+H-FIELD+H-COND | QC-STD | 3 pd |
| 50 | **IoT — Bluetooth/MQTT/Modbus/LoRa/Wiliot/GPIO** — IoT > Bluetooth; IoT > MQTT; IoT > Modbus; IoT > LoRa; IoT > Wiliot; IoT > GPIO | 6 | 29 | 251 | H-MAP+H-ITEM+H-DOIT+H-FIELD+H-COND | QC-STD | 3 pd |
| 51 | **Dude I — settings/profiles/probes/tools/mibs/files/notifications/links/networks** — Dude > Settings; Dude > SNMP Profiles; Dude > Syslog Rules; Dude > Probes; Dude > Tools; Dude > Mibs; Dude > Files; Dude > Versions; Dude > Notifications; Dude > Links; Dude > Networks; Dude > Functions | 12 | 14 | 149 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 52 | **Dude II — network-maps/charts/devices/services/server-config** — Dude > Network Maps; Dude > Charts; Dude > Devices; Dude > Services; Dude > Server Config | 5 | 12 | 265 | H-MAP+H-ITEM+H-FIELD+H-COND | QC-STD | 2 pd |
| 53 | **Dude III — RouterOS Info** — Dude > RouterOS Info | 1 | 16 | 272 | H-MAP+H-FIELD+H-COND | QC-STD | 3 pd |

Subtotal Fase 1: **187 menu / 838 form / 13.256 field, 125 pd [ASUMSI]** (rata-rata ±2,7 pd/batch — murah karena descriptor-driven; batch termahal adalah yang field-nya padat: Quick Set I 617 field, WiFi I 481, Switch II 525, Wireless II 544).

Catatan per area yang wajib dicek saat QC (dari data inventaris):

- **Switch (41–42)**: 4 nama menu duplikat varian pred syscap (Settings/Ports/VLAN/QoS) — yang tampil harus tepat satu varian per perangkat; QoS varian A saja 327 field/10 form.
- **Wireless (33–34)**: 13 form varian hardware 0-field (Atheros/Prism/IPQ/QCA) — pred board yang menentukan; jangan tampilkan form kosong yang salah.
- **Files (26)**: 28 form termasuk set duplikat File/Text File/Directory/Store/Package/Backup/Script/Support Info/SSH Key ×2 — verifikasi pred-nya, jangan dobel tampil.
- **Quick Set (47–48)**: menu terberat (26 form/1.164 field, 18 item wizard) — tiap mode (CPE/WISP/Home AP/LTE/Mesh/CAP) diuji berdampingan sampai apply, di router uji yang boleh di-reset.
- **Firewall IP+IPv6 (15–17, 36–37)**: Filter/NAT/Mangle/Raw berbagi pola field yang sama (173/169/184/130 dan 163/154/176/124) — handler rule bersama, QC urutan rule + move + comment wajib; jangan uji di router produksi.
- **Dude (51–53)**: butuh server Dude di router uji; bila tidak tersedia, batch ini yang paling aman digeser ke akhir tanpa memblokir area lain [ASUMSI].

## Fase 2 — Fitur client non-descriptor lanjutan (Batch 54–57)

Fitur berikut tidak terwakili penuh oleh descriptor (descriptor-nya sudah dihitung di Fase 1: Files di Batch 26, Torch/Graphing/RoMON di Batch 28/30, Neighbors di Batch 14, New Terminal/Telnet di Batch 26/30) — batch ini membangun perilaku client-nya. Hitungan menu/form/field = 0 agar tidak dobel hitung.

| # | Batch | Menu | Form | Field | Dependensi handler | QC wajib | Estimasi [ASUMSI] |
|---|---|---:|---:|---:|---|---|---|
| 54 | **Client: Files transfer** — upload/download/drag-drop file, backup/restore, supout, progress + batal, verifikasi hash ukuran | 0 | 0 | 0 | Batch 26, H-SESS | QC-STD + transfer file besar & kecil dua arah, putus di tengah tidak merusak file tujuan | 5 pd |
| 55 | **Client: grafik live + Torch** — grafik interface/queue/resource real-time, Torch per interface (streaming, sortir, pause), Graphing riwayat | 0 | 0 | 0 | Batch 28/30, H-QUERY, H-COND (graph) | QC-STD + berdampingan angka Torch/grafik vs referensi pada trafik yang sama, stream 10 menit tanpa bocor memori [ASUMSI ambang] | 6 pd |
| 56 | **Client: RoMON connect + neighbor lanjutan** — jelajah topologi RoMON, connect-through ke perangkat di balik RoMON, gabung dengan discovery Batch 3 | 0 | 0 | 0 | Batch 3, Batch 30, H-SESS | QC-STD + connect-through nyata ke perangkat kedua lewat perangkat pertama | 5 pd |
| 57 | **Client: terminal penuh + lintas versi** — New Terminal/Telnet matang (resize, copy/paste, multi-sesi); regresi descriptor 7.19.6 (144/592/9.583) & 6.49.23 (116/541/7.526): menu/form mengikuti descriptor versi router, bukan hardcode 7.25.2 | 0 | 0 | 0 | Batch 26/30, H-TERM, H-DESC | QC-STD di 3 versi RouterOS; checklist paritas per versi terpisah, tidak dicampur penyebut 7.25.2 | 6 pd |

Safe Mode, MAC connect, dan neighbor discovery sudah di Batch 3–4 (inti, sebelum area); Files, grafik, Torch, RoMON, terminal dimatangkan di Batch 54–57 sesudah descriptor-nya terbukti di Fase 1.

Subtotal Fase 2: **22 pd [ASUMSI]**.

## Fase 3 — Gerbang paritas & rilis (Batch 58–59)

| # | Batch | Menu | Form | Field | Dependensi handler | QC wajib | Estimasi [ASUMSI] |
|---|---|---:|---:|---:|---|---|---|
| 58 | **Sapu paritas 100%** — jalankan checklist inventaris penuh: 187 menu dibuka, 838 form dirender + screenshot, 13.256 field terverifikasi tampil/terikat; temuan selisih vs referensi diperbaiki di batch ini, bukan ditunda; uji berdampingan ulang sampel tiap group (11 group) | 0* | 0* | 0* | Batch 1–57 | QC-STD skala penuh + laporan checklist 187/187, 838/838, 13.256/13.256 dengan bukti screenshot per form | 8 pd |
| 59 | **Stabilisasi & rilis** — soak sesi panjang/multi-window, performa list besar (Connections/Registration/Hosts), packaging Windows + tanda tangan digital, rollback rilis | 0 | 0 | 0 | Batch 58 | QC-STD + uji install bersih di Windows, buka–connect–Safe Mode–Files–Torch–terminal dalam satu sesi | 5 pd |

\* Batch 58 tidak menambah cakupan baru; ia memverifikasi total Fase 1. Subtotal Fase 3: **13 pd [ASUMSI]**.

## Jadwal paralel 6–10 minggu [ASUMSI]

Total beban: Fase 0 33 pd + Fase 1 125 pd + Fase 2 22 pd + Fase 3 13 pd = **193 pd [ASUMSI]**.

| Skenario [ASUMSI] | Sub-tim paralel | Hitungan | Kalender |
|---|---:|---|---|
| Cepat | 6 | 193 pd ÷ 6 ≈ 32 hari kerja + gerbang fondasi/rilis | **±6–7 minggu** |
| Basis | 5 | 193 pd ÷ 5 ≈ 39 hari kerja | **±8 minggu** |
| Hati-hati | 4 | 193 pd ÷ 4 ≈ 48 hari kerja | **±10 minggu** |

Pembagian lane yang menjaga urutan numerik (dispatch tetap dari nomor terkecil; lane hanya menentukan siapa mengerjakan):

- **Lane A (core/client)**: Batch 1–6 → 54–59. Lane ini kritis di awal dan akhir; jangan dibebani batch area di minggu 1–2.
- **Lane B (network inti)**: Batch 7–21 (Interfaces/Bridge/IP/Firewall/Queues/PPP/Hotspot).
- **Lane C (system/tools)**: Batch 22–30.
- **Lane D (nirkabel/IPv6)**: Batch 31–37.
- **Lane E (routing/switch/lanjutan)**: Batch 38–53 (Routing/Switch/IP lanjutan/RADIUS-Container/Quick Set/System lanjutan/IoT/Dude).

Gerbang minggu [ASUMSI]: minggu 1–2 fondasi (1–6) + batch area pertama yang dependensinya lulus; minggu 2–7 Fase 1 bergulir per lane; minggu 7–8 Fase 2; minggu 8–9 sapu paritas (58); minggu 9–10 stabilisasi/rilis (59) + buffer temuan QC. Skenario 6 minggu hanya tercapai bila handler Fase 0 benar-benar generik (tidak ada hardcode per form) dan harness screenshot QC-STD otomatis sejak Batch 1 — bila tiap form ternyata butuh penyesuaian manual, estimasi Fase 1 naik dan target realistis bergeser ke ujung 10 minggu atau lebih [ASUMSI].

## Risiko & penuntas

- **Descriptor ≠ perilaku penuh**: pred/cond/dynamic (972 cond, 1.440 dynamic) dan aksi khusus (Quick Set apply, setup wizard, doit destruktif seperti Reset Configuration/Reboot) adalah sumber selisih terbesar; penuntasnya QC berdampingan per batch, bukan asumsi render = benar.
- **Perangkat uji**: area Switch/Wireless/LTE/IoT/Dude butuh hardware/fitur yang cocok agar pred-nya tampil; tanpa itu QC batch tersebut hanya render-fixture dan harus dilabeli belum terbukti di perangkat nyata.
- **Jangan uji destruktif di produksi**: Firewall/Queues/PPP/Hotspot/Quick Set/Reset hanya di router uji yang boleh di-reset; Safe Mode (Batch 4) wajib lulus sebelum batch area mana pun menyentuh router bersama.
- **Angka paritas jujur**: progres dilaporkan sebagai menu/form/field yang sudah lulus QC-STD dari penyebut 187/838/13.256 — nomor batch bukan persen kemajuan.
