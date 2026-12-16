//! Model descriptor generik + fixture Batch 7–19 (Interfaces I–III,
//! Bridge I–II + Mesh/Dot1X/Marks, IP dasar, IP DHCP, IP
//! DNS/Neighbors/Services/SNMP/TFTP, IP Firewall I Filter, IP
//! Firewall II NAT/Mangle, IP Firewall III Raw/Service Ports/
//! Connections/Tracking/Address Lists/Layer7, Queues, PPP I
//! interface/server/client/PPTP/SSTP/L2TP).
//!
//! Batch 7 membuktikan handler generik (H-MAP/H-ITEM/H-DOIT/H-ACTION/
//! H-FIELD/H-COND) pada 10 form pertama menu Interfaces descriptor
//! nyata 7.25.2 (`roteros.jg` form[0:10], 393 field inventaris)
//! melawan engine mock lokal. Batch 8 melanjutkan form[10:25]
//! (15 form tunnel/VLAN/VXLAN/VRRP/bonding, 168 field, H-MAP+H-QUERY).
//! Batch 9 menutup form[25:36] (11 form LTE/modem) + menu 6to4
//! (`ipv6.jg`, 3 form), gre6 (1), WireGuard (4), Port Mapping (1),
//! LTE eSIM (5): total 25 form / 247 field.
//! Ini BUKAN bukti router nyata: belum ada login, belum ada nilai
//! dari perangkat, semua CRUD/query di test berjalan di store/engine
//! in-memory berlabel mock.
//!
//! Keanehan descriptor area ini yang ditangani generik di sini:
//! - `hide:1` pada form (Detect Internet State, Interface Lists, PWR,
//!   Power Cycle, Cable Test): form sub-layar yang dibuka lewat
//!   contextmenu, bukan tab utama — model tetap menyimpannya agar
//!   contextmenu bisa membukanya, strip tab menyembunyikannya.
//! - `nonaddable:1` (Interface, Ethernet, PWR) dan `ro:1` (Detect
//!   Internet State): gerbang Tambah/Hapus/edit mengikuti descriptor.
//! - `inherit:'iface'` + `typevalue` (Ethernet=1, PWR=63, EoIP=17):
//!   form turunan interface generik; dicatat di model untuk dispatch
//!   baris Interface -> form turunan sesudah login nyata terbukti.
//! - `opt` ber-id sendiri (EoIP IPsec Secret `b7da`, Keepalive
//!   `b7d4`): id opt adalah bool pengaktif, anaknya field nilai
//!   terpisah (`s7db` secret, interval+number keepalive). Keduanya
//!   field wire berbeda dan keduanya wajib terkumpul — sebelumnya
//!   anak opt hilang dari daftar field.
//! - Id duplikat raw+presentasi (Ethernet `u40a` combo number
//!   nonpublic sentinel 4294967295 + Combo Mode enm): satu nilai wire,
//!   default kemunculan pertama (raw sentinel) menang agar cond
//!   presentasi tidak tampil palsu di data mock.
//!
//! Keanehan Batch 8 yang ditangani generik:
//! - `values:{type:'pair',c:[dynamic,static]}` (VRRP Group
//!   Authority): pilihan statis none/self di anak static pair —
//!   `field::spec_from_node` kini membacanya, bukan hanya values.map.
//! - `allow:'46/'` (VETH Address/DHCP Address): '/' berarti notasi
//!   prefix ip/prefix sah — parser addr kini menerimanya hanya bila
//!   allow memuat '/', dan menolak prefix di luar rentang.
//! - `ro:1` pada union (FDB Remote Ip): merambat ke field anak
//!   ipaddr/ip6addr di model (`collect_fields`) dan renderer H-COND.
//! - Form 0-field inherit iface (Loopback/VRF hide+nonaddable+
//!   nonpublic, VRF juga ro): model tetap menyimpannya untuk dispatch
//!   typevalue; CRUD mock-nya tanpa field tetap jalan (comment/
//!   enable/move/undo), gerbang tambah/hapus tertutup descriptor.
//! - Pred form nyata: VETH syscap 2, MACsec/Profiles not-arch-smips —
//!   caps belum diketahui tetap tampil, caps cocok/salah menentukan.
//! - `def` tipe berskala adalah wire mentah (VRRP Interval
//!   fixedpoint def 100 skala 100 = 1.00s): default tidak lagi
//!   mengalikan skala kedua kalinya (100 -> 10000).
//!
//! Batch 10 melanjutkan menu Bridge form[0:8] (8 form, 393 field:
//! Bridge, Settings, Ports, VLANs, MSTIs, Port MST Overrides, MVRP
//! Attributes, Filters) melawan engine mock yang sama.
//!
//! Keanehan Batch 10 yang ditangani generik:
//! - `group`/`not` ber-id (Filters 19+46) adalah bool wire pengaktif
//!   grup matcher / inversi "!": spec bool, checkbox dirender, dan
//!   nama duplikat group vs not ("MAC Protocol") dimenangkan not di
//!   `name_values_map` karena cond `ip` menguji inversi-nya.
//! - `def` number radix 16 adalah nilai wire desimal (MAC
//!   Protocol-Num 2048 = 0x800 "ip"), bukan teks hex.
//! - `def` macaddr numerik 255 (mask Filters) = byte mask diulang.
//! - Wrapper `opt` tanpa id beranak ipaddr/ip6addr (Status Bridge):
//!   default belum diset, bukan contoh "0" yang ditolak inner.
//! - `values pair` beranak defenum (Peer Port none=4294967295).
//! - `def` di luar rentang (Identifier Port MST Overrides def 60,
//!   maks 31): default jatuh ke min, tetap valid round-trip.
//! - Form hide+ro tanpa nonaddable (MVRP Attributes, dibuka
//!   contextmenu autostart dari VLANs): gerbang tambah/hapus/edit
//!   tertutup oleh ro saja.
//!
//! Keanehan Batch 9 yang ditangani generik:
//! - Menu tanpa `name`, hanya `title` (6to4, gre6, Marks): dulu
//!   ter-skip diam-diam dari pohon menu; nama kini jatuh ke title.
//! - Menu `nonpublic:1` (Port Mapping ber-`owner` Quick Set, LTE
//!   eSIM): tetap di model agar contextmenu/owner bisa membukanya,
//!   disembunyikan dari pohon menu kecuali sedang terpilih.
//! - `removable:1` adalah gerbang hapus terpisah (LTE nonaddable
//!   tapi removable; Connections ro tapi removable): Tambah dan
//!   Hapus tidak lagi digabung satu gerbang.
//! - Form `nonpublic:1` selalu berpasangan `hide:1` (114 form):
//!   dicatat di model untuk dispatch, tab tetap mengikuti hide.
//!
//! Batch 11 menutup Bridge form[8:13] (daftar chain Filters, NAT,
//! daftar chain NAT, Hosts, MDB) + menu Mesh (4 form), Dot1X
//! (4 form), Marks (2 form): total 15 form / 265 field.
//!
//! Keanehan Batch 11 yang ditangani generik:
//! - Form tanpa `title` DAN tanpa `name` (daftar chain Bridge
//!   path [20,30]/[20,28], sumber `values dynamic` filter/jump
//!   Filters/NAT) adalah daftar nilai lookup, bukan tab: model
//!   menyembunyikannya dari strip tab dan judulnya diberi akhiran
//!   path descriptor agar identitasnya tidak bertabrakan dengan
//!   form Bridge utama (kunci runtime/nilai memakai judul).
//! - Form tanpa `title` tapi ber-`name` (Marks: Flow Mark/Conn
//!   Mark, `autostart:1`, sumber dynamic packet/conn mark):
//!   judul jatuh ke `name`, tab tetap tampil dan bisa dibedakan.
//! - `multinumber` beranak enm berkunci jarang (EAP Methods
//!   13/21/25/26): contoh default diambil dari kunci pilihan
//!   anaknya, bukan "1,2,3" yang ditolak parser-nya sendiri.
//! - `addr allow:'46m'` (MDB Group; pola sama Ping To): 'm'
//!   ditafsir MAC diizinkan [ASUMSI dari dua konteks itu] —
//!   alamat MAC ber-pemisah diterima, hostname/prefix tetap
//!   ditolak karena kelasnya tidak ada di allow.
//!
//! Batch 13 menutup IP DHCP (`dhcp.jg` grup IP: Client 2 form,
//! Server 9 form termasuk DHCP Setup wizard, Relay 1 form —
//! total 12 form / 166 field; DHCPv6 grup IPv6 bukan cakupan).
//!
//! Keanehan Batch 13 yang ditangani generik:
//! - `multiraw` beranak `macaddr` (DHCP Alert Valid/Unknown
//!   Servers): elemennya MAC, bukan hex raw — contoh default
//!   multi* kini diambil dari contoh anaknya di `field.rs`,
//!   bukan "DEADBEEF" yang ditolak parser elemennya sendiri
//!   (anak tuple/union dikecualikan: default multi tetap kosong).
//! - Id duplikat satu nilai wire: Client `uf` (Default Route
//!   Distance + opt number tuple Routing Tables) dan Leases
//!   `b7e` (Block Access bool + blocked flag) — default
//!   kemunculan pertama menang, pola Batch 7/12.
//! - Cond atas slot `dynamic` (Leases stat/rostat-makero/dyn):
//!   lease statis vs dinamis menentukan field tampil/read-only
//!   dan doit Make Static; slot belum diketahui = tampil.
//! - DHCP Setup `setup` ber-path sama dengan form DHCP `map`
//!   [23,0] (wizard membuat objek yang sama) dan `nameval`
//!   concat Leases — identitas form judul+tipe, bukan path.
//! - Sentinel 4294967295 tanpa label descriptor (DHCP Option
//!   Set enm opt, Client MAC Limit) dipertahankan mentah;
//!   label hanya dari descriptor (forever/never/all/static-only).
//!
//! Batch 14 menutup IP DNS/Neighbors/Services/SNMP/TFTP
//! (`roteros.jg` grup IP: DNS 5 form, Neighbors 3, Services 2,
//! SNMP 3, TFTP 2 — total 15 form / 195 field).
//!
//! Keanehan Batch 14 yang ditangani generik:
//! - Enm berlabel kosong GANDA (Neighbors Unpacking lubang
//!   2/4/5/6) adalah nilai reserved
//!   di array descriptor: tampil sebagai nilai wire-nya dan
//!   input kosong ditolak, bukan diam-diam memilih lubang
//!   pertama (`field::empty_label_holes`). Label kosong tunggal
//!   (Status ["",off,on] Batch 8, Trap Version lubang 2) tetap
//!   tampil kosong dan round-trip-nya utuh.
//! - `def` eksplisit mengalahkan defenum (Services Certificate
//!   def sentinel 4294967295 vs defenum none=0): default
//!   sentinel membuat cond `cert` (not sentinel) jujur mati
//!   sampai sertifikat benar-benar dipilih.
//! - Id duplikat deck vs union Value ro/nonpublic/opt (DNS
//!   Static), Old File/File satu id beda cond supportmsgid
//!   (Adlist), dan dua set satu id beda nama (LLDP System Caps
//!   u11): default kemunculan pertama menang, pola Batch 7/12/13.
//! - Path sama antar menu (Discovery Settings [20,17] = IP
//!   Settings Batch 12; LLDP [10,1] = Neighbors) dan judul sama
//!   antar menu (Settings di DNS/TFTP): identitas wajib
//!   grup+menu+judul, bukan path/judul saja.
//! - Form ro ber-doit global (DNS Cache Flush Cache), form
//!   nonaddable tapi bisa diedit (Services), dan form
//!   hide+ro+nonpublic+autostart sumber dynamic (SNMP Trap
//!   Generators [34,2]): gerbang mengikuti descriptor apa adanya.
//!
//! Batch 15 menutup IP Firewall I Filter (`roteros.jg` grup IP,
//! menu Firewall form[0:2]: Filter Rules 173 field + daftar chain
//! lookup [20,2] 1 field — total 2 form / 174 field; NAT/Mangle/
//! Raw/dst Batch 16–17, Firewall IPv6 bukan cakupan).
//!
//! Keanehan Batch 15 yang ditangani generik di `field.rs`:
//! - `max:0` sentinel tanpa batas (Connection Bytes numberrange
//!   unit:1), bukan batas nol yang menolak default-nya sendiri.
//! - Values static pada string (Connection Type ["ftp",...])
//!   adalah saran nama: kanonik string itu sendiri, bukan indeks.
//! - Lubang label kosong ganda di `specials` number (ICMP type
//!   lubang 1/2/6/7) tampil nilai wire, pola enm Batch 14.
//! - Def netmask mask wire 4294967295 = /32, bukan contoh /24.
//! - Multibits min elemen (Address Type min:1): default dari
//!   kunci anak enm pertama, bukan kosong yang ditolak parser.
//! - Batas max numberrangelist (port 65535) berlaku per elemen.
//! - `deflow/defhigh` numberrange (TCP MSS 1460..65535) adalah
//!   default descriptor, bukan contoh generik 0..100.
//! - Nama field duplikat tanpa cond penentu (TCP Flags opt vs
//!   multitristate, Limit not vs group, Address Type src/dst,
//!   Burst Limit/Dst. Limit): kemunculan pertama menang di
//!   `name_values_map`; cond tcp/tcpudp/icmp hanya membaca
//!   Protocol/Protocol-Not/Protocol-Num yang unik.
//!
//! Batch 16 menutup IP Firewall II NAT/Mangle (`roteros.jg` grup
//! IP, menu Firewall form[2:6]: NAT 169 field + daftar chain
//! [20,4], Mangle 184 field + daftar chain [20,6] — total 4 form /
//! 355 field; Raw/dst Batch 17, Firewall IPv6 bukan cakupan).
//!
//! Keanehan Batch 16 yang ditangani generik:
//! - Enm combo editable beranak `c[]` (New TCP MSS/DSCP/Priority
//!   Mangle, satuan Limit): pilihan statis nilai khusus, anak
//!   number nilai bebas berbatas — parse/display/widget di
//!   `field.rs` kini memakai spec anaknya (105 kemunculan).
//! - `alias` Passthrough di 9 pane deck Mangle adalah rujukan
//!   field bool yang sama di pane mark packet: renderer H-COND
//!   (`cond::collect_alias_targets`) merender targetnya, satu
//!   nilai wire untuk semua pane.
//! - Id dipakai ulang antar form beda arti (u3f2 Reject With NAT
//!   vs New Priority Mangle, u3f3 Socksify Service vs New
//!   DSCP, u3f4 SOCKS5 Server vs Route Dst.): identitas nilai
//!   wajib judul form + id, bukan id saja.
//! - Deck NAT memuat pane Reject With vals[11] padahal Action NAT
//!   tidak punya pilihan reject/drop, dan peta icons bersama
//!   tidak memuat ikon endpoint-independent-nat (26) maupun
//!   sniff/clear-DF/route Mangle (7/8/39/41): descriptor apa
//!   adanya, tidak dikarang pilihan/ikon pengganti.
//! - Cond hidedynamicly atas Action (same/nredir/ein NAT,
//!   snifpc Mangle): pred adalah syarat tampil di dalam pane
//!   deck-nya (To Addresses sembunyi untuk redirect/masquerade
//!   walau pane-nya aktif), pola cond Batch 7.
//!
//! Batch 17 menutup IP Firewall III (`roteros.jg` grup IP, menu
//! Firewall form[6:14]: Raw 130 field + daftar chain [20,86],
//! Service Ports 4, Connections 37, Tracking item 21, Address
//! Lists 6 + daftar nama list [20,34], Layer7 Protocols 2 —
//! total 8 form / 202 field; Firewall IPv6 bukan cakupan).
//!
//! Keanehan Batch 17 yang ditangani generik:
//! - Connections `ro:1` + `removable:1` + `maxobjs:10000`:
//!   gerbang tambah/edit tertutup, hapus baris tetap terbuka
//!   (pola LTE Batch 9), pesan batas objek descriptor utuh.
//! - Statusbar Connections ber-path Tracking [20,17] memuat
//!   Max Entries id `ue` yang sama dengan Reply Dst. Port di
//!   form yang sama: satu nilai wire per id, default kemunculan
//!   pertama menang; sumber aslinya item Tracking (id `ue` ro
//!   di sana), bukan baris koneksi.
//! - Service Ports nonaddable, Name ro, cond `sip` pred string
//!   atas Name (hidedynamicly): field SIP hanya tampil untuk
//!   baris bernama sip; Ports multinumber `max:8` adalah batas
//!   jumlah elemen, batas nilai port ada di anak number-nya.
//! - Address Lists: union single Address (network range/maskid
//!   atau string hostname), Parent number nonpublic def
//!   sentinel 4294967295 (treeon), Timeout opt>interval,
//!   Creation Time dateandtime ro; daftar nama list [20,34]
//!   adalah sumber dinamis matcher Filter/NAT/Mangle/Raw.
//! - Raw Action 9 pilihan termasuk no track (42) ber-ikon
//!   lengkap di peta icons bersama, tapi deck-nya tetap memuat
//!   pane Reject With vals[11] yang tidak terjangkau dari
//!   pilihan Action Raw — descriptor apa adanya, pola NAT
//!   Batch 16. Timeout pane address-list interval ber-specials
//!   none dynamic=0 / none static=4294967295 di atas max-nya.
//!
//! Batch 18 menutup Queues (`roteros.jg` menu top-level tanpa
//! grup: Simple Queues 65 field, Interface Queues 4, Queue Tree
//! 22, Queue Types 50 — total 4 form / 141 field).
//!
//! Keanehan Batch 18 yang ditangani generik:
//! - Parent Queue Tree `values pair` bersarang (pair[pair[static
//!   global=16777204, dynamic interface], dynamic antrean
//!   ber-pred slot dynamic bool 0]): map statis dicari rekursif
//!   di pohon pair, dan enm ber-sumber dynamic di samping
//!   pilihan statis bukan daftar tertutup (`dynamic_values` di
//!   `field.rs`: parse/validate/widget combo+teks) — id antrean
//!   dinamis tetap sah, pola Group Authority Batch 8.
//! - Active Queue Type defenum berantai (queue-tree di luar,
//!   no-queue di dalam, lalu dynamic Queue Types): lapis
//!   pertama def_option, lapis berikutnya pilihan statis.
//! - Target Simple Queues `multi` min:1 beranak union single
//!   (network/network6/interface dinamis) ber-`optid` b75:
//!   contoh elemen default dari varian pertama union (bukan
//!   "1" fallback min), parse union mencoba varian anaknya
//!   berurutan; optid/maskid descriptor utuh, bukan field.
//! - Overhead Queue Types `integer` min 4294967232 = -64
//!   terbungkus 32-bit (max 256): min/max/def integer di-unwrap
//!   hanya bila min terbungkus; number unsigned tidak disentuh.
//! - Overhead Scheme multinumber beranak enm def 1 (raw,
//!   pilihan pertama berlabel kosong): elemen default dari def
//!   anak, bukan tiga kunci pertama berlabel kosong.
//! - Statusbar Simple/Queue Tree ber-path Queue Tree [20,12]
//!   cmd 3 memuat bytes u2 + decimal u1 tanpa nama: id u1
//!   bentrok dengan Target network/Parent di form yang sama
//!   (satu nilai wire, default kemunculan pertama menang).
//! - Queue Type enm dinamis Queue Types def 4294967294 (-2
//!   terbungkus, tanpa defname): sentinel dipertahankan mentah,
//!   label hanya dari descriptor. Cond `isdef` Queue Types
//!   (slot default bool 1, canreseton) + preset + deck selon
//!   Kind 9 pane (kind 0 kosong dan 7 none tanpa pane).
//!
//! Batch 19 menutup PPP I (`ppp.jg` menu top-level PPP
//! form[0:14]: Interface 13 field, PPP Server 12, PPP Client
//! 25, PPP Scanner query 8, PPP Info action 22, PPTP Server
//! item 7, PPTP Server Binding 2, PPTP Client 15, SSTP Server
//! item 13, SSTP Server Binding 2, SSTP Client 24, L2TP Server
//! item 19, L2TP Server Binding 2, L2TP Client 23 — total 14
//! form / 187 field; OVPN/PPPoE/Secrets/Profiles dst Batch 20).
//!
//! Keanehan Batch 19 yang ditangani generik:
//! - Toggle Simple/Advanced Mode PPP Client ber-id NUMERIK
//!   `id:1001` (satu-satunya field ber-id numerik 7.25.2,
//!   pola sama Wireless): `desc::node_id` menormalkan id
//!   string/numerik di collect + renderer H-COND — tanpa itu
//!   field hilang diam-diam (186, bukan 187) dan cond `adv`
//!   atas umode tidak punya nilai penentu.
//! - Form turunan PPP (Server/Client/Binding PPTP/SSTP/L2TP)
//!   hide+nonpublic+inherit 'ppp' ber-prefix/typevalue: dispatch
//!   baris Interface generik 'ppp' (nonaddable, typevalue
//!   sentinel 4294967295, typeon 'type'), bukan tab utama.
//! - PPP Info action: id duplikat raw nonpublic + numbar
//!   presentasi (u1a/u1b/u1c, SINR def sentinel 2147483648,
//!   ejaan label warna "excelent" descriptor apa adanya);
//!   cond sinr/rsrp/rsrq hidedynamicly atas sentinel itu.
//! - Union single Connect To/Proxy beranak tanpa nama
//!   (ipaddr zeroinvalid / ip6addr / string min:1): nama anak
//!   jatuh ke id-nya, varian dicoba berurutan pola Batch 18.
//! - Set Authentication/Allow def 30 = bit 1|2|3|4
//!   (mschap2/mschap1/chap/pap), Ciphers set kunci bit 0/1
//!   tanpa def; enm berlubang Protocol {0,2,3}, Cookie
//!   {0,4,8}, Digest {0,1,99}, TLS Version label kosong
//!   tunggal ["any","","only-1.2"] pola Batch 14.
//! - Profile enm dinamis [27,102] def sentinel 4294967294
//!   tanpa defname dipertahankan mentah (pola Queue Type
//!   Batch 18); Certificate defenum none=0 + dinamis [19,1]
//!   ber-pred slot type=1; addr Connect To allow '46Dv'
//!   (IPv4/IPv6/hostname, prefix ditolak tanpa '/').

use crate::desc::{self, DeviceCaps};
use crate::field::{self, FieldSpec};
use smi_winbox_poc::jg::{Jg, KNOWN_TYPES};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Default)]
pub struct Field {
    pub name: String,
    pub ty: String,
    pub id: String,
    pub read_only: bool,
    /// `nonpublic:1`: field internal (caps/sfp/raw sentinel) — dipakai
    /// cond/slot, tidak ditampilkan sebagai baris edit dialog.
    pub nonpublic: bool,
    pub spec: FieldSpec,
}

#[derive(Debug, Clone)]
pub struct Form {
    pub title: String,
    pub ty: String,
    pub fields: Vec<Field>,
    /// Node descriptor form utuh untuk renderer H-COND/engine.
    pub node: Jg,
    /// `hide:1`: sub-form contextmenu, bukan tab utama menu.
    /// Form tanpa title+name (daftar nilai lookup, Batch 11)
    /// juga hidden walau descriptor tidak menulis hide.
    pub hidden: bool,
    /// `nonaddable:1`: baris tidak bisa ditambah (fisik).
    pub nonaddable: bool,
    /// `removable:1`: baris boleh dihapus walau nonaddable/ro
    /// (Batch 9: LTE; pola sama Connections/Jobs di area lain).
    pub removable: bool,
    /// `ro:1` pada form: seluruh form hanya-baca.
    pub read_only: bool,
    /// `nonpublic:1` pada form: sub-form internal (selalu hide).
    pub nonpublic: bool,
    /// `inherit:'iface'` dsb: form generik induknya.
    pub inherit: String,
    /// `generic:'iface'` pada form induk generik.
    pub generic: String,
    /// `typevalue`: nilai tipe baris yang membuka form turunan ini.
    pub typevalue: Option<i64>,
}

impl Form {
    /// Gerbang Tambah baris map mengikuti descriptor.
    pub fn can_add(&self) -> bool {
        !self.nonaddable && !self.read_only
    }
    /// Gerbang Hapus: `removable:1` membuka hapus walau form
    /// nonaddable/ro; tanpa itu mengikuti gerbang Tambah.
    pub fn can_remove(&self) -> bool {
        self.removable || self.can_add()
    }
    /// Gerbang edit/enable/comment/move baris map.
    pub fn can_edit_rows(&self) -> bool {
        !self.read_only
    }
    /// Tampil di strip tab menu: form hide hanya tampil bila sedang
    /// terpilih (dibuka lewat contextmenu) agar pengguna tidak hilang.
    pub fn tab_visible(&self, selected: bool) -> bool {
        !self.hidden || selected
    }
}

#[derive(Debug, Clone, Default)]
pub struct Menu {
    pub group: String,
    pub name: String,
    pub forms: Vec<Form>,
    /// `nonpublic:1`: menu internal (dibuka contextmenu/owner,
    /// bukan pohon menu utama).
    pub nonpublic: bool,
    /// `owner:{title}`: menu pemilik yang membuka menu ini
    /// (mis. Port Mapping milik Quick Set), kosong bila tidak ada.
    pub owner: String,
}

impl Menu {
    /// Tampil di pohon menu: nonpublic hanya tampil bila sedang
    /// terpilih (dibuka lewat contextmenu/owner) agar tidak hilang.
    pub fn tree_visible(&self, selected: bool) -> bool {
        !self.nonpublic || selected
    }
}

fn flag(node: &Jg, key: &str) -> bool {
    desc::node_flag(node, key)
}

pub fn collect_fields(node: &Jg, out: &mut Vec<Field>, warnings: &mut Vec<String>) {
    collect_fields_ro(node, out, warnings, false);
}

/// `inherited_ro`: `ro:1` pada kontainer union/opt merambat ke field
/// anaknya (Batch 8: FDB Remote Ip union ro:1, anak ipaddr/ip6addr
/// tanpa ro sendiri — tanpa rambatan keduanya tampil bisa diedit).
/// ro/nonpublic level form tidak dirambatkan di sini; itu gerbang
/// form (`Form::read_only`/`hidden`), bukan flag tiap field.
fn collect_fields_ro(
    node: &Jg,
    out: &mut Vec<Field>,
    warnings: &mut Vec<String>,
    inherited_ro: bool,
) {
    match node {
        Jg::Array(items) => items
            .iter()
            .for_each(|i| collect_fields_ro(i, out, warnings, inherited_ro)),
        Jg::Object(_) => {
            let ty = node.get("type").and_then(|t| t.as_str()).unwrap_or("");
            if !ty.is_empty() && !KNOWN_TYPES.contains(&ty) {
                warnings.push(format!("tipe asing '{ty}' ditampilkan generik"));
            }
            if ty == "opt" {
                if let Some(own_id) = desc::node_id(node) {
                    // opt ber-id: bool pengaktif + anak field nilai
                    // terpisah. Kumpulkan keduanya, lalu turun ke anak.
                    let mut spec = FieldSpec::simple("bool");
                    spec.def = match node.get("def") {
                        Some(Jg::Num(n)) if *n != 0.0 => Some("yes".into()),
                        Some(Jg::Num(_)) => Some("no".into()),
                        _ => None,
                    };
                    out.push(Field {
                        name: node
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or(&own_id)
                            .into(),
                        ty: "opt-bool".into(),
                        id: own_id,
                        read_only: inherited_ro || flag(node, "ro"),
                        nonpublic: flag(node, "nonpublic"),
                        spec,
                    });
                    if let Some(child) = node.get("c") {
                        collect_fields_ro(
                            child,
                            out,
                            warnings,
                            inherited_ro || flag(node, "ro"),
                        );
                    }
                    return;
                }
                // opt tanpa id: satu field anak ber-id menjadi field
                // opt (checkbox aktif + widget anak).
                // Batch 39: opt tanpa id beranak id banyak
                // (Filter Wizard: bool pengaktif + nilai + ...)
                // bukan satu field opt — semua anak dikumpulkan
                // lewat traversal normal di bawah, bukan hanya
                // anak pertama (46 field hilang).
                let id_children = node
                    .get("c")
                    .and_then(|c| c.as_array())
                    .map(|a| a.iter().filter(|c| desc::node_id(c).is_some()).count())
                    .unwrap_or(0);
                if id_children == 1 {
                    let child = node
                        .get("c")
                        .and_then(|c| c.as_array())
                        .and_then(|a| a.iter().find(|c| desc::node_id(c).is_some()))
                        .unwrap();
                    let id = desc::node_id(child).unwrap_or_default();
                    let inner_ty = child.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    out.push(Field {
                        name: node
                            .get("name")
                            .and_then(|v| v.as_str())
                            .or_else(|| child.get("name").and_then(|v| v.as_str()))
                            .unwrap_or(&id)
                            .into(),
                        ty: format!("opt>{inner_ty}"),
                        id,
                        read_only: inherited_ro || flag(node, "ro") || flag(child, "ro"),
                        nonpublic: flag(child, "nonpublic"),
                        spec: field::spec_from_node(node, false),
                    });
                    // Batch 39: anak opt bisa beranak field lagi
                    // (Filter Wizard: bool pengaktif membungkus
                    // cond berisi field nilai) — kumpulkan juga,
                    // jangan return membuangnya.
                    if let Some(grand) = child.get("c") {
                        collect_fields_ro(
                            grand,
                            out,
                            warnings,
                            inherited_ro || flag(node, "ro"),
                        );
                    }
                    return;
                }
            }
            if let (Some(id), true) = (desc::node_id(node), !ty.is_empty()) {
                out.push(Field {
                    name: node
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&id)
                        .into(),
                    ty: ty.into(),
                    id,
                    read_only: inherited_ro || flag(node, "ro"),
                    nonpublic: flag(node, "nonpublic"),
                    spec: field::spec_from_node(node, false),
                });
            }
            let child_ro =
                inherited_ro || (matches!(ty, "union" | "opt") && flag(node, "ro"));
            for key in ["c", "panes", "request", "views", "model", "status", "graphs"] {
                if let Some(child) = node.get(key) {
                    collect_fields_ro(child, out, warnings, child_ro);
                }
            }
        }
        _ => {}
    }
}

pub fn menus_from_descriptor(
    root: &Jg,
    caps: &DeviceCaps,
    warnings: &mut Vec<String>,
) -> Vec<Menu> {
    let mut menus = Vec::new();
    let Some(items) = root.as_array() else { return menus };
    for item in items {
        // Batch 9: menu 6to4/gre6/Marks hanya ber-`title` tanpa
        // `name` — jatuh ke title, jangan hilang dari pohon menu.
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| item.get("title").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string();
        if name.is_empty() || !desc::visible(item, caps, warnings) {
            continue;
        }
        let mut forms = Vec::new();
        if let Some(children) = item.get("c").and_then(|v| v.as_array()) {
            for child in children {
                if !desc::visible(child, caps, warnings) {
                    continue;
                }
                let ty = child.get("type").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if !ty.is_empty() && !KNOWN_TYPES.contains(&ty.as_str()) {
                    warnings.push(format!("form tipe asing '{ty}' ditampilkan generik"));
                }
                let mut fields = Vec::new();
                collect_fields(child, &mut fields, warnings);
                // Batch 11: judul form jatuh berurutan title ->
                // name -> nama menu. Tanpa title+name form adalah
                // daftar nilai lookup (chain Filters/NAT): hidden
                // dari strip tab, judul diberi akhiran path agar
                // tidak bertabrakan dengan form utama menu yang
                // sama. Ber-name tanpa title (Flow/Conn Mark)
                // tetap tab berjudul name-nya.
                let desc_title = child
                    .get("title")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty());
                let desc_name = child
                    .get("name")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty());
                let lookup_list = desc_title.is_none() && desc_name.is_none();
                let title = match (desc_title, desc_name) {
                    (Some(t), _) => t.to_string(),
                    (None, Some(n)) => n.to_string(),
                    (None, None) => match child.get("path").and_then(|p| p.as_array()) {
                        Some(path) => {
                            let parts: Vec<String> = path
                                .iter()
                                .map(|v| match v {
                                    Jg::Num(n) => format!("{}", *n as i64),
                                    other => format!("{other:?}"),
                                })
                                .collect();
                            format!("{name} [{}]", parts.join(","))
                        }
                        None => name.clone(),
                    },
                };
                forms.push(Form {
                    title,
                    ty,
                    fields,
                    node: child.clone(),
                    hidden: flag(child, "hide") || lookup_list,
                    nonaddable: flag(child, "nonaddable"),
                    removable: flag(child, "removable"),
                    read_only: flag(child, "ro"),
                    nonpublic: flag(child, "nonpublic"),
                    inherit: child
                        .get("inherit")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    generic: child
                        .get("generic")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    typevalue: match child.get("typevalue") {
                        Some(Jg::Num(n)) => Some(*n as i64),
                        _ => None,
                    },
                });
            }
        }
        menus.push(Menu {
            group: item.get("group").and_then(|v| v.as_str()).unwrap_or("").into(),
            name,
            forms,
            nonpublic: flag(item, "nonpublic"),
            owner: item
                .get("owner")
                .and_then(|o| o.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
        });
    }
    menus
}

/// Nilai default per id field. Id duplikat (raw nonpublic +
/// presentasi, satu nilai wire): kemunculan pertama menang — raw
/// sentinel descriptor (mis. combo=4294967295) tidak ditimpa default
/// presentasi, jadi cond presentasi jujur di data mock.
pub fn defaults_map(fields: &[Field]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for f in fields {
        out.entry(f.id.clone())
            .or_insert_with(|| f.spec.default_canonical());
    }
    out
}

/// Nilai per nama field untuk cond/slot/deck. Nama duplikat
/// (MAC Address umum vs status): kemunculan pertama menang —
/// kecuali pasangan group/not bernama sama (Batch 10 Bridge
/// Filters "MAC Protocol": group pengaktif bcc lalu not inversi
/// bd): cond `ip` menguji bool inversi-nya, jadi not menang atas
/// group agar cond tidak membaca bool pengaktif grup.
pub fn name_values_map(
    form: &Form,
    values: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    let mut seen_ty: HashMap<String, String> = HashMap::new();
    for f in &form.fields {
        let key = format!("{}:{}", form.title, f.id);
        let value = values
            .get(&key)
            .cloned()
            .unwrap_or_else(|| f.spec.default_canonical());
        let replace = seen_ty.get(&f.name).map(String::as_str) == Some("group")
            && f.ty == "not";
        if replace || !out.contains_key(&f.name) {
            out.insert(f.name.clone(), value);
            seen_ty.insert(f.name.clone(), f.ty.clone());
        }
    }
    out
}

/// Identitas menu yang unik: grup+nama. Nama saja tidak unik
/// (Batch 12: Settings di Switch/IP/MPLS/Routing) — kunci sesi,
/// runtime, dan preferensi wajib memakai bentuk ini.
pub fn menu_key(menu: &Menu) -> String {
    format!("{}>{}", menu.group, menu.name)
}

/// Nilai nama form turunan digabung field form generik induknya
/// (Batch 12: Routes inherit 'route', slot `type` ada di All
/// Routes generic 'route'). Tanpa gabungan ini cond tab protokol
/// membaca slot tak dikenal dan semua tab tampil. Field form
/// turunan menang atas generik bila namanya sama; form tanpa
/// inherit/generik tidak ditemukan berperilaku seperti biasa.
pub fn name_values_map_with_generic(
    menus: &[Menu],
    form: &Form,
    values: &HashMap<String, String>,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if !form.inherit.is_empty() {
        if let Some(generic) = menus
            .iter()
            .flat_map(|m| m.forms.iter())
            .find(|f| f.generic == form.inherit)
        {
            out = name_values_map(generic, values);
        }
    }
    out.extend(name_values_map(form, values));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cond;
    use crate::engine;
    use smi_winbox_poc::jg::parse_jg;

    /// Cache menu per file descriptor: parse .jg besar di debug
    /// lambat, fixture Batch 7-9 memuat file yang sama berulang.
    fn descriptor_menus(file: &str) -> Option<Vec<Menu>> {
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<HashMap<String, Vec<Menu>>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(menus) = cache.lock().unwrap().get(file) {
            return Some(menus.clone());
        }
        let dir = ["inventaris/jg/7.25.2", "../inventaris/jg/7.25.2"]
            .iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.is_dir())?;
        let text = std::fs::read_to_string(dir.join(file)).ok()?;
        let root = parse_jg(&text).unwrap();
        let mut warnings = Vec::new();
        let menus = menus_from_descriptor(&root, &DeviceCaps::default(), &mut warnings);
        cache.lock().unwrap().insert(file.to_string(), menus.clone());
        Some(menus)
    }

    /// Fixture descriptor nyata; di checkout tanpa descriptor test
    /// melewati diri secara jujur (pola Batch 1/6).
    fn interfaces_all_forms() -> Option<Vec<Form>> {
        let menus = descriptor_menus("roteros.jg")?;
        let menu = menus.iter().find(|m| m.name == "Interfaces")?;
        // 36 form descriptor; caps belum diketahui tidak menyembunyikan
        // satu pun (termasuk pred not-arch MACsec/Profiles).
        assert_eq!(menu.forms.len(), 36, "menu Interfaces 7.25.2 = 36 form");
        Some(menu.forms.clone())
    }

    fn interfaces_forms() -> Option<Vec<Form>> {
        interfaces_all_forms().map(|f| f[..10].to_vec())
    }

    /// Batch 8: form[10:25] persis urutan inventaris/BATCH-PLAN.
    fn interfaces_forms8() -> Option<Vec<Form>> {
        interfaces_all_forms().map(|f| f[10..25].to_vec())
    }

    fn form(idx: usize) -> Option<Form> {
        interfaces_forms().map(|f| f[idx].clone())
    }

    /// Indeks absolut descriptor (10..=24) agar nama test = posisi form.
    fn form8(idx: usize) -> Option<Form> {
        interfaces_all_forms().map(|f| f[idx].clone())
    }

    fn by_id<'a>(f: &'a Form, id: &str) -> &'a Field {
        f.fields
            .iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("{} field id {id} tidak ada", f.title))
    }

    fn by_name<'a>(f: &'a Form, name: &str) -> &'a Field {
        f.fields
            .iter()
            .find(|x| x.name == name)
            .unwrap_or_else(|| panic!("{} field '{name}' tidak ada", f.title))
    }

    fn tabs(f: &Form) -> Vec<String> {
        let nodes = f.node.get("c").and_then(|c| c.as_array()).unwrap_or(&[]);
        cond::split_tabs(nodes).into_iter().map(|(t, _)| t).collect()
    }

    /// Nama contextmenu di pohon form (pembuka sub-form hide).
    fn contextmenus(f: &Form) -> Vec<String> {
        fn walk(node: &Jg, out: &mut Vec<String>) {
            match node {
                Jg::Array(items) => items.iter().for_each(|i| walk(i, out)),
                Jg::Object(pairs) => {
                    if node.get("type").and_then(|t| t.as_str()) == Some("contextmenu") {
                        out.push(
                            node.get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or("")
                                .to_string(),
                        );
                    }
                    pairs.iter().for_each(|(_, v)| walk(v, out));
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        walk(&f.node, &mut out);
        out
    }

    fn node_str<'a>(f: &'a Form, key: &str) -> &'a str {
        f.node.get(key).and_then(|v| v.as_str()).unwrap_or("")
    }

    fn find_node<'a>(node: &'a Jg, ty: &str) -> Option<&'a Jg> {
        match node {
            Jg::Array(items) => items.iter().find_map(|i| find_node(i, ty)),
            Jg::Object(pairs) => {
                if node.get("type").and_then(|t| t.as_str()) == Some(ty) {
                    Some(node)
                } else {
                    pairs.iter().find_map(|(_, v)| find_node(v, ty))
                }
            }
            _ => None,
        }
    }

    fn node_num(f: &Form, key: &str) -> Option<i64> {
        match f.node.get(key) {
            Some(Jg::Num(n)) => Some(*n as i64),
            _ => None,
        }
    }

    /// Parse + visible + flag descriptor satu form fixture.
    #[allow(clippy::too_many_arguments)]
    fn assert_form(
        f: &Form,
        title: &str,
        ty: &str,
        fields: usize,
        hidden: bool,
        nonaddable: bool,
        read_only: bool,
        removable: bool,
    ) {
        assert_eq!(f.title, title);
        assert_eq!(f.ty, ty, "{title}");
        assert_eq!(f.fields.len(), fields, "{title} jumlah field terkumpul");
        assert_eq!(f.hidden, hidden, "{title} hide");
        assert_eq!(f.nonaddable, nonaddable, "{title} nonaddable");
        assert_eq!(f.read_only, read_only, "{title} ro");
        assert_eq!(f.removable, removable, "{title} removable");
        // Pred form: tampil pada caps belum diketahui (tidak hilang diam-diam).
        let mut w = Vec::new();
        assert!(desc::visible(&f.node, &DeviceCaps::default(), &mut w), "{title} visible");
        // Strip tab: hide hanya tampil bila terpilih via contextmenu.
        assert_eq!(f.tab_visible(false), !hidden, "{title} tab");
        assert!(f.tab_visible(true), "{title} tab terpilih");
        assert_eq!(f.can_add(), !nonaddable && !read_only, "{title} gerbang add");
        assert_eq!(
            f.can_remove(),
            removable || (!nonaddable && !read_only),
            "{title} gerbang remove"
        );
        assert_eq!(f.can_edit_rows(), !read_only, "{title} gerbang edit");
    }

    /// Round-trip setiap field: default kanonik valid + tampil->parse
    /// balik identik (secret tersamar divalidasi langsung).
    fn assert_round_trip(f: &Form) {
        for field in &f.fields {
            let canon = field.spec.default_canonical();
            field::validate(&field.spec, &canon).unwrap_or_else(|e| {
                panic!(
                    "{} field '{}' ({}/{}) default '{canon}' tidak valid: {e}",
                    f.title, field.name, field.ty, field.id
                )
            });
            // Batch 30: multi* beranak secret tampil tersamar.
            let masked = field.spec.children.first()
                .map(|c| matches!(c.ty.as_str(), "secret" | "password"))
                .unwrap_or(false);
            if !masked && !matches!(field.spec.ty.as_str(), "secret" | "password") {
                let shown = field::display(&field.spec, &canon);
                let back = field::parse(&field.spec, &shown).unwrap_or_else(|e| {
                    panic!(
                        "{} field '{}' ({}) tampil '{shown}' gagal parse: {e}",
                        f.title, field.name, field.ty
                    )
                });
                assert_eq!(
                    back, canon,
                    "{} field '{}' ({}) round-trip berubah",
                    f.title, field.name, field.ty
                );
            }
        }
    }

    /// CRUD map mock generik: seed, edit, enable/disable, comment,
    /// move, undo; tambah/hapus hanya bila descriptor mengizinkan.
    fn assert_map_crud(f: &Form) {
        assert_eq!(f.ty, "map");
        let defaults = defaults_map(&f.fields);
        // Id duplikat runtuh ke satu nilai wire, bukan dua baris nilai.
        let uniq_ids: std::collections::BTreeSet<&str> =
            f.fields.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(defaults.len(), uniq_ids.len(), "{} defaults per id unik", f.title);
        let mut store = engine::MapStore::seeded(&defaults, 3);
        assert_eq!(store.rows.len(), 3);
        assert!(store.audit[0].contains("mock"), "label mock jujur: {}", store.audit[0]);
        let first = store.rows[0].id;
        // Edit dialog: cancel tidak mengubah, apply menulis. Form
        // 0-field (Loopback/VRF Batch 8) hanya comment/disabled.
        let some_id = f.fields.first().map(|x| x.id.clone());
        let mut dialog = engine::EditDialog::edit(&store.rows[0].clone());
        if let Some(id) = &some_id {
            dialog.draft.insert(id.clone(), "diubah-mock".into());
            assert!(dialog.dirty());
        }
        drop(dialog);
        if let Some(id) = &some_id {
            assert_ne!(store.rows[0].values[id], "diubah-mock");
        }
        let mut dialog = engine::EditDialog::edit(&store.rows[0].clone());
        if let Some(id) = &some_id {
            dialog.draft.insert(id.clone(), "diubah-mock".into());
        }
        dialog.comment = "catatan mock".into();
        dialog.disabled = true;
        dialog.apply(&mut store);
        if let Some(id) = &some_id {
            assert_eq!(store.rows[0].values[id], "diubah-mock");
        }
        assert_eq!(store.rows[0].comment, "catatan mock");
        assert!(store.rows[0].disabled);
        // Enable lagi + move + undo.
        assert!(store.set_disabled(first, false));
        assert!(store.move_down(first));
        assert_eq!(store.rows[1].id, first);
        assert!(store.move_up(first));
        assert_eq!(store.rows[0].id, first);
        if f.can_add() {
            let id = store.add(defaults.clone());
            assert_eq!(store.rows.len(), 4);
            assert!(store.remove(id));
            assert_eq!(store.rows.len(), 3);
            assert!(store.undo(), "undo remove mengembalikan baris");
            assert_eq!(store.rows.len(), 4);
        } else if f.can_remove() {
            // removable tanpa add (LTE): hapus baris seed + undo,
            // tambah tetap tertutup descriptor.
            let victim = store.rows[2].id;
            assert!(store.remove(victim));
            assert_eq!(store.rows.len(), 2);
            assert!(store.undo(), "undo remove mengembalikan baris");
            assert_eq!(store.rows.len(), 3);
        } else {
            // nonaddable/ro: gerbang UI menolak tambah/hapus; engine
            // mock sendiri tidak dipakai untuk melanggar descriptor.
            assert!(!f.can_add() && !f.can_remove(), "{} wajib tertutup tambah/hapus", f.title);
        }
    }

    fn conds(f: &Form, pairs: &[(&str, &str)]) -> HashMap<String, bool> {
        let nv: HashMap<String, String> =
            pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        cond::collect_conds(&f.node, &nv, &DeviceCaps::default())
    }

    /// Menu descriptor nyata dari file .jg tertentu (Batch 9:
    /// 6to4/gre6 ada di ipv6.jg, sisanya roteros.jg).
    fn descriptor_menu(file: &str, name: &str) -> Option<Menu> {
        descriptor_menus(file)?.into_iter().find(|m| m.name == name)
    }

    /// Batch 9: Interfaces form[25:36] persis urutan inventaris.
    fn interfaces_forms9() -> Option<Vec<Form>> {
        interfaces_all_forms().map(|f| f[25..36].to_vec())
    }

    /// Indeks absolut descriptor (25..=35).
    fn form9(idx: usize) -> Option<Form> {
        interfaces_all_forms().map(|f| f[idx].clone())
    }

    /// Seluruh cakupan Batch 9: (label menu, form) 25 form.
    fn batch9_all() -> Option<Vec<(String, Form)>> {
        let mut out: Vec<(String, Form)> = interfaces_forms9()?
            .into_iter()
            .map(|f| ("Interfaces".to_string(), f))
            .collect();
        for (file, menu) in [
            ("ipv6.jg", "6to4"),
            ("ipv6.jg", "gre6"),
            ("roteros.jg", "WireGuard"),
            ("roteros.jg", "Port Mapping"),
            ("roteros.jg", "LTE eSIM"),
        ] {
            let m = descriptor_menu(file, menu)?;
            out.extend(m.forms.into_iter().map(|f| (menu.to_string(), f)));
        }
        Some(out)
    }

    fn menu_form(menu: &str, idx: usize) -> Option<Form> {
        let file = if matches!(menu, "6to4" | "gre6") { "ipv6.jg" } else { "roteros.jg" };
        descriptor_menu(file, menu).map(|m| m.forms[idx].clone())
    }

    /// Doit mock generik: cancel lalu confirm, label belum router nyata.
    fn assert_doit(f: &Form) {
        assert_eq!(f.ty, "doit");
        let mut doit = engine::DoitEngine::default();
        doit.request();
        doit.cancel();
        assert_eq!(doit.state, engine::DoitState::Cancelled);
        doit.request();
        doit.confirm(&f.title);
        match &doit.state {
            engine::DoitState::Done(msg) => {
                assert!(msg.contains("mock"), "{msg}");
                assert!(msg.contains("belum ke router nyata"), "{msg}");
            }
            other => panic!("doit state {other:?}"),
        }
    }

    /// Action mock generik: cancel di tengah, lalu jalan sampai selesai.
    fn assert_action(f: &Form) {
        assert_eq!(f.ty, "action");
        let mut action = engine::ActionEngine::default();
        action.start();
        action.tick(&f.title);
        assert_eq!(action.state, engine::ActionState::Running { progress: 25 });
        action.cancel();
        assert_eq!(action.state, engine::ActionState::Cancelled);
        action.start();
        for _ in 0..4 {
            action.tick(&f.title);
        }
        match &action.state {
            engine::ActionState::Done(msg) => assert!(msg.contains("mock"), "{msg}"),
            other => panic!("action state {other:?}"),
        }
    }

    /// Query mock generik: mulai-stream-berhenti bersih tanpa bocor.
    fn assert_query(f: &Form) {
        assert_eq!(f.ty, "query");
        let columns: Vec<String> = f.fields.iter().map(|x| x.name.clone()).collect();
        let mut query = engine::QueryEngine::new(columns);
        assert_eq!(query.tick(), 0, "belum mulai tidak bocor");
        query.start();
        assert_eq!(query.tick(), 1);
        assert_eq!(query.tick(), 1);
        assert_eq!(query.rows.len(), 2);
        assert_eq!(query.rows[0].len(), f.fields.len());
        assert!(
            query.rows[0].iter().any(|c| c.contains("mock")),
            "sel mock berlabel: {:?}",
            query.rows[0]
        );
        query.stop();
        assert_eq!(query.tick(), 0, "berhenti tidak bocor");
        assert_eq!(query.rows.len(), 2);
    }

    /// Item singleton mock: apply berubah, undo kembali.
    fn assert_item(f: &Form, field_id: &str, value: &str) {
        assert_eq!(f.ty, "item");
        let defaults = defaults_map(&f.fields);
        let mut item = engine::ItemStore::new(defaults.clone());
        let mut changed = defaults.clone();
        changed.insert(field_id.to_string(), value.to_string());
        item.apply(changed);
        assert_eq!(item.committed[field_id], value);
        assert!(item.audit[0].contains("mock"));
        assert!(item.undo());
        assert_eq!(item.committed, defaults);
    }

    #[test]
    fn batch7_agregat_10_form_393_field() {
        let Some(forms) = interfaces_forms() else { return };
        assert_eq!(forms.len(), 10);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 393);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&7));
        assert_eq!(by_ty.get("item"), Some(&1));
        assert_eq!(by_ty.get("doit"), Some(&1));
        assert_eq!(by_ty.get("action"), Some(&1));
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 5);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 3);
    }

    #[test]
    fn batch7_0_interface_map_generic() {
        let Some(f) = form(0) else { return };
        assert_form(&f, "Interface", "map", 35, false, true, false, false);
        assert_eq!(f.generic, "iface");
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Cond nyata: notrunning + nodefname.
        let c = conds(&f, &[("running", "no"), ("Default Name", "ether1")]);
        assert_eq!(c.get("notrunning"), Some(&true));
        assert_eq!(c.get("nodefname"), Some(&true));
        let c = conds(&f, &[("running", "yes"), ("Default Name", "")]);
        assert_eq!(c.get("notrunning"), Some(&false));
        assert_eq!(c.get("nodefname"), Some(&false));
        // Tab descriptor.
        let nodes = f.node.get("c").and_then(|c| c.as_array()).unwrap();
        let tabs: Vec<String> =
            cond::split_tabs(nodes).into_iter().map(|(t, _)| t).collect();
        assert_eq!(tabs, vec!["Umum", "General", "Status", "Traffic"]);
    }

    #[test]
    fn batch7_1_detect_internet_state_map_ro_hide() {
        let Some(f) = form(1) else { return };
        assert_form(&f, "Detect Internet State", "map", 2, true, false, true, false);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // State enm statis 6 pilihan; Interface enm dinamis path [20,0].
        let state = f.fields.iter().find(|x| x.name == "State").unwrap();
        assert_eq!(state.spec.options.len(), 6);
        assert_eq!(field::display(&state.spec, "3"), "wan");
        let iface = f.fields.iter().find(|x| x.name == "Interface").unwrap();
        assert!(iface.spec.options.is_empty(), "enum dinamis dari router");
    }

    #[test]
    fn batch7_2_detect_internet_item() {
        let Some(f) = form(2) else { return };
        assert_form(&f, "Detect Internet", "item", 5, false, false, false, false);
        assert_round_trip(&f);
        // Item singleton mock: apply berubah, undo kembali.
        let defaults = defaults_map(&f.fields);
        let mut item = engine::ItemStore::new(defaults.clone());
        let mut changed = defaults.clone();
        let interval = f.fields.iter().find(|x| x.ty == "interval").unwrap();
        changed.insert(interval.id.clone(), "60".into());
        item.apply(changed);
        assert_eq!(item.committed[&interval.id], "60");
        assert!(item.audit[0].contains("mock"));
        assert!(item.undo());
        assert_eq!(item.committed, defaults);
        // 4 enm dinamis daftar interface-list + 1 interval.
        assert_eq!(f.fields.iter().filter(|x| x.ty == "enm").count(), 4);
    }

    #[test]
    fn batch7_3_interface_lists_map_hide() {
        let Some(f) = form(3) else { return };
        assert_form(&f, "Interface Lists", "map", 3, true, false, false, false);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Include/Exclude multinumber anak enm dinamis.
        for name in ["Include", "Exclude"] {
            let x = f.fields.iter().find(|x| x.name == name).unwrap();
            assert_eq!(x.ty, "multinumber");
            assert_eq!(field::parse(&x.spec, "1,2").unwrap(), "1,2");
        }
    }

    #[test]
    fn batch7_4_interface_list_member_map() {
        let Some(f) = form(4) else { return };
        assert_form(&f, "Interface List", "map", 2, false, false, false, false);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Slot pred dynamic: daftar non-default (slot default bool 0).
        let pred = parse_jg("{type:'slot',slot:'default',pred:{type:'bool',value:0}}").unwrap();
        let nv: HashMap<String, String> =
            [("default".to_string(), "no".to_string())].into_iter().collect();
        assert!(cond::eval_value_pred(&pred, &nv, &DeviceCaps::default(), None));
        let nv: HashMap<String, String> =
            [("default".to_string(), "yes".to_string())].into_iter().collect();
        assert!(!cond::eval_value_pred(&pred, &nv, &DeviceCaps::default(), None));
    }

    #[test]
    fn batch7_5_ethernet_map_inherit() {
        let Some(f) = form(5) else { return };
        assert_form(&f, "Ethernet", "map", 193, false, true, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(1));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Duplikat id raw+presentasi: default sentinel raw menang.
        let defaults = defaults_map(&f.fields);
        assert_eq!(defaults.get("u40a").map(String::as_str), Some("4294967295"));
        assert_eq!(defaults.get("u40b").map(String::as_str), Some("4294967295"));
        // Cond capability: poe/sfp tampil hanya bila mampu (hide:1
        // BUKAN inversi — bukti dyn/stat & newfileman/oldfileman).
        let poe_caps = (524288i64).to_string();
        let c = conds(&f, &[("caps", &poe_caps), ("sfp", "yes"), ("pon", "no")]);
        assert_eq!(c.get("poe"), Some(&true));
        assert_eq!(c.get("sfp"), Some(&true));
        assert_eq!(c.get("pon"), Some(&false));
        let c = conds(&f, &[("caps", "0"), ("sfp", "no")]);
        assert_eq!(c.get("poe"), Some(&false));
        assert_eq!(c.get("sfp"), Some(&false));
        // combo sentinel = Combo Mode sembunyi; nilai sah = tampil.
        let c = conds(&f, &[("combo", "4294967295")]);
        assert_eq!(c.get("combo"), Some(&false));
        let c = conds(&f, &[("combo", "1")]);
        assert_eq!(c.get("combo"), Some(&true));
        // extrastats: board x86 sembunyi, board lain tampil.
        let mut caps = DeviceCaps::default();
        caps.board = "x86".into();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("extrastats"), Some(&false));
        caps.board = "RB5009UG+S+".into();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("extrastats"), Some(&true));
        // qstats syscap 53/42.
        caps.syscaps = [53].into_iter().collect();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("qstats"), Some(&true));
        caps.syscaps = [18].into_iter().collect();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("qstats"), Some(&false));
        // l2mtu adalah cond makero (read-only), bukan hide.
        assert!(cond::collect_makero_conds(&f.node).contains("l2mtu"));
        // Tab PoE/SFP/PON mengikuti cond tab-nya.
        let nodes = f.node.get("c").and_then(|c| c.as_array()).unwrap();
        let c = conds(&f, &[("caps", "0"), ("sfp", "no"), ("pon", "no")]);
        let visible_tabs: Vec<String> = cond::split_tabs_visible(nodes, &c, &Default::default())
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        assert!(!visible_tabs.iter().any(|t| t == "PoE"), "{visible_tabs:?}");
        assert!(!visible_tabs.iter().any(|t| t == "SFP"), "{visible_tabs:?}");
        assert!(!visible_tabs.iter().any(|t| t == "PON"), "{visible_tabs:?}");
        assert!(visible_tabs.iter().any(|t| t == "General"), "{visible_tabs:?}");
    }

    #[test]
    fn batch7_6_pwr_map_hide_nonpublic() {
        let Some(f) = form(6) else { return };
        assert_form(&f, "PWR", "map", 125, true, true, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(63));
        assert!(desc::node_flag(&f.node, "nonpublic"));
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(cond::collect_makero_conds(&f.node).contains("l2mtu"));
        let mut caps = DeviceCaps::default();
        caps.board = "x86".into();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("extrastats"), Some(&false));
    }

    #[test]
    fn batch7_7_power_cycle_doit_hide() {
        let Some(f) = form(7) else { return };
        assert_form(&f, "Power Cycle", "doit", 2, true, false, false, false);
        assert_round_trip(&f);
        // Duration def 5 maks 60 postfix s; id nonpublic.
        let dur = f.fields.iter().find(|x| x.name == "Duration").unwrap();
        assert_eq!(dur.spec.default_canonical(), "5");
        assert_eq!(dur.spec.max, Some(60));
        assert!(field::parse(&dur.spec, "61").is_err());
        assert!(f.fields.iter().find(|x| x.name == "id").unwrap().nonpublic);
        // Doit mock: cancel lalu confirm, label belum router nyata.
        let mut doit = engine::DoitEngine::default();
        doit.request();
        doit.cancel();
        assert_eq!(doit.state, engine::DoitState::Cancelled);
        doit.request();
        doit.confirm(&f.title);
        match &doit.state {
            engine::DoitState::Done(msg) => {
                assert!(msg.contains("mock"), "{msg}");
                assert!(msg.contains("belum ke router nyata"), "{msg}");
            }
            other => panic!("doit state {other:?}"),
        }
    }

    #[test]
    fn batch7_8_cable_test_action_hide() {
        let Some(f) = form(8) else { return };
        assert_form(&f, "Cable Test", "action", 4, true, false, false, false);
        assert!(desc::node_flag(&f.node, "nonpublic"));
        assert_round_trip(&f);
        // Request Interface enm dinamis nonpublic + Status statis +
        // dua multinumber pasangan kabel tanpa nama.
        let req = f.fields.iter().find(|x| x.name == "Interface").unwrap();
        assert!(req.nonpublic);
        let status = f.fields.iter().find(|x| x.name == "Status").unwrap();
        assert_eq!(field::display(&status.spec, "1"), "link ok");
        assert_eq!(f.fields.iter().filter(|x| x.name.is_empty()).count(), 2);
        // Action mock: cancel di tengah, lalu jalan sampai selesai.
        let mut action = engine::ActionEngine::default();
        action.start();
        action.tick(&f.title);
        assert_eq!(action.state, engine::ActionState::Running { progress: 25 });
        action.cancel();
        assert_eq!(action.state, engine::ActionState::Cancelled);
        action.start();
        for _ in 0..4 {
            action.tick(&f.title);
        }
        match &action.state {
            engine::ActionState::Done(msg) => assert!(msg.contains("mock"), "{msg}"),
            other => panic!("action state {other:?}"),
        }
    }

    #[test]
    fn batch7_9_eoip_tunnel_map_opt_secret() {
        let Some(f) = form(9) else { return };
        assert_form(&f, "EoIP Tunnel", "map", 22, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(17));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // opt ber-id: bool pengaktif + field nilai anak terpisah.
        let ipsec_on = f.fields.iter().find(|x| x.id == "b7da").unwrap();
        assert_eq!(ipsec_on.ty, "opt-bool");
        assert_eq!(ipsec_on.name, "IPsec Secret");
        let secret = f.fields.iter().find(|x| x.id == "s7db").unwrap();
        assert_eq!(secret.ty, "secret");
        assert_eq!(field::display(&secret.spec, "rahasia-uji"), "••••••••");
        let keep_on = f.fields.iter().find(|x| x.id == "b7d4").unwrap();
        assert_eq!(keep_on.spec.default_canonical(), "yes", "Keepalive def 1");
        assert!(f.fields.iter().any(|x| x.id == "u7d5" && x.ty == "interval"));
        assert!(f.fields.iter().any(|x| x.id == "u7d9" && x.ty == "number"));
        // Remote Address addr allow 4Dv: IPv4 + hostname sah, IPv6 tidak.
        let remote = f.fields.iter().find(|x| x.name == "Remote Address").unwrap();
        assert_eq!(remote.spec.allow, "4Dv");
        assert!(field::parse(&remote.spec, "192.168.88.2").is_ok());
        assert!(field::parse(&remote.spec, "tunnel.contoh.id").is_ok());
        assert!(field::parse(&remote.spec, "::1").is_err());
        // DSCP enm def 256 = inherit.
        let dscp = f.fields.iter().find(|x| x.name == "DSCP").unwrap();
        assert_eq!(dscp.spec.default_canonical(), "256");
        assert_eq!(field::display(&dscp.spec, "256"), "inherit");
    }

    // ================= Batch 8: Interfaces II form[10:25] =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    #[test]
    fn batch8_agregat_15_form_168_field() {
        let Some(forms) = interfaces_forms8() else { return };
        assert_eq!(forms.len(), 15);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 168);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "IP Tunnel", "GRE Tunnel", "VLAN", "VXLAN", "VTEP", "FDB", "VRRP",
                "VETH", "MACsec", "Profiles", "MACVLAN", "Bonding", "Monitor Slaves",
                "Loopback", "VRF",
            ]
        );
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&14));
        assert_eq!(by_ty.get("query"), Some(&1));
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 5);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 3);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.inherit == "iface").count(), 11);
    }

    #[test]
    fn batch8_10_ip_tunnel_map() {
        let Some(f) = form8(10) else { return };
        assert_form(&f, "IP Tunnel", "map", 13, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(21));
        assert_eq!(node_str(&f, "prefix"), "ipip-tunnel");
        assert_eq!(tabs(&f), vec!["General"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // MTU def 0 sentinel opt (min 64) = belum diset; Actual MTU ro.
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "");
        assert!(by_name(&f, "Actual MTU").read_only);
        assert_eq!(by_id(&f, "u3e9").name, "Local Address");
        // Remote addr allow 4Dv req: IPv4/hostname sah, IPv6/prefix tidak.
        let remote = by_name(&f, "Remote Address");
        assert_eq!(remote.spec.allow, "4Dv");
        assert!(field::parse(&remote.spec, "192.168.88.2").is_ok());
        assert!(field::parse(&remote.spec, "tunnel.contoh.id").is_ok());
        assert!(field::parse(&remote.spec, "::1").is_err());
        assert!(field::parse(&remote.spec, "192.168.88.2/24").is_err());
        // opt ber-id IPsec Secret + Keepalive (pola EoIP Batch 7).
        assert_eq!(by_id(&f, "b7da").ty, "opt-bool");
        assert_eq!(by_id(&f, "s7db").ty, "secret");
        assert_eq!(by_id(&f, "b7d4").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "u7d5").spec.default_canonical(), "10");
        assert_eq!(by_id(&f, "u7d9").ty, "number");
        let dscp = by_name(&f, "DSCP");
        assert_eq!(field::display(&dscp.spec, "256"), "inherit");
        let df = by_name(&f, "Dont Fragment");
        assert_eq!(df.spec.options.len(), 2);
        assert_eq!(field::display(&df.spec, "1"), "inherit");
        assert_eq!(by_name(&f, "Clamp TCP MSS").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "Allow Fast Path").spec.default_canonical(), "yes");
    }

    #[test]
    fn batch8_11_gre_tunnel_map() {
        let Some(f) = form8(11) else { return };
        assert_form(&f, "GRE Tunnel", "map", 13, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(55));
        assert_eq!(node_str(&f, "prefix"), "gre-tunnel");
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Id lokal/remote/keepalive beda dari IP Tunnel walau bentuk sama.
        assert_eq!(by_id(&f, "u7d1").name, "Local Address");
        assert_eq!(by_id(&f, "m7e5").name, "Remote Address");
        assert_eq!(by_id(&f, "b7d3").name, "Keepalive");
        assert_eq!(by_id(&f, "b7d3").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "u7d4").ty, "interval");
        assert_eq!(by_id(&f, "u7d5").name, "DSCP");
        assert_eq!(by_id(&f, "s7db").ty, "secret");
        let remote = by_name(&f, "Remote Address");
        assert_eq!(remote.spec.allow, "4Dv");
        assert!(field::parse(&remote.spec, "::1").is_err());
    }

    #[test]
    fn batch8_12_vlan_map_prestera() {
        let Some(f) = form8(12) else { return };
        assert_form(&f, "VLAN", "map", 17, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(30));
        assert_eq!(node_str(&f, "treeon"), "Interface");
        assert_eq!(tabs(&f), vec!["General", "Loop Protect"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        let vlan_id = by_name(&f, "VLAN ID");
        assert_eq!(vlan_id.spec.default_canonical(), "1");
        assert_eq!(vlan_id.spec.min, Some(1));
        assert_eq!(vlan_id.spec.max, Some(4094));
        assert!(field::parse(&vlan_id.spec, "4094").is_ok());
        assert!(field::parse(&vlan_id.spec, "4095").is_err());
        assert!(field::parse(&vlan_id.spec, "0").is_err());
        // Interface enm dinamis (pred slot caps bitmap 512 di values).
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        // Forced MAC opt ber-id + anak macaddr; MAC utama ro.
        assert_eq!(by_id(&f, "b7d8").ty, "opt-bool");
        assert_eq!(by_id(&f, "r7d7").ty, "macaddr");
        assert!(by_name(&f, "MAC Address").read_only);
        assert_eq!(field::display(&by_name(&f, "ARP").spec, "1"), "enabled");
        // Cond prestera = syscap 53: L3 Hw Offloading hanya di board itu.
        let mut caps = DeviceCaps::default();
        caps.syscaps = [53].into_iter().collect();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("prestera"), Some(&true));
        caps.syscaps = [18].into_iter().collect();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("prestera"), Some(&false));
        // Caps belum diketahui: tampil, tidak hilang diam-diam.
        let c = cond::collect_conds(&f.node, &HashMap::new(), &DeviceCaps::default());
        assert_eq!(c.get("prestera"), Some(&true));
        // Status loop-protect enm ro berlabel kosong untuk wire 0.
        let status = by_name(&f, "Status");
        assert!(status.read_only);
        assert_eq!(status.spec.default_canonical(), "0");
        assert_eq!(field::display(&status.spec, "0"), "");
        assert_eq!(field::parse(&status.spec, "").unwrap(), "0");
        assert_eq!(by_name(&f, "Hw. Offloaded").spec.hint, "H");
    }

    #[test]
    fn batch8_13_vxlan_map_union_bridge() {
        let Some(f) = form8(13) else { return };
        assert_form(&f, "VXLAN", "map", 32, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(66));
        assert_eq!(tabs(&f), vec!["General", "Loop Protect"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Sub-form hide dibuka contextmenu VXLAN.
        assert_eq!(contextmenus(&f), vec!["VTEP", "FDB"]);
        let vni = by_name(&f, "VNI");
        assert_eq!(vni.spec.max, Some(16777216));
        assert!(field::parse(&vni.spec, "16777216").is_ok());
        assert!(field::parse(&vni.spec, "16777217").is_err());
        // Group opt ber-id + union ipaddr/ip6addr: ketiganya terkumpul.
        assert_eq!(by_id(&f, "b5").ty, "opt-bool");
        assert_eq!(by_id(&f, "u2").ty, "ipaddr");
        assert_eq!(by_id(&f, "a7").ty, "ip6addr");
        assert_eq!(by_id(&f, "b6").name, "Interface");
        assert!(by_id(&f, "u3").spec.options.is_empty(), "enm dinamis");
        assert_eq!(by_name(&f, "Port").spec.default_canonical(), "4789");
        // Local Address opt + addr allow 46: v4/v6 sah, hostname/prefix tidak.
        let local = by_id(&f, "m9");
        assert_eq!(local.spec.allow, "46");
        assert!(field::parse(&local.spec, "192.168.88.2").is_ok());
        assert!(field::parse(&local.spec, "2001:db8::2").is_ok());
        assert!(field::parse(&local.spec, "host.contoh.id").is_err());
        assert!(field::parse(&local.spec, "192.168.88.2/24").is_err());
        assert_eq!(field::display(&by_name(&f, "Don't Fragment").spec, "2"), "auto");
        // TTL number berlabel khusus 0=auto.
        let ttl = by_name(&f, "TTL");
        assert_eq!(ttl.spec.default_canonical(), "0");
        assert_eq!(field::display(&ttl.spec, "0"), "auto");
        assert_eq!(field::parse(&ttl.spec, "auto").unwrap(), "0");
        assert!(field::parse(&ttl.spec, "256").is_err());
        let ver = by_name(&f, "VTEPS IP version");
        assert_eq!(ver.spec.default_canonical(), "1");
        assert_eq!(field::display(&ver.spec, "2"), "IPv6");
        assert!(by_name(&f, "VTEP VRF").spec.options.is_empty(), "dinamis path VRF");
        // Cond bridge mengikuti bool opt Bridge; PVID tampil bersyarat.
        let c = conds(&f, &[("Bridge", "yes")]);
        assert_eq!(c.get("bridge"), Some(&true));
        let c = conds(&f, &[("Bridge", "no")]);
        assert_eq!(c.get("bridge"), Some(&false));
        assert_eq!(by_name(&f, "Bridge PVID").spec.max, Some(4094));
        assert_eq!(by_id(&f, "b15").name, "Bridge");
        assert!(by_id(&f, "u11").spec.options.is_empty(), "bridge dinamis type 12");
        assert_eq!(by_name(&f, "Learning").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "HW").spec.default_canonical(), "yes");
    }

    #[test]
    fn batch8_14_vtep_map_hide() {
        let Some(f) = form8(14) else { return };
        assert_form(&f, "VTEP", "map", 4, true, false, false, false);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Union Remote Ip tanpa ro: anak v4/v6 bisa diedit.
        assert_eq!(by_id(&f, "u2").ty, "ipaddr");
        assert_eq!(by_id(&f, "a4").ty, "ip6addr");
        assert!(!by_id(&f, "u2").read_only);
        assert!(!by_id(&f, "a4").read_only);
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis");
        // Node comment/enable descriptor ada di pohon form.
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch8_15_fdb_map_hide_union_ro() {
        let Some(f) = form8(15) else { return };
        assert_form(&f, "FDB", "map", 4, true, true, false, false);
        assert_eq!(node_num(&f, "autorefresh"), Some(5000));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Union Remote Ip ro:1 merambat ke anak (perbaikan generik).
        assert!(by_id(&f, "u1").read_only, "ipaddr anak union ro");
        assert!(by_id(&f, "a2").read_only, "ip6addr anak union ro");
        assert!(by_name(&f, "MAC Address").read_only);
        assert!(by_name(&f, "Interface").read_only);
        assert!(f.fields.iter().all(|x| x.read_only), "semua field FDB ro");
    }

    #[test]
    fn batch8_16_vrrp_map_pair_cond() {
        let Some(f) = form8(16) else { return };
        assert_form(&f, "VRRP", "map", 22, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(3));
        assert_eq!(tabs(&f), vec!["General", "VRRP", "Conn. Tracking", "Scripts"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(by_name(&f, "MTU").read_only);
        assert!(by_name(&f, "MAC Address").read_only);
        assert_eq!(by_name(&f, "VRID").spec.max, Some(255));
        let prio = by_name(&f, "Priority");
        assert_eq!(prio.spec.default_canonical(), "100");
        assert!(field::parse(&prio.spec, "255").is_err());
        // Group Authority values pair dynamic+static (perbaikan generik):
        // pilihan statis none/self terbaca, bukan hilang.
        let ga = by_name(&f, "Group Authority");
        assert_eq!(
            ga.spec.options,
            vec![
                ("0".to_string(), "none".to_string()),
                ("4294967295".to_string(), "self".to_string()),
            ]
        );
        assert_eq!(field::display(&ga.spec, "4294967295"), "self");
        assert_eq!(field::parse(&ga.spec, "self").unwrap(), "4294967295");
        assert_eq!(field::parse(&ga.spec, "none").unwrap(), "0");
        // Interval fixedpoint def 100 skala 100 postfix s = 1.00s.
        let interval = by_name(&f, "Interval");
        assert_eq!(interval.ty, "fixedpoint");
        assert_eq!(interval.spec.default_canonical(), "100");
        assert_eq!(interval.spec.postfix, "s");
        assert_eq!(field::display(&interval.spec, "100"), "1.00");
        assert_eq!(field::parse(&interval.spec, "0.25").unwrap(), "25");
        // Cond v3 mengikuti Version; conntrack mengikuti bool sync.
        let c = conds(&f, &[("Version", "3"), ("Sync. Connection Tracking", "yes")]);
        assert_eq!(c.get("v3"), Some(&true));
        assert_eq!(c.get("conntrack"), Some(&true));
        let c = conds(&f, &[("Version", "2"), ("Sync. Connection Tracking", "no")]);
        assert_eq!(c.get("v3"), Some(&false));
        assert_eq!(c.get("conntrack"), Some(&false));
        assert_eq!(field::display(&by_name(&f, "Version").spec, "3"), "3");
        assert_eq!(field::display(&by_name(&f, "V3 Protocol").spec, "1"), "IPv4");
        assert_eq!(
            field::display(&by_name(&f, "Authentication").spec, "2"),
            "ah"
        );
        let pw = by_name(&f, "Password");
        assert_eq!(pw.ty, "secret");
        assert_eq!(field::display(&pw.spec, "rahasia-uji"), "••••••••");
        assert_eq!(by_name(&f, "On Master").ty, "script");
        assert_eq!(by_name(&f, "On Backup").ty, "script");
        // numflag status tanpa nama: master/backup/failure + huruf.
        let flag = by_id(&f, "ua");
        assert_eq!(flag.ty, "numflag");
        assert_eq!(field::display(&flag.spec, "1"), "master (M)");
        assert_eq!(
            field::parse(&flag.spec, "B")
                .unwrap_or_else(|e| panic!("{e} options={:?}", flag.spec.options)),
            "2"
        );
        assert_eq!(field::parse(&flag.spec, "failure").unwrap(), "3");
    }

    #[test]
    fn batch8_17_veth_map_syscap_addr_prefix() {
        let Some(f) = form8(17) else { return };
        assert_form(&f, "VETH", "map", 7, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(71));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Pred syscap 2: tampil hanya bila capability itu ada.
        let mut w = Vec::new();
        let mut caps = DeviceCaps::default();
        caps.syscaps = [2].into_iter().collect();
        assert!(desc::visible(&f.node, &caps, &mut w));
        caps.syscaps = [18].into_iter().collect();
        assert!(!desc::visible(&f.node, &caps, &mut w));
        assert!(desc::visible(&f.node, &DeviceCaps::default(), &mut w));
        // Address multi anak addr allow 46/: prefix v4+v6 sah.
        let addr = by_name(&f, "Address");
        assert_eq!(addr.ty, "multi");
        assert_eq!(
            field::parse(&addr.spec, "192.168.88.2/24,2001:db8::2/64").unwrap(),
            "192.168.88.2/24,2001:db8::2/64"
        );
        assert!(field::parse(&addr.spec, "192.168.88.2/33").is_err());
        assert!(field::parse(&addr.spec, "2001:db8::2/129").is_err());
        assert!(field::parse(&addr.spec, "host.contoh.id").is_err());
        // Gateway allow 4 saja; IPv6 Gateway allow 6 saja + default ::1.
        let gw = by_name(&f, "Gateway");
        assert_eq!(gw.spec.allow, "4");
        assert!(field::parse(&gw.spec, "192.168.88.1").is_ok());
        assert!(field::parse(&gw.spec, "::1").is_err());
        let gw6 = by_name(&f, "IPv6 Gateway");
        assert_eq!(gw6.spec.allow, "6");
        assert_eq!(gw6.spec.default_canonical(), "::1");
        assert!(field::parse(&gw6.spec, "192.168.88.1").is_err());
        // DHCP Address ro allow 46/ prefix sah.
        let dhcp = by_name(&f, "DHCP Address");
        assert!(dhcp.read_only);
        assert_eq!(dhcp.spec.allow, "46/");
        assert!(field::parse(&dhcp.spec, "192.168.88.10/24").is_ok());
    }

    #[test]
    fn batch8_18_macsec_map_not_arch() {
        let Some(f) = form8(18) else { return };
        assert_form(&f, "MACsec", "map", 9, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(65));
        assert_eq!(contextmenus(&f), vec!["Profiles"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Pred not-arch-smips.
        let mut w = Vec::new();
        let mut caps = DeviceCaps::default();
        caps.arch = "smips".into();
        assert!(!desc::visible(&f.node, &caps, &mut w));
        caps.arch = "arm64".into();
        assert!(desc::visible(&f.node, &caps, &mut w));
        assert!(desc::visible(&f.node, &DeviceCaps::default(), &mut w));
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "1468");
        assert!(by_name(&f, "MAC Address").read_only);
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis type 1");
        assert!(by_name(&f, "Profile").spec.options.is_empty(), "dinamis MKA profile");
        assert_eq!(by_name(&f, "Hardware Offload").spec.default_canonical(), "yes");
        // CAK/CKN raw hex.
        for name in ["CAK", "CKN"] {
            let raw = by_name(&f, name);
            assert_eq!(raw.ty, "raw");
            assert_eq!(field::parse(&raw.spec, "de ad:be-ef").unwrap(), "DEADBEEF");
            assert!(field::parse(&raw.spec, "bukan-hex").is_err());
        }
        assert!(by_name(&f, "Status").read_only);
    }

    #[test]
    fn batch8_19_profiles_map_hide_not_arch() {
        let Some(f) = form8(19) else { return };
        assert_form(&f, "Profiles", "map", 2, true, false, false, false);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_round_trip(&f);
        assert_map_crud(&f);
        let mut w = Vec::new();
        let mut caps = DeviceCaps::default();
        caps.arch = "smips".into();
        assert!(!desc::visible(&f.node, &caps, &mut w));
        caps.arch = "arm64".into();
        assert!(desc::visible(&f.node, &caps, &mut w));
        assert_eq!(by_id(&f, "sfe0010").name, "Name");
        let prio = by_name(&f, "Server Priority");
        assert_eq!(prio.spec.max, Some(255));
        assert!(field::parse(&prio.spec, "255").is_ok());
        assert!(field::parse(&prio.spec, "256").is_err());
        assert!(find_node(&f.node, "preset").is_some());
    }

    #[test]
    fn batch8_20_macvlan_map() {
        let Some(f) = form8(20) else { return };
        assert_form(&f, "MACVLAN", "map", 5, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(75));
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Mode enm statis berkunci lompat 1=private, 4=bridge.
        let mode = by_name(&f, "Mode");
        assert_eq!(mode.spec.default_canonical(), "1");
        assert_eq!(field::display(&mode.spec, "1"), "private");
        assert_eq!(field::parse(&mode.spec, "bridge").unwrap(), "4");
        assert!(field::parse(&mode.spec, "2").is_err());
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis caps 2");
        // Pred slot caps bitmap 2 pada values Interface.
        let pred = parse_jg(
            "{type:'slot',slot:'caps',pred:{type:'bitmap',mask:2,value:2}}",
        )
        .unwrap();
        let nv: HashMap<String, String> =
            [("caps".to_string(), "2".to_string())].into_iter().collect();
        assert!(cond::eval_value_pred(&pred, &nv, &DeviceCaps::default(), None));
        let nv: HashMap<String, String> =
            [("caps".to_string(), "512".to_string())].into_iter().collect();
        assert!(!cond::eval_value_pred(&pred, &nv, &DeviceCaps::default(), None));
    }

    #[test]
    fn batch8_21_bonding_map_deck_backuplink() {
        let Some(f) = form8(21) else { return };
        assert_form(&f, "Bonding", "map", 30, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(40));
        assert_eq!(tabs(&f), vec!["General", "Bonding", "Status"]);
        assert_eq!(contextmenus(&f), vec!["Monitor Slaves"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // Slaves multinumber min 1 elemen.
        let slaves = by_name(&f, "Slaves");
        assert_eq!(field::parse(&slaves.spec, "1,2").unwrap(), "1,2");
        assert!(field::parse(&slaves.spec, "").is_err());
        // Mode editable (u7d2) vs Mode status ro (u1 sentinel def).
        let mode = by_id(&f, "u7d2");
        assert_eq!(mode.spec.options.len(), 7);
        assert_eq!(field::display(&mode.spec, "4"), "802.3ad");
        let status_mode = by_id(&f, "u1");
        assert!(status_mode.read_only);
        assert_eq!(status_mode.spec.default_canonical(), "", "sentinel belum diset");
        // Nama duplikat: kemunculan pertama menang untuk cond/deck.
        let mut values = HashMap::new();
        values.insert("Bonding:u7d2".to_string(), "1".to_string());
        values.insert("Bonding:u1".to_string(), "4".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("Mode").map(String::as_str), Some("1"));
        // Cond backuplink: Primary hanya mode 1/5/6.
        for (mode_v, want) in [("0", false), ("1", true), ("4", false), ("5", true), ("6", true)] {
            let c = conds(&f, &[("Mode", mode_v)]);
            assert_eq!(c.get("backuplink"), Some(&want), "Mode {mode_v}");
        }
        // Primary defenum none + dinamis.
        let primary = by_name(&f, "Primary");
        assert_eq!(primary.spec.default_canonical(), "0");
        assert_eq!(field::display(&primary.spec, "0"), "none");
        assert_eq!(field::parse(&primary.spec, "none").unwrap(), "0");
        assert_eq!(
            field::display(&by_name(&f, "Link Monitoring").spec, "2"),
            "mii"
        );
        // Deck selon Link Monitoring: 1=ARP pane, 2=MII pane.
        let deck = find_node(&f.node, "deck").expect("deck Bonding");
        let nv: HashMap<String, String> =
            [("Link Monitoring".to_string(), "1".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), 0);
        let nv: HashMap<String, String> =
            [("Link Monitoring".to_string(), "2".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), 1);
        let nv: HashMap<String, String> =
            [("Link Monitoring".to_string(), "0".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 1), 1, "manual fallback");
        // Field deck tetap terkumpul sebagai field form.
        assert_eq!(by_name(&f, "ARP Interval").spec.default_canonical(), "100");
        assert_eq!(
            field::parse(&by_name(&f, "ARP IP Targets").spec, "192.168.88.1,192.168.88.2")
                .unwrap(),
            "192.168.88.1,192.168.88.2"
        );
        assert_eq!(by_name(&f, "MII Interval").spec.postfix, "ms");
        // opt Forced MAC + LACP System Id; status ro semua.
        assert_eq!(by_id(&f, "b7de").ty, "opt-bool");
        assert_eq!(by_id(&f, "r7dd").ty, "macaddr");
        assert_eq!(by_id(&f, "b7e3").ty, "opt-bool");
        assert_eq!(by_id(&f, "r7e0").ty, "macaddr");
        assert_eq!(by_id(&f, "u7e4").spec.default_canonical(), "65535");
        for id in ["U2", "U3", "r4", "u5", "rc8"] {
            assert!(by_id(&f, id).read_only, "status {id} ro");
        }
    }

    #[test]
    fn batch8_22_monitor_slaves_query() {
        let Some(f) = form8(22) else { return };
        assert_form(&f, "Monitor Slaves", "query", 10, false, false, false, false);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "startcmd"), Some(16646159));
        assert_eq!(node_num(&f, "getallcmd"), Some(16646160));
        assert_eq!(node_num(&f, "cancelcmd"), Some(16646161));
        assert_round_trip(&f);
        // Request Bonding Interface enm dinamis pred type 40 (bonding).
        let req = by_name(&f, "Bonding Interface");
        assert_eq!(req.id, "ufe0001");
        assert!(req.spec.options.is_empty(), "dinamis dari router");
        assert!(by_name(&f, "Port").spec.options.is_empty(), "dinamis");
        assert_eq!(by_name(&f, "Active").spec.hint, "A");
        assert_eq!(by_name(&f, "Partner").spec.hint, "P");
        // Query mock: mulai-stream-berhenti bersih tanpa bocor, label mock.
        let columns: Vec<String> = f.fields.iter().map(|x| x.name.clone()).collect();
        let mut query = engine::QueryEngine::new(columns);
        assert_eq!(query.tick(), 0, "belum mulai tidak bocor");
        query.start();
        assert_eq!(query.tick(), 1);
        assert_eq!(query.tick(), 1);
        assert_eq!(query.rows.len(), 2);
        assert_eq!(query.rows[0].len(), 10);
        assert!(
            query.rows[0].iter().any(|c| c.contains("mock")),
            "sel mock berlabel: {:?}",
            query.rows[0]
        );
        query.stop();
        assert_eq!(query.tick(), 0, "berhenti tidak bocor");
        assert_eq!(query.rows.len(), 2);
    }

    #[test]
    fn batch8_23_loopback_map_nol_field() {
        let Some(f) = form8(23) else { return };
        assert_form(&f, "Loopback", "map", 0, true, true, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(76));
        assert!(desc::node_flag(&f.node, "nonpublic"));
        assert!(defaults_map(&f.fields).is_empty());
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(!f.can_add() && !f.can_remove());
        assert!(f.can_edit_rows(), "form tidak ro, hanya nonaddable");
    }

    #[test]
    fn batch8_24_vrf_map_nol_field_ro() {
        let Some(f) = form8(24) else { return };
        assert_form(&f, "VRF", "map", 0, true, true, true, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(77));
        assert!(desc::node_flag(&f.node, "nonpublic"));
        assert!(defaults_map(&f.fields).is_empty());
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(!f.can_add() && !f.can_remove());
        assert!(!f.can_edit_rows(), "form ro: edit tertutup");
    }

    // ================= Batch 9: Interfaces III =================
    // Interfaces form[25:36] + 6to4/gre6/WireGuard/Port Mapping/
    // LTE eSIM, fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat di test ini.

    #[test]
    fn batch9_agregat_25_form_247_field() {
        let Some(all) = batch9_all() else { return };
        assert_eq!(all.len(), 25);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 247);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "LTE", "LTE Firmware Upgrade", "LTE Cell Monitor", "LTE APNs",
                "LTE Scanner", "LTE Bands", "NR Bands", "LTE Network Modes",
                "Modem", "Antenna Scan", "PWR Configure", "6to4 Tunnel",
                "IPIPv6 Tunnel", "EoIPv6 Tunnel", "GRE6 Tunnel", "WireGuard",
                "WG Export", "WG Import", "Peers", "Port Mapping", "LTE eSIM",
                "Set Nickname", "Refresh Profile List", "Provision", "eSIM ID",
            ]
        );
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, f) in &all {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&13));
        assert_eq!(by_ty.get("item"), Some(&1));
        assert_eq!(by_ty.get("doit"), Some(&5));
        assert_eq!(by_ty.get("query"), Some(&2));
        assert_eq!(by_ty.get("action"), Some(&4));
        assert_eq!(all.iter().filter(|(_, f)| f.hidden).count(), 11);
        assert_eq!(all.iter().filter(|(_, f)| f.nonpublic).count(), 10);
        assert_eq!(all.iter().filter(|(_, f)| f.nonaddable).count(), 2);
        assert_eq!(all.iter().filter(|(_, f)| f.removable).count(), 1);
        assert_eq!(all.iter().filter(|(_, f)| f.read_only).count(), 1);
        assert_eq!(all.iter().filter(|(_, f)| f.inherit == "iface").count(), 6);
        // Menu pendamping: title-only tampil, nonpublic tersembunyi
        // dari pohon tapi tetap di model untuk contextmenu/owner.
        let six = descriptor_menu("ipv6.jg", "6to4").unwrap();
        assert_eq!(six.forms.len(), 3);
        assert!(!six.nonpublic && six.tree_visible(false));
        let gre6 = descriptor_menu("ipv6.jg", "gre6").unwrap();
        assert_eq!(gre6.forms.len(), 1);
        let portmap = descriptor_menu("roteros.jg", "Port Mapping").unwrap();
        assert!(portmap.nonpublic);
        assert_eq!(portmap.owner, "Quick Set");
        assert!(!portmap.tree_visible(false));
        assert!(portmap.tree_visible(true));
        let esim = descriptor_menu("roteros.jg", "LTE eSIM").unwrap();
        assert!(esim.nonpublic);
        assert!(!esim.tree_visible(false));
        assert!(esim.tree_visible(true));
        let wg = descriptor_menu("roteros.jg", "WireGuard").unwrap();
        assert!(!wg.nonpublic && wg.tree_visible(false));
    }

    #[test]
    fn batch9_25_lte_map_nonaddable_removable() {
        let Some(f) = form9(25) else { return };
        assert_form(&f, "LTE", "map", 76, false, true, false, true);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(58));
        assert_eq!(tabs(&f), vec!["Umum", "General", "Status", "Cellular", "Capabilities"]);
        assert_eq!(
            contextmenus(&f),
            vec!["Scan...", "Cell Monitor...", "Upgrade Firmware", "LTE APNs", "eSIM"]
        );
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(!f.can_add() && f.can_remove(), "LTE: hapus boleh, tambah tidak");
        // MTU number def 1500 min 64 + label khusus 0=auto.
        let mtu = by_name(&f, "MTU");
        assert_eq!(mtu.spec.default_canonical(), "1500");
        assert_eq!(field::display(&mtu.spec, "0"), "auto");
        assert_eq!(field::parse(&mtu.spec, "auto").unwrap(), "0");
        assert!(field::parse(&mtu.spec, "63").is_err());
        // Capability bool nonpublic penentu cond field General.
        for id in ["b407", "b3f8", "b40e", "b408"] {
            assert!(by_id(&f, id).nonpublic, "{id} nonpublic");
        }
        // Network Mode set dinamis path LTE Network Modes; bands
        // multinumber; APN Profile multinumber.
        let mode = by_name(&f, "Network Mode");
        assert_eq!(mode.ty, "set");
        assert!(mode.spec.options.is_empty(), "set dinamis dari router");
        assert_eq!(field::parse(&by_id(&f, "U40c").spec, "1,3,7").unwrap(), "1,3,7");
        assert_eq!(field::parse(&by_id(&f, "U405").spec, "0,1").unwrap(), "0,1");
        // PIN secret opt tersamar; Modem Init opt ber-id + string anak.
        let pin = by_name(&f, "PIN");
        assert_eq!(pin.ty, "secret");
        assert_eq!(field::display(&pin.spec, "1234"), "••••••••");
        assert_eq!(by_id(&f, "b40d").ty, "opt-bool");
        assert_eq!(by_id(&f, "s3ef").ty, "string");
        assert_eq!(by_name(&f, "Allow Roaming").spec.default_canonical(), "yes");
        // Status ro; duplikat id raw+presentasi satu nilai wire.
        assert!(by_name(&f, "Manufacturer").read_only);
        assert!(by_name(&f, "IMEI").read_only);
        let defaults = defaults_map(&f.fields);
        assert_eq!(defaults.get("u8").map(String::as_str), Some("4294967295"));
        let func = f.fields.iter().find(|x| x.name == "Functionality").unwrap();
        assert_eq!(func.spec.options.len(), 5);
        assert_eq!(field::display(&func.spec, "1"), "full");
        assert_eq!(defaults.get("u1c").map(String::as_str), Some("2147483648"));
        let sinr = f.fields.iter().find(|x| x.name == "SINR").unwrap();
        assert_eq!(sinr.ty, "numbar");
        assert_eq!(sinr.spec.postfix, "dB");
        assert_eq!(by_name(&f, "RSSI").spec.offset, 95);
        assert_eq!(by_name(&f, "RSRQ").spec.scale, 10);
        assert_eq!(by_name(&f, "CA Band").ty, "multistring");
        assert!(by_name(&f, "eSIM Detected").read_only);
        // Cond capability/status: nilai kosong/sentinel = sembunyi.
        let c = conds(&f, &[("Manufacturer", ""), ("netmode", "no"), ("sinr", "2147483648")]);
        assert_eq!(c.get("manuf"), Some(&false));
        assert_eq!(c.get("netmode"), Some(&false));
        assert_eq!(c.get("sinr"), Some(&false));
        let c = conds(&f, &[("Manufacturer", "MikroTik"), ("netmode", "yes"), ("sinr", "12")]);
        assert_eq!(c.get("manuf"), Some(&true));
        assert_eq!(c.get("netmode"), Some(&true));
        assert_eq!(c.get("sinr"), Some(&true));
        // Cond roaming ganda beda pred digabung ATAU.
        let c = conds(&f, &[("Roaming", "no"), ("Roaming Barring", "yes")]);
        assert_eq!(c.get("roaming"), Some(&true));
        let c = conds(&f, &[("Roaming", "yes"), ("Roaming Barring", "no")]);
        assert_eq!(c.get("roaming"), Some(&true));
        let c = conds(&f, &[("Roaming", "no"), ("Roaming Barring", "no")]);
        assert_eq!(c.get("roaming"), Some(&false));
    }

    #[test]
    fn batch9_26_lte_firmware_upgrade_action_hide() {
        let Some(f) = form9(26) else { return };
        assert_form(&f, "LTE Firmware Upgrade", "action", 6, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "startcmd"), Some(1003));
        assert_eq!(node_num(&f, "pollcmd"), Some(1002));
        assert_eq!(node_num(&f, "cancelcmd"), Some(1021));
        assert_round_trip(&f);
        assert_action(&f);
        // Request Interface enm dinamis pred type 58 (LTE) nonpublic.
        let req = by_name(&f, "Interface");
        assert!(req.nonpublic);
        assert!(req.spec.options.is_empty(), "dinamis dari router");
        assert_eq!(by_name(&f, "Upgrade").ty, "bool");
        // Cond upgr/nupgr berlawanan mengikuti bool Upgrade.
        let c = conds(&f, &[("Upgrade", "yes")]);
        assert_eq!(c.get("upgr"), Some(&true));
        assert_eq!(c.get("nupgr"), Some(&false));
        let c = conds(&f, &[("Upgrade", "no")]);
        assert_eq!(c.get("upgr"), Some(&false));
        assert_eq!(c.get("nupgr"), Some(&true));
    }

    #[test]
    fn batch9_27_lte_cell_monitor_query() {
        let Some(f) = form9(27) else { return };
        assert_form(&f, "LTE Cell Monitor", "query", 12, false, false, false, false);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "startcmd"), Some(6));
        assert_eq!(node_num(&f, "getallcmd"), Some(5));
        assert_eq!(node_num(&f, "cancelcmd"), Some(7));
        assert_round_trip(&f);
        assert_query(&f);
        // Request Interface dinamis + Max Age interval def 10.
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert_eq!(by_name(&f, "Max Age").spec.default_canonical(), "10");
        // Kolom sinyal integer/fixedpoint berskala + postfix.
        let rsrq = by_name(&f, "RSRQ");
        assert_eq!(rsrq.ty, "fixedpoint");
        assert_eq!(rsrq.spec.scale, 10);
        assert_eq!(field::display(&rsrq.spec, "-95"), "-9.5");
        assert_eq!(field::parse(&rsrq.spec, "-9.5").unwrap(), "-95");
        assert_eq!(by_name(&f, "RSRP").ty, "integer");
        assert_eq!(field::parse(&by_name(&f, "RSRP").spec, "-85").unwrap(), "-85");
        assert_eq!(by_name(&f, "Age").spec.postfix, "s");
    }

    #[test]
    fn batch9_28_lte_apns_map_hide() {
        let Some(f) = form9(28) else { return };
        assert_form(&f, "LTE APNs", "map", 15, true, false, false, false);
        assert_eq!(node_str(&f, "prefix"), "apn");
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(find_node(&f.node, "preset").is_some());
        assert!(find_node(&f.node, "comment").is_some());
        // IP Type enm berkunci lompat def 2=IPv4; Authentication 0/1/2.
        let ip_type = by_name(&f, "IP Type");
        assert_eq!(ip_type.spec.default_canonical(), "2");
        assert_eq!(field::display(&ip_type.spec, "3"), "IPv6");
        assert!(field::parse(&ip_type.spec, "0").is_err());
        assert_eq!(field::display(&by_name(&f, "Authentication").spec, "1"), "CHAP");
        for name in ["Use Peer DNS", "Use Network APN", "Add Default Route"] {
            assert_eq!(by_name(&f, name).spec.default_canonical(), "yes", "{name}");
        }
        assert_eq!(by_name(&f, "Default Route Distance").spec.default_canonical(), "2");
        // defenum none + dinamis (IPv6/Passthrough Interface).
        for name in ["IPv6 Interface", "Passthrough Interface"] {
            let x = by_name(&f, name);
            assert_eq!(x.spec.default_canonical(), "0", "{name}");
            assert_eq!(field::display(&x.spec, "0"), "none", "{name}");
        }
        let pw = by_name(&f, "Password");
        assert_eq!(pw.ty, "secret");
        assert_eq!(field::display(&pw.spec, "rahasia-uji"), "••••••••");
        // Passthr MAC opt ber-id inv + anak macaddr.
        assert_eq!(by_id(&f, "b7").ty, "opt-bool");
        assert_eq!(by_id(&f, "r6").ty, "macaddr");
        // Subnet Size number min 16 maks 32 + label khusus 0=auto.
        let subnet = by_name(&f, "Passthr. Subnet Size");
        assert_eq!(field::display(&subnet.spec, "0"), "auto");
        assert_eq!(field::parse(&subnet.spec, "auto").unwrap(), "0");
        assert!(field::parse(&subnet.spec, "24").is_ok());
        assert!(field::parse(&subnet.spec, "15").is_err());
        assert!(field::parse(&subnet.spec, "33").is_err());
        // Cond auth/pass/add-def-route.
        let c = conds(
            &f,
            &[
                ("Authentication", "0"),
                ("Passthrough Interface", "0"),
                ("Add Default Route", "no"),
            ],
        );
        assert_eq!(c.get("auth"), Some(&false));
        assert_eq!(c.get("pass"), Some(&false));
        assert_eq!(c.get("add-def-route"), Some(&false));
        let c = conds(
            &f,
            &[
                ("Authentication", "1"),
                ("Passthrough Interface", "5"),
                ("Add Default Route", "yes"),
            ],
        );
        assert_eq!(c.get("auth"), Some(&true));
        assert_eq!(c.get("pass"), Some(&true));
        assert_eq!(c.get("add-def-route"), Some(&true));
    }

    #[test]
    fn batch9_29_lte_scanner_query_flag() {
        let Some(f) = form9(29) else { return };
        assert_form(&f, "LTE Scanner", "query", 8, false, false, false, false);
        assert_eq!(node_str(&f, "nameval"), "Operator");
        assert_eq!(node_num(&f, "getallcmd"), Some(1004));
        assert_eq!(node_num(&f, "cancelcmd"), Some(16646161));
        assert_round_trip(&f);
        assert_query(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert_eq!(by_name(&f, "RSSI").ty, "integer");
        // Flag status ber-hint satu huruf.
        for (name, hint) in [("current", "C"), ("available", "A"), ("forbidden", "F")] {
            let x = by_name(&f, name);
            assert_eq!(x.ty, "flag");
            assert_eq!(x.spec.hint, hint);
        }
    }

    #[test]
    fn batch9_30_31_32_lte_lookup_map_hide_nonpublic() {
        // Tiga form lookup 1-field: sumber pilihan dinamis LTE.
        for (idx, title) in [(30, "LTE Bands"), (31, "NR Bands"), (32, "LTE Network Modes")] {
            let Some(f) = form9(idx) else { return };
            assert_form(&f, title, "map", 1, true, false, false, false);
            assert!(f.nonpublic, "{title} nonpublic");
            assert_eq!(node_str(&f, "nameval"), "Name");
            assert_round_trip(&f);
            assert_map_crud(&f);
            assert_eq!(by_id(&f, "sfe0010").name, "Name");
        }
    }

    #[test]
    fn batch9_33_modem_item_syscap_cond() {
        let Some(f) = form9(33) else { return };
        assert_form(&f, "Modem", "item", 7, false, false, false, false);
        assert_round_trip(&f);
        assert_item(&f, "u4", "2");
        // Mode enm berkunci 1..3 tanpa def; eSIM Channel 0/1.
        let mode = by_name(&f, "Mode");
        assert_eq!(field::display(&mode.spec, "3"), "mbim");
        assert!(field::parse(&mode.spec, "0").is_err());
        assert_eq!(field::display(&by_name(&f, "eSIM Channel").spec, "1"), "AT");
        // SIM Slot/Link enm dinamis.
        assert!(by_name(&f, "SIM Slot").spec.options.is_empty());
        assert!(by_name(&f, "SIM Link").spec.options.is_empty());
        // External Antenna values enumfilter: pilihan statis terbaca
        // walau terbungkus filter ber-pred syscap.
        let ant = by_name(&f, "External Antenna");
        assert_eq!(ant.spec.options.len(), 5);
        assert_eq!(field::display(&ant.spec, "0"), "auto");
        assert_eq!(field::parse(&ant.spec, "both").unwrap(), "3");
        let sel = by_name(&f, "External Antenna Selected");
        assert!(sel.read_only);
        assert_eq!(field::display(&sel.spec, "1"), "main");
        // Cond syscap hide: caps cocok/salah menentukan, belum
        // diketahui tampil.
        let mut caps = DeviceCaps::default();
        caps.syscaps = [47, 107, 48].into_iter().collect();
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("sim-slot"), Some(&true));
        assert_eq!(c.get("sim-link"), Some(&true));
        assert_eq!(c.get("antennaswitch"), Some(&true));
        caps.syscaps = [18].into_iter().collect();
        let nv: HashMap<String, String> =
            [("External Antenna".to_string(), "1".to_string())].into_iter().collect();
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("sim-slot"), Some(&false));
        assert_eq!(c.get("sim-link"), Some(&false));
        assert_eq!(c.get("antennaswitch"), Some(&false));
        assert_eq!(c.get("antennaswitchauto"), Some(&false));
        // oron: antennaswitch benar mengangkat antennaswitchauto
        // walau mode bukan auto; mode auto sendiri juga benar.
        caps.syscaps = [48].into_iter().collect();
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("antennaswitchauto"), Some(&true));
        caps.syscaps = [18].into_iter().collect();
        let nv: HashMap<String, String> =
            [("External Antenna".to_string(), "0".to_string())].into_iter().collect();
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("antennaswitchauto"), Some(&true));
    }

    #[test]
    fn batch9_34_antenna_scan_action_pred_and() {
        let Some(f) = form9(34) else { return };
        assert_form(&f, "Antenna Scan", "action", 2, false, false, false, false);
        assert_eq!(node_num(&f, "pollcmd"), Some(16646159));
        assert_round_trip(&f);
        assert_action(&f);
        assert!(find_node(&f.node, "statusbar").is_some());
        assert_eq!(field::display(&by_name(&f, "Best External Antenna").spec, "2"), "div");
        // Pred not(or(not syscap49, not syscap5)) = syscap49 DAN 5.
        let mut w = Vec::new();
        assert!(desc::visible(&f.node, &DeviceCaps::default(), &mut w));
        let mut caps = DeviceCaps::default();
        caps.syscaps = [49, 5].into_iter().collect();
        assert!(desc::visible(&f.node, &caps, &mut w));
        caps.syscaps = [49].into_iter().collect();
        assert!(!desc::visible(&f.node, &caps, &mut w));
        caps.syscaps = [5].into_iter().collect();
        assert!(!desc::visible(&f.node, &caps, &mut w));
        caps.syscaps = [18].into_iter().collect();
        assert!(!desc::visible(&f.node, &caps, &mut w));
    }

    #[test]
    fn batch9_35_pwr_configure_doit_hide() {
        let Some(f) = form9(35) else { return };
        assert_form(&f, "PWR Configure", "doit", 6, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_num(&f, "cmd"), Some(1009));
        assert_round_trip(&f);
        assert_doit(&f);
        // Interface enm dinamis pred type 63 (PWR).
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        // Dua opt ber-id + string anak terpisah.
        assert_eq!(by_id(&f, "b7d0").ty, "opt-bool");
        assert_eq!(by_id(&f, "s7d1").ty, "string");
        assert_eq!(by_id(&f, "b7d2").ty, "opt-bool");
        assert_eq!(by_id(&f, "s7d3").ty, "string");
        assert_eq!(
            field::display(&by_name(&f, "PLC CCO Selection Mode").spec, "2"),
            "always"
        );
    }

    #[test]
    fn batch9_6to4_0_tunnel_map_hide_union() {
        let Some(f) = menu_form("6to4", 0) else { return };
        assert_form(&f, "6to4 Tunnel", "map", 12, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(43));
        assert_eq!(node_str(&f, "prefix"), "6to4-tunnel");
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "");
        assert_eq!(by_id(&f, "u3e9").ty, "ipaddr");
        // Remote union opt single: ipaddr zeroinvalid + string min 1.
        let remote_ip = by_id(&f, "u3ea");
        assert_eq!(remote_ip.ty, "ipaddr");
        assert!(remote_ip.spec.zero_invalid);
        assert!(field::parse(&remote_ip.spec, "0.0.0.0").is_err());
        assert!(field::parse(&remote_ip.spec, "192.168.88.2").is_ok());
        assert_eq!(by_id(&f, "s7dc").ty, "string");
        assert_eq!(by_id(&f, "b7da").ty, "opt-bool");
        assert_eq!(by_id(&f, "s7db").ty, "secret");
        // Keepalive opt tanpa def = mati (beda IPIPv6/GRE6 def 1).
        assert_eq!(by_id(&f, "b7d4").spec.default_canonical(), "no");
        assert_eq!(field::display(&by_name(&f, "DSCP").spec, "256"), "inherit");
        assert_eq!(field::display(&by_name(&f, "Dont Fragment").spec, "1"), "inherit");
    }

    #[test]
    fn batch9_6to4_1_ipipv6_tunnel_map_hide() {
        let Some(f) = menu_form("6to4", 1) else { return };
        assert_form(&f, "IPIPv6 Tunnel", "map", 11, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(56));
        assert_eq!(node_str(&f, "prefix"), "ipipv6-tunnel");
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert_eq!(by_id(&f, "a3e9").ty, "ip6addr");
        // Remote addr allow 6Dv req: IPv6/hostname sah, IPv4 tidak.
        let remote = by_name(&f, "Remote Address");
        assert_eq!(remote.spec.allow, "6Dv");
        assert!(field::parse(&remote.spec, "2001:db8::2").is_ok());
        assert!(field::parse(&remote.spec, "tunnel.contoh.id").is_ok());
        assert!(field::parse(&remote.spec, "192.168.88.2").is_err());
        assert_eq!(by_id(&f, "b7d4").spec.default_canonical(), "yes");
    }

    #[test]
    fn batch9_6to4_2_eoipv6_tunnel_map_hide() {
        let Some(f) = menu_form("6to4", 2) else { return };
        assert_form(&f, "EoIPv6 Tunnel", "map", 19, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(57));
        assert_eq!(tabs(&f), vec!["General", "Loop Protect"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert_eq!(by_name(&f, "MAC Address").ty, "macaddr");
        assert_eq!(field::display(&by_name(&f, "ARP").spec, "1"), "enabled");
        let tunnel_id = by_name(&f, "Tunnel ID");
        assert_eq!(tunnel_id.spec.max, Some(4095));
        assert!(field::parse(&tunnel_id.spec, "4095").is_ok());
        assert!(field::parse(&tunnel_id.spec, "4096").is_err());
        let remote = by_name(&f, "Remote Address");
        assert_eq!(remote.spec.allow, "6Dv");
        assert!(field::parse(&remote.spec, "192.168.88.2").is_err());
        let status = by_name(&f, "Status");
        assert!(status.read_only);
        assert_eq!(field::display(&status.spec, "0"), "");
        assert_eq!(field::parse(&status.spec, "").unwrap(), "0");
    }

    #[test]
    fn batch9_gre6_tunnel_map() {
        let Some(f) = menu_form("gre6", 0) else { return };
        assert_form(&f, "GRE6 Tunnel", "map", 10, false, false, false, false);
        assert!(!f.nonpublic);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(59));
        assert_eq!(node_str(&f, "prefix"), "gre6-tunnel");
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert_eq!(by_id(&f, "a7d1").ty, "ip6addr");
        let remote = by_name(&f, "Remote Address");
        assert_eq!(remote.spec.allow, "6Dv");
        assert!(field::parse(&remote.spec, "2001:db8::2").is_ok());
        assert!(field::parse(&remote.spec, "192.168.88.2").is_err());
        // Id keepalive beda dari 6to4 (b7d3/u7d4, pola GRE Batch 8).
        assert_eq!(by_id(&f, "b7d3").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "u7d4").ty, "interval");
        assert_eq!(by_name(&f, "Clamp TCP MSS").spec.default_canonical(), "yes");
    }

    #[test]
    fn batch9_wg_0_wireguard_map_secret() {
        let Some(f) = menu_form("WireGuard", 0) else { return };
        assert_form(&f, "WireGuard", "map", 5, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(70));
        assert_eq!(node_str(&f, "prefix"), "wg");
        assert_eq!(contextmenus(&f), vec!["WG Export"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(by_name(&f, "L2 MTU").nonpublic);
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "1420");
        let listen = by_name(&f, "Listen Port");
        assert!(listen.spec.optional);
        assert!(field::parse(&listen.spec, "51820").is_ok());
        // Private Key secret opt tersamar, Public Key ro.
        let privkey = by_name(&f, "Private Key");
        assert_eq!(privkey.ty, "secret");
        assert_eq!(field::display(&privkey.spec, "kunci-uji"), "••••••••");
        assert!(by_name(&f, "Public Key").read_only);
    }

    #[test]
    fn batch9_wg_1_export_doit_hide() {
        let Some(f) = menu_form("WireGuard", 1) else { return };
        assert_form(&f, "WG Export", "doit", 2, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_num(&f, "cmd"), Some(1));
        assert_round_trip(&f);
        assert_doit(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert_eq!(by_name(&f, "File Name").ty, "string");
    }

    #[test]
    fn batch9_wg_2_import_doit_duplikat_id() {
        let Some(f) = menu_form("WireGuard", 2) else { return };
        assert_form(&f, "WG Import", "doit", 2, false, false, false, false);
        assert_eq!(node_num(&f, "cmd"), Some(2));
        assert_round_trip(&f);
        assert_doit(&f);
        // Id sama s3f9 dua presentasi cond new/oldfileman: satu
        // nilai wire, kemunculan pertama menang di defaults.
        assert_eq!(f.fields.iter().filter(|x| x.id == "s3f9").count(), 2);
        assert_eq!(defaults_map(&f.fields).len(), 1);
        let c = conds(&f, &[]);
        assert_eq!(c.get("newfileman"), Some(&true));
        assert_eq!(c.get("oldfileman"), Some(&false));
        let mut caps = DeviceCaps::default();
        caps.support_msgs_known = false;
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("newfileman"), Some(&false));
        assert_eq!(c.get("oldfileman"), Some(&true));
    }

    #[test]
    fn batch9_wg_3_peers_map_union_multi() {
        let Some(f) = menu_form("WireGuard", 3) else { return };
        assert_form(&f, "Peers", "map", 26, false, false, false, false);
        assert_eq!(node_str(&f, "nameval"), "Public Key");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        // Union Private/Preshared Key: number label auto + string.
        for (num_id, str_id) in [("u401", "s400"), ("u402", "s3f1")] {
            let n = by_id(&f, num_id);
            assert_eq!(field::display(&n.spec, "1"), "auto", "{num_id}");
            assert_eq!(field::parse(&n.spec, "auto").unwrap(), "1", "{num_id}");
            assert_eq!(by_id(&f, str_id).ty, "string");
        }
        // Endpoint addr allow 46D opt req; port def 0 sentinel opt.
        let endpoint = by_name(&f, "Endpoint");
        assert_eq!(endpoint.spec.allow, "46D");
        assert!(field::parse(&endpoint.spec, "192.168.88.2").is_ok());
        assert!(field::parse(&endpoint.spec, "2001:db8::2").is_ok());
        assert!(field::parse(&endpoint.spec, "peer.contoh.id").is_ok());
        assert!(field::parse(&endpoint.spec, "192.168.88.2/24").is_err());
        assert_eq!(by_name(&f, "Endpoint Port").spec.default_canonical(), "");
        // Multi addr allow 46/ prefix sah; Client DNS tanpa prefix.
        let allowed = by_name(&f, "Allowed Address");
        assert_eq!(allowed.ty, "multi");
        assert_eq!(
            field::parse(&allowed.spec, "192.168.88.0/24,2001:db8::/64").unwrap(),
            "192.168.88.0/24,2001:db8::/64"
        );
        assert!(field::parse(&allowed.spec, "192.168.88.0/33").is_err());
        let dns = by_name(&f, "Client DNS");
        assert!(field::parse(&dns.spec, "192.168.88.1").is_ok());
        assert!(field::parse(&dns.spec, "192.168.88.1/32").is_err());
        // Status ro: current endpoint, Rx/Tx bigbytes, handshake.
        for name in [
            "Current Endpoint Address", "Current Endpoint Port", "Rx", "Tx",
            "Last Handshake", "Client Config", "Client QR",
        ] {
            assert!(by_name(&f, name).read_only, "{name} ro");
        }
        assert_eq!(by_name(&f, "Rx").ty, "bigbytes");
        assert_eq!(by_name(&f, "Client Config").ty, "multilinestring");
        assert_eq!(by_name(&f, "Client QR").spec.lines, 75);
        assert_eq!(by_name(&f, "Responder").spec.default_canonical(), "no");
    }

    #[test]
    fn batch9_port_mapping_map_nameval_concat() {
        let Some(f) = menu_form("Port Mapping", 0) else { return };
        assert_form(&f, "Port Mapping", "map", 5, false, false, false, false);
        assert_round_trip(&f);
        assert_map_crud(&f);
        // nameval objek concat (bukan string): Port->To Address:To Port.
        let nameval = f.node.get("nameval").expect("nameval Port Mapping");
        assert_eq!(nameval.get("type").and_then(|t| t.as_str()), Some("concat"));
        // Protocol enm radio berkunci nomor IP 6=tcp 17=udp.
        let proto = by_name(&f, "Protocol");
        assert_eq!(field::display(&proto.spec, "6"), "tcp");
        assert_eq!(field::parse(&proto.spec, "udp").unwrap(), "17");
        assert!(field::parse(&proto.spec, "1").is_err());
        for name in ["Port", "To Port"] {
            let x = by_name(&f, name);
            assert_eq!(x.spec.max, Some(65535), "{name}");
            assert!(field::parse(&x.spec, "65535").is_ok(), "{name}");
            assert!(field::parse(&x.spec, "65536").is_err(), "{name}");
        }
        let to = by_name(&f, "To Address");
        assert!(to.spec.zero_invalid);
        assert!(field::parse(&to.spec, "0.0.0.0").is_err());
        assert!(field::parse(&to.spec, "192.168.88.10").is_ok());
    }

    #[test]
    fn batch9_esim_0_map_ro_nonaddable() {
        let Some(f) = menu_form("LTE eSIM", 0) else { return };
        assert_form(&f, "LTE eSIM", "map", 6, false, true, true, false);
        assert_eq!(node_str(&f, "nameval"), "Nickname");
        assert_eq!(contextmenus(&f), vec!["Set Nickname"]);
        assert_round_trip(&f);
        assert_map_crud(&f);
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        let active = by_name(&f, "Active");
        assert_eq!(active.ty, "flag");
        assert_eq!(active.spec.hint, "A");
    }

    #[test]
    fn batch9_esim_1_set_nickname_doit_hide() {
        let Some(f) = menu_form("LTE eSIM", 1) else { return };
        assert_form(&f, "Set Nickname", "doit", 2, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_num(&f, "cmd"), Some(1015));
        assert_round_trip(&f);
        assert_doit(&f);
        assert!(by_name(&f, "Dummy ID").nonpublic);
        assert_eq!(by_name(&f, "Nickname").ty, "string");
    }

    #[test]
    fn batch9_esim_2_refresh_profile_list_doit() {
        let Some(f) = menu_form("LTE eSIM", 2) else { return };
        assert_form(&f, "Refresh Profile List", "doit", 1, false, false, false, false);
        assert_eq!(node_num(&f, "cmd"), Some(1014));
        assert_round_trip(&f);
        assert_doit(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
    }

    #[test]
    fn batch9_esim_3_provision_action() {
        let Some(f) = menu_form("LTE eSIM", 3) else { return };
        assert_form(&f, "Provision", "action", 9, false, false, false, false);
        assert_eq!(node_num(&f, "startcmd"), Some(1018));
        assert_eq!(node_num(&f, "pollcmd"), Some(1019));
        assert_eq!(node_num(&f, "cancelcmd"), Some(1020));
        assert_round_trip(&f);
        assert_action(&f);
        // Request: Interface dinamis, Activation Code min 1,
        // Activate bool, Confirmation/SM-DP+ opt.
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        let code = by_name(&f, "Activation Code");
        assert_eq!(code.spec.min, Some(1));
        assert!(!code.spec.default_canonical().is_empty());
        assert_eq!(by_name(&f, "Activate").spec.default_canonical(), "no");
        assert!(by_name(&f, "Confirmation Code").spec.optional);
        assert!(by_name(&f, "SM-DP+ Oid").spec.optional);
    }

    #[test]
    fn batch9_esim_4_esim_id_action() {
        let Some(f) = menu_form("LTE eSIM", 4) else { return };
        assert_form(&f, "eSIM ID", "action", 2, false, false, false, false);
        // start=poll=cancel cmd sama (1017): action sekali tembak.
        assert_eq!(node_num(&f, "startcmd"), Some(1017));
        assert_eq!(node_num(&f, "pollcmd"), Some(1017));
        assert_eq!(node_num(&f, "cancelcmd"), Some(1017));
        assert_round_trip(&f);
        assert_action(&f);
        assert_eq!(by_name(&f, "EID").ty, "string");
        assert!(by_name(&f, "Interface").spec.options.is_empty());
    }

    // ================= Batch 10: Bridge I form[0:8] =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    /// Menu Bridge utuh 13 form; Batch 10 mengambil form[0:8].
    fn bridge_forms() -> Option<Vec<Form>> {
        let menu = descriptor_menu("roteros.jg", "Bridge")?;
        assert_eq!(menu.forms.len(), 13, "menu Bridge 7.25.2 = 13 form");
        assert!(!menu.nonpublic && menu.tree_visible(false));
        Some(menu.forms[..8].to_vec())
    }

    fn bridge_form(idx: usize) -> Option<Form> {
        bridge_forms().map(|f| f[idx].clone())
    }

    /// Node deck pertama form (selon/vals atau on-cond).
    fn first_deck(f: &Form) -> Jg {
        find_node(&f.node, "deck").expect("deck").clone()
    }

    #[test]
    fn batch10_agregat_8_form_393_field() {
        let Some(forms) = bridge_forms() else { return };
        assert_eq!(forms.len(), 8);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 393);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Bridge", "Settings", "Ports", "VLANs", "MSTIs",
                "Port MST Overrides", "MVRP Attributes", "Filters",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![88, 9, 72, 7, 15, 29, 6, 167]);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&7));
        assert_eq!(by_ty.get("item"), Some(&1));
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.inherit == "iface").count(), 1);
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch10_0_bridge_map_inherit_cond() {
        let Some(f) = bridge_form(0) else { return };
        assert_form(&f, "Bridge", "map", 88, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(12));
        assert_eq!(node_str(&f, "name"), "Interface");
        assert_eq!(node_str(&f, "prefix"), "bridge");
        assert_eq!(
            tabs(&f),
            vec!["General", "Traffic", "STP", "VLAN", "IGMP", "Security", "MLAG", "Status"]
        );
        assert_map_crud(&f);
        // MTU opt def 0 sentinel (min 64) = belum diset; ARP statis.
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "");
        assert_eq!(by_name(&f, "MTU").spec.max, Some(65535));
        assert!(by_name(&f, "MAC Address").read_only);
        let arp = by_name(&f, "ARP");
        assert_eq!(arp.spec.options.len(), 5);
        assert_eq!(field::display(&arp.spec, "1"), "enabled");
        assert_eq!(field::display(&arp.spec, "4"), "local-proxy-arp");
        // Admin MAC opt ber-id inv + anak macaddr terpisah.
        assert_eq!(by_id(&f, "b65").ty, "opt-bool");
        assert_eq!(by_id(&f, "r66").ty, "macaddr");
        assert_eq!(by_name(&f, "Ageing Time").spec.default_canonical(), "300");
        assert_eq!(by_name(&f, "Ageing Time").spec.min, Some(10));
        // Max Learned Entries enm berkunci sentinel + anak number bebas.
        let max_learned = by_name(&f, "Max Learned Entries");
        assert_eq!(max_learned.spec.default_canonical(), "4294967295");
        assert_eq!(field::display(&max_learned.spec, "4294967295"), "auto");
        assert_eq!(field::parse(&max_learned.spec, "unlimited").unwrap(), "0");
        assert_eq!(by_name(&f, "Fast Forward").spec.default_canonical(), "yes");
        // Protocol Mode radio def 2 = RSTP.
        let proto = by_name(&f, "Protocol Mode");
        assert_eq!(proto.spec.default_canonical(), "2");
        assert_eq!(field::display(&proto.spec, "3"), "MSTP");
        assert_eq!(field::display(&proto.spec, "0"), "none");
        // Priority union: number radix16 + enm satu id u2, def wire
        // desimal 32768 (bukan teks hex "32768" = 206216 di luar maks).
        let prio_num = f.fields.iter().find(|x| x.id == "u2" && x.ty == "number").unwrap();
        assert_eq!(prio_num.spec.radix, 16);
        assert_eq!(prio_num.spec.default_canonical(), "32768");
        assert_eq!(field::display(&prio_num.spec, "32768"), "8000");
        assert_eq!(field::parse(&prio_num.spec, "8000").unwrap(), "32768");
        let prio_enm = f.fields.iter().find(|x| x.id == "u2" && x.ty == "enm").unwrap();
        assert_eq!(field::display(&prio_enm.spec, "32768"), "0x8000");
        assert_eq!(defaults_map(&f.fields).get("u2").map(String::as_str), Some("32768"));
        assert_eq!(field::display(&by_name(&f, "Port Cost Mode").spec, "1"), "long");
        // VLAN/IGMP: EtherType berkunci hex, PVID rentang VLAN.
        let ethertype = by_name(&f, "EtherType");
        assert_eq!(ethertype.spec.default_canonical(), "33024");
        assert_eq!(field::display(&ethertype.spec, "33024"), "0x8100");
        let pvid = by_name(&f, "PVID");
        assert_eq!(pvid.spec.min, Some(1));
        assert_eq!(pvid.spec.max, Some(4094));
        assert!(field::parse(&pvid.spec, "4095").is_err());
        assert_eq!(field::display(&by_name(&f, "Frame Types").spec, "1"), "admit only VLAN tagged");
        assert_eq!(by_name(&f, "Ingress Filtering").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "IGMP Version").spec.default_canonical(), "2");
        let mld = by_name(&f, "MLD Version");
        assert_eq!(mld.spec.default_canonical(), "1");
        assert_eq!(field::display(&mld.spec, "0"), "");
        assert_eq!(field::parse(&mld.spec, "").unwrap(), "0");
        // Fixedpoint IGMP berskala 100, def wire mentah.
        let last_member = by_name(&f, "Last Member Interval");
        assert_eq!(last_member.spec.scale, 100);
        assert_eq!(last_member.spec.default_canonical(), "100");
        assert_eq!(field::display(&last_member.spec, "100"), "1.00");
        assert_eq!(by_name(&f, "Membership Interval").spec.default_canonical(), "26000");
        // DHCP snooping opt ber-id hide+on + template string anak.
        assert_eq!(by_id(&f, "b8f").ty, "opt-bool");
        assert_eq!(by_id(&f, "s88").spec.default_canonical(), "$(INTERFACE):$(VID)");
        assert_eq!(by_id(&f, "s89").spec.default_canonical(), "$(BRIDGEMAC)");
        assert_eq!(by_id(&f, "s8d").spec.default_canonical(), "$(INTERFACE):$(VID)");
        // Peer Port pair defenum: default none sentinel, bukan kosong.
        let peer = by_name(&f, "Peer Port");
        assert_eq!(peer.spec.default_canonical(), "4294967295");
        assert_eq!(field::display(&peer.spec, "4294967295"), "none");
        assert_eq!(field::parse(&peer.spec, "none").unwrap(), "4294967295");
        // Heartbeat interval label khusus 0 = none.
        let heartbeat = by_name(&f, "Heartbeat");
        assert_eq!(heartbeat.spec.default_canonical(), "5");
        assert_eq!(field::display(&heartbeat.spec, "0"), "none");
        assert_eq!(field::parse(&heartbeat.spec, "none").unwrap(), "0");
        assert_eq!(by_id(&f, "u85").spec.max, Some(128));
        assert_eq!(by_name(&f, "Init Delay").spec.min, Some(60));
        // Status: status nonpublic penentu deck, Root Port defenum,
        // opt tanpa id ipaddr/ip6addr default belum diset.
        assert!(by_id(&f, "uc8").nonpublic);
        assert_eq!(by_name(&f, "Root Port").spec.default_canonical(), "0");
        assert_eq!(field::display(&by_name(&f, "Root Port").spec, "0"), "none");
        assert_eq!(by_id(&f, "ud7").ty, "opt>ipaddr");
        assert_eq!(by_id(&f, "ud7").spec.default_canonical(), "");
        assert_eq!(field::parse(&by_id(&f, "ud7").spec, "192.168.88.1").unwrap(), "192.168.88.1");
        assert_eq!(by_id(&f, "ad9").ty, "opt>ip6addr");
        assert_eq!(by_id(&f, "ad9").spec.default_canonical(), "");
        assert!(by_name(&f, "Declared VLAN IDs").read_only);
        // Deck MLAG on-cond + deck Status selon vals.
        let deck = first_deck(&f);
        let nv: HashMap<String, String> = HashMap::new();
        let c = conds(&f, &[("Peer Port", "4294967295"), ("ICCP State", "")]);
        assert_eq!(cond::deck_active(&deck, &nv, &c, 0), 0);
        let c = conds(&f, &[("Peer Port", "5"), ("ICCP State", "connected")]);
        assert_eq!(c.get("mlagrunning"), Some(&true));
        // Cond nyata: semua salah pada default descriptor.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        for name in [
            "dumb", "mstp", "vlan", "dhcpsnooping", "dhcpv6snooping", "igmp",
            "mlag", "mlagnotrunning", "mlagrunning",
        ] {
            assert_eq!(c.get(name), Some(&false), "cond {name} default");
        }
        let c = conds(&f, &[("Protocol Mode", "0")]);
        assert_eq!(c.get("dumb"), Some(&true));
        assert_eq!(c.get("mstp"), Some(&false));
        let c = conds(&f, &[("Protocol Mode", "3")]);
        assert_eq!(c.get("mstp"), Some(&true));
        assert_eq!(c.get("dumb"), Some(&false));
        let c = conds(
            &f,
            &[
                ("VLAN Filtering", "yes"),
                ("DHCP Snooping", "yes"),
                ("DHCPv6 Snooping", "yes"),
                ("IGMP Snooping", "yes"),
                ("Peer Port", "5"),
            ],
        );
        for name in ["vlan", "dhcpsnooping", "dhcpv6snooping", "igmp", "mlag"] {
            assert_eq!(c.get(name), Some(&true), "cond {name} aktif");
        }
        let c = conds(&f, &[("ICCP State", "connecting")]);
        assert_eq!(c.get("mlagnotrunning"), Some(&true));
        assert_eq!(c.get("mlagrunning"), Some(&false));
    }

    #[test]
    fn batch10_1_settings_item_ipfw() {
        let Some(f) = bridge_form(1) else { return };
        assert_form(&f, "Settings", "item", 9, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge Settings");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_item(&f, "b3d", "yes");
        // Cond ipfw: dua bool anak hanya tampil bila firewall IP aktif.
        let c = conds(&f, &[("Use IP Firewall", "no")]);
        assert_eq!(c.get("ipfw"), Some(&false));
        let c = conds(&f, &[("Use IP Firewall", "yes")]);
        assert_eq!(c.get("ipfw"), Some(&true));
        assert_eq!(by_name(&f, "Allow Fast Path").spec.default_canonical(), "no");
        for name in [
            "Bridge Fast Path Active", "Bridge Fast Path Packets",
            "Bridge Fast Path Bytes", "Bridge Fast Forward Packets",
            "Bridge Fast Forward Bytes",
        ] {
            assert!(by_name(&f, name).read_only, "{name} ro");
        }
        assert_eq!(by_name(&f, "Bridge Fast Path Packets").ty, "bigdecimal");
        assert_eq!(by_name(&f, "Bridge Fast Path Bytes").ty, "bigbytes");
    }

    #[test]
    fn batch10_2_ports_map_ordered_tree() {
        let Some(f) = bridge_form(2) else { return };
        assert_form(&f, "Ports", "map", 72, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge Port");
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_eq!(node_str(&f, "treeon"), "Parent");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(tabs(&f), vec!["General", "STP", "VLAN", "Security", "Status"]);
        assert_map_crud(&f);
        assert!(by_name(&f, "Parent").nonpublic);
        // Interface pair dinamis (caps bitmap + daftar interface),
        // Bridge dinamis pred slot type 12: pilihan dari router.
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert!(by_name(&f, "Bridge").spec.options.is_empty());
        assert_eq!(field::display(&by_name(&f, "Learn").spec, "0"), "auto");
        for name in ["Unknown Unicast Flood", "Unknown Multicast Flood", "Broadcast Flood", "Hardware Offload", "Ingress Filtering"] {
            assert_eq!(by_name(&f, name).spec.default_canonical(), "yes", "{name}");
        }
        assert_eq!(field::display(&by_name(&f, "Multicast Router").spec, "1"), "Temporary Query");
        // Priority enm berkunci kelipatan 16, def 128 = 0x80.
        let prio = by_name(&f, "Priority");
        assert_eq!(prio.spec.default_canonical(), "128");
        assert_eq!(field::display(&prio.spec, "128"), "0x80");
        assert!(field::parse(&prio.spec, "129").is_err());
        // Path Cost opt ber-id + number anak rentang lebar.
        assert_eq!(by_id(&f, "b20").ty, "opt-bool");
        assert_eq!(by_id(&f, "u1").spec.max, Some(200000000));
        assert_eq!(by_id(&f, "b21").ty, "opt-bool");
        assert_eq!(by_id(&f, "u12").spec.min, Some(1));
        let edge = by_name(&f, "Edge");
        assert_eq!(edge.spec.options.len(), 5);
        assert_eq!(field::display(&edge.spec, "3"), "yes discover");
        assert_eq!(field::display(&by_name(&f, "Point To Point").spec, "2"), "no");
        let pvid = by_name(&f, "PVID");
        assert_eq!(pvid.spec.max, Some(4094));
        assert!(field::parse(&pvid.spec, "0").is_err());
        assert_eq!(field::display(&by_name(&f, "MVRP Registrar State").spec, "0"), "normal");
        assert_eq!(field::display(&by_name(&f, "MVRP Applicant State").spec, "1"), "non participant");
        // Status duplikat id raw nonpublic + presentasi enm/flag.
        assert!(by_id(&f, "ud0").nonpublic);
        let port_status = f.fields.iter().find(|x| x.name == "Port Status").unwrap();
        assert_eq!(field::display(&port_status.spec, "2"), "active");
        assert_eq!(field::display(&port_status.spec, "0"), "");
        assert_eq!(defaults_map(&f.fields).get("ud0").map(String::as_str), Some("0"));
        assert!(by_id(&f, "uc8").nonpublic);
        let role = f.fields.iter().find(|x| x.name == "Role").unwrap();
        assert_eq!(field::display(&role.spec, "1"), "root port");
        assert_eq!(field::display(&role.spec, "5"), "master port");
        let hw_bool = f.fields.iter().find(|x| x.id == "bd7" && x.ty == "bool").unwrap();
        assert!(hw_bool.read_only);
        let hw_flag = f.fields.iter().find(|x| x.id == "bd7" && x.ty == "flag").unwrap();
        assert_eq!(hw_flag.spec.hint, "H");
        assert_eq!(by_name(&f, "inactive").spec.hint, "I");
        // Hw. Offload Group enm dinamis def sentinel opt ro.
        let group = by_name(&f, "Hw. Offload Group");
        assert_eq!(group.spec.default_canonical(), "4294967295");
        assert!(group.spec.options.is_empty() && group.read_only);
        assert_eq!(by_name(&f, "Last Topology Change").ty, "age");
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
        // Deck Status selon status vals [2,3] lalu [3].
        let deck = first_deck(&f);
        let nv: HashMap<String, String> =
            [("status".to_string(), "3".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(&deck, &nv, &HashMap::new(), 0), 0);
        let nv: HashMap<String, String> =
            [("status".to_string(), "1".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(&deck, &nv, &HashMap::new(), 0), 0, "manual fallback");
    }

    #[test]
    fn batch10_3_vlans_map_contextmenu_mvrp() {
        let Some(f) = bridge_form(3) else { return };
        assert_form(&f, "VLANs", "map", 7, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge VLAN");
        assert_eq!(node_str(&f, "nameval"), "VLAN IDs");
        assert_map_crud(&f);
        assert!(by_name(&f, "Bridge").spec.options.is_empty(), "dinamis pred type 12");
        let vlan_ids = by_name(&f, "VLAN IDs");
        assert_eq!(vlan_ids.ty, "multinumberrange");
        assert_eq!(
            field::parse(&vlan_ids.spec, "10,20..30").unwrap(),
            "10..10,20..30"
        );
        for name in ["Tagged", "Untagged", "MVRP Forbidden"] {
            let x = by_name(&f, name);
            assert_eq!(x.ty, "multinumber", "{name}");
            assert_eq!(field::parse(&x.spec, "1,2").unwrap(), "1,2", "{name}");
        }
        for name in ["Current Tagged", "Current Untagged"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
        }
        // Contextmenu autostart membuka form hide MVRP Attributes
        // pada menu Bridge yang sama.
        assert_eq!(contextmenus(&f), vec!["MVRP Attributes"]);
        let ctx = find_node(&f.node, "contextmenu").unwrap();
        assert_eq!(ctx.get("open").and_then(|v| v.as_str()), Some("Bridge"));
        assert_eq!(ctx.get("tab").and_then(|v| v.as_str()), Some("MVRP Attributes"));
        assert!(matches!(ctx.get("autostart"), Some(Jg::Num(n)) if *n != 0.0));
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch10_4_mstis_map_concat_nameval() {
        let Some(f) = bridge_form(4) else { return };
        assert_form(&f, "MSTIs", "map", 15, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge MSTI");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(tabs(&f), vec!["General", "Status"]);
        assert_map_crud(&f);
        // nameval objek concat Bridge:Identifier.
        let nameval = f.node.get("nameval").expect("nameval MSTIs");
        assert_eq!(nameval.get("type").and_then(|t| t.as_str()), Some("concat"));
        assert_eq!(nameval.get("first").and_then(|t| t.as_str()), Some("Bridge"));
        assert_eq!(nameval.get("second").and_then(|t| t.as_str()), Some("Identifier"));
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some(":"));
        assert!(by_name(&f, "Bridge").spec.options.is_empty());
        let identifier = by_name(&f, "Identifier");
        assert_eq!(identifier.spec.min, Some(1));
        assert_eq!(identifier.spec.max, Some(31));
        assert!(field::parse(&identifier.spec, "32").is_err());
        // Priority u4 tiga kemunculan: union number/enm + status ro.
        assert_eq!(f.fields.iter().filter(|x| x.id == "u4").count(), 3);
        assert_eq!(defaults_map(&f.fields).get("u4").map(String::as_str), Some("32768"));
        assert_eq!(by_name(&f, "VLAN Mapping").ty, "multinumberrange");
        assert!(by_id(&f, "uc8").nonpublic);
        assert_eq!(field::display(&by_name(&f, "Root Port").spec, "0"), "none");
        assert!(by_name(&f, "Root Bridge").read_only);
    }

    #[test]
    fn batch10_5_port_mst_overrides_def_luar_rentang() {
        let Some(f) = bridge_form(5) else { return };
        assert_form(&f, "Port MST Overrides", "map", 29, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge MST Override");
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_eq!(tabs(&f), vec!["General", "Status"]);
        assert_map_crud(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        // Identifier def 60 di luar maks 31 descriptor: default
        // jatuh ke min dan tetap valid, bukan nilai rusak.
        let identifier = f.fields.iter().find(|x| x.id == "u2" && !x.read_only).unwrap();
        assert_eq!(identifier.spec.def.as_deref(), Some("60"));
        assert_eq!(identifier.spec.max, Some(31));
        assert_eq!(identifier.spec.default_canonical(), "1");
        assert!(field::parse(&identifier.spec, "60").is_err());
        assert_eq!(field::display(&by_name(&f, "Priority").spec, "128"), "0x80");
        assert_eq!(by_id(&f, "b5").ty, "opt-bool");
        assert_eq!(by_id(&f, "u4").spec.max, Some(200000000));
        // Duplikat id General vs Status: satu nilai wire per id.
        for id in ["u2", "u3", "ud0"] {
            assert_eq!(f.fields.iter().filter(|x| x.id == id).count(), 2, "{id}");
        }
        assert!(by_id(&f, "ud0").nonpublic);
        let status = f.fields.iter().find(|x| x.name == "Status").unwrap();
        assert_eq!(field::display(&status.spec, "3"), "active");
        let role = f.fields.iter().find(|x| x.name == "Role").unwrap();
        assert_eq!(field::display(&role.spec, "2"), "designated port");
        assert_eq!(by_name(&f, "Last Topology Change").ty, "age");
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch10_6_mvrp_attributes_map_hide_ro() {
        let Some(f) = bridge_form(6) else { return };
        assert_form(&f, "MVRP Attributes", "map", 6, true, false, true, false);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert!(by_name(&f, "Bridge").spec.options.is_empty());
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert_eq!(by_name(&f, "VLAN ID").ty, "number");
        // Enm berkunci mulai 1: default kunci pertama, 0 tidak sah.
        let registrar = by_name(&f, "Registrar State");
        assert_eq!(registrar.spec.default_canonical(), "1");
        assert_eq!(field::display(&registrar.spec, "1"), "IN");
        assert_eq!(field::parse(&registrar.spec, "LV").unwrap(), "2");
        assert!(field::parse(&registrar.spec, "0").is_err());
        let applicant = by_name(&f, "Applicant State");
        assert_eq!(applicant.spec.options.len(), 12);
        assert_eq!(field::display(&applicant.spec, "12"), "Leaving Observer");
        let last_event = by_name(&f, "Last Event");
        assert_eq!(last_event.spec.default_canonical(), "0");
        assert_eq!(field::display(&last_event.spec, "3"), "JoinEmpty");
    }

    #[test]
    fn batch10_7_filters_map_group_not_cond() {
        let Some(f) = bridge_form(7) else { return };
        assert_form(&f, "Filters", "map", 167, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge Filter Rule");
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "ARP", "STP", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        let nameval = f.node.get("nameval").expect("nameval Filters");
        assert_eq!(nameval.get("type").and_then(|t| t.as_str()), Some("concat"));
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some("->"));
        // Komposisi matcher: opt ber-id + group/not bool + nilai.
        assert_eq!(f.fields.iter().filter(|x| x.ty == "opt-bool").count(), 30);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "group").count(), 19);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "not").count(), 46);
        for x in f.fields.iter().filter(|x| matches!(x.ty.as_str(), "group" | "not")) {
            assert_eq!(x.spec.ty, "bool", "{} {} spec bool", x.name, x.id);
            assert_eq!(x.spec.default_canonical(), "no", "{} {}", x.name, x.id);
        }
        // Chain string dinamis def forward; filter/columnalias/doit.
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "forward");
        assert!(chain.spec.options.is_empty());
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        assert!(find_node(&f.node, "columnalias").is_some());
        let reset = find_node(&f.node, "doit").unwrap();
        assert_eq!(reset.get("name").and_then(|v| v.as_str()), Some("Reset Counters"));
        // In. Interface opt + not tanpa nama + enm dinamis.
        assert_eq!(by_id(&f, "bcd").ty, "opt-bool");
        assert_eq!(by_id(&f, "be").ty, "not");
        assert!(by_id(&f, "u1").spec.options.is_empty());
        // MAC matcher group/not/nilai/mask def byte 255 diulang.
        assert_eq!(by_id(&f, "bca").ty, "group");
        assert_eq!(by_id(&f, "bb").ty, "not");
        assert_eq!(by_id(&f, "r19").spec.default_canonical(), "FF:FF:FF:FF:FF:FF");
        assert_eq!(by_id(&f, "r1a").spec.default_canonical(), "FF:FF:FF:FF:FF:FF");
        // MAC Protocol-Num def wire 2048 radix16 berlabel ip.
        let mac_proto_num = by_name(&f, "MAC Protocol-Num");
        assert_eq!(mac_proto_num.spec.default_canonical(), "2048");
        assert_eq!(field::display(&mac_proto_num.spec, "2048"), "ip");
        assert_eq!(field::display(&mac_proto_num.spec, "34525"), "ipv6");
        assert_eq!(field::parse(&mac_proto_num.spec, "ip").unwrap(), "2048");
        assert_eq!(field::parse(&mac_proto_num.spec, "800").unwrap(), "2048");
        // Nama duplikat group vs not: cond membaca inversi not.
        let mut values = HashMap::new();
        values.insert("Filters:bcc".to_string(), "yes".to_string());
        values.insert("Filters:bd".to_string(), "no".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("MAC Protocol").map(String::as_str), Some("no"));
        values.insert("Filters:bd".to_string(), "yes".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("MAC Protocol").map(String::as_str), Some("yes"));
        // Cond pada default: mac-protocol ip -> ip/ipif tampil.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("ip"), Some(&true));
        assert_eq!(c.get("ipif"), Some(&true));
        assert_eq!(c.get("ipv6"), Some(&false));
        assert_eq!(c.get("tcp"), Some(&false));
        assert_eq!(c.get("tls"), Some(&false));
        let c = conds(
            &f,
            &[("MAC Protocol", "no"), ("MAC Protocol-Num", "34525")],
        );
        assert_eq!(c.get("ipv6"), Some(&true));
        assert_eq!(c.get("ip"), Some(&false));
        assert_eq!(c.get("ipif"), Some(&true));
        let c = conds(
            &f,
            &[("MAC Protocol", "yes"), ("MAC Protocol-Num", "2048")],
        );
        assert_eq!(c.get("ip"), Some(&false), "inversi aktif menyembunyikan ip");
        // TCP/TLS: opt Protocol + not + nomor protokol 6/17.
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&true));
        assert_eq!(c.get("tls"), Some(&true));
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", "17")],
        );
        assert_eq!(c.get("tcp"), Some(&true));
        assert_eq!(c.get("tls"), Some(&false));
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "yes"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&false));
        // Network/network6 maskid + numberrange highid.
        assert_eq!(by_id(&f, "u6").ty, "network");
        assert_eq!(
            field::parse(&by_id(&f, "u6").spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert_eq!(by_id(&f, "a60").ty, "network6");
        assert_eq!(
            field::parse(&by_id(&f, "a60").spec, "2001:db8::/64").unwrap(),
            "2001:db8::/64"
        );
        let proto_num = by_name(&f, "Protocol-Num");
        assert_eq!(proto_num.spec.default_canonical(), "6");
        assert_eq!(field::display(&proto_num.spec, "6"), "tcp");
        assert_eq!(field::display(&proto_num.spec, "17"), "udp");
        let src_port = by_id(&f, "u4a");
        assert_eq!(src_port.ty, "numberrange");
        assert_eq!(field::parse(&src_port.spec, "80..443").unwrap(), "80..443");
        assert_eq!(field::display(&src_port.spec, "80..443"), "80 - 443");
        assert!(field::parse(&src_port.spec, "0..65536").is_err());
        // Advanced: VLAN ID maks 4095 (beda PVID 4094), priority 7.
        assert_eq!(by_id(&f, "u40").spec.max, Some(4095));
        assert!(field::parse(&by_id(&f, "u40").spec, "4095").is_ok());
        assert_eq!(by_id(&f, "u41").spec.max, Some(7));
        assert_eq!(by_id(&f, "u42").spec.default_canonical(), "2048");
        assert_eq!(by_id(&f, "u1b").spec.max, Some(255));
        let packet_type = by_id(&f, "u29");
        assert_eq!(field::display(&packet_type.spec, "1"), "broadcast");
        // Limit/Time tuple + Days set bitmask def 127 semua hari.
        assert_eq!(by_id(&f, "bec").ty, "group");
        assert_eq!(by_id(&f, "u26").spec.default_canonical(), "1");
        assert_eq!(field::display(&by_id(&f, "u47").spec, "60"), "min");
        assert_eq!(field::parse(&by_id(&f, "u47").spec, "hour").unwrap(), "3600");
        assert_eq!(by_id(&f, "u27").spec.default_canonical(), "5");
        assert_eq!(by_id(&f, "u4f").spec.max, Some(86399));
        assert_eq!(by_id(&f, "u50").spec.default_canonical(), "86400");
        let days = by_name(&f, "Days");
        assert_eq!(days.spec.default_canonical(), "127");
        assert_eq!(
            field::display(&days.spec, "127"),
            "sun, mon, tue, wed, thu, fri, sat"
        );
        assert_eq!(field::parse(&days.spec, "sun,mon").unwrap(), "3");
        // ARP/STP matcher + mask.
        assert_eq!(field::display(&by_id(&f, "u1d").spec, "1"), "request");
        assert_eq!(by_id(&f, "r23").spec.default_canonical(), "FF:FF:FF:FF:FF:FF");
        assert_eq!(field::display(&by_id(&f, "b5e").spec, "1"), "yes");
        assert_eq!(field::display(&by_id(&f, "u2a").spec, "128"), "tcn");
        // Action enm berkunci lompat + deck selon Action.
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 8);
        assert_eq!(field::display(&action.spec, "0"), "accept");
        assert_eq!(field::display(&action.spec, "11"), "set priority");
        assert_eq!(field::display(&action.spec, "5"), "log");
        assert!(field::parse(&action.spec, "9").is_err());
        // Pane deck 7/8/10 ada walau label Action-nya tidak ada di
        // map statis descriptor (keanehan descriptor, bukan label
        // karangan): nilai itu tampil apa adanya.
        assert_eq!(field::display(&action.spec, "7"), "7");
        let deck = first_deck(&f);
        for (value, pane) in [("3", 0), ("6", 1), ("7", 2), ("8", 3), ("10", 4), ("11", 5)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(
                cond::deck_active(&deck, &nv, &HashMap::new(), 0),
                pane,
                "deck Action {value}"
            );
        }
        assert_eq!(by_name(&f, "Log Prefix").spec.max, Some(31));
        assert!(by_name(&f, "Jump Target").spec.options.is_empty());
        let new_priority = by_name(&f, "New Priority");
        assert_eq!(new_priority.spec.default_canonical(), "65537");
        assert_eq!(field::display(&new_priority.spec, "65537"), "from ingress");
        assert_eq!(by_name(&f, "Passthrough").spec.default_canonical(), "yes");
        assert!(by_name(&f, "Bytes").read_only);
        assert!(by_name(&f, "Packets").read_only);
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    // ================= Batch 11: Bridge II + Mesh/Dot1X/Marks =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    /// Bridge form[8:13]: daftar chain Filters, NAT, daftar chain
    /// NAT, Hosts, MDB.
    fn bridge_forms11() -> Option<Vec<Form>> {
        let menu = descriptor_menu("roteros.jg", "Bridge")?;
        assert_eq!(menu.forms.len(), 13, "menu Bridge 7.25.2 = 13 form");
        Some(menu.forms[8..13].to_vec())
    }

    fn bridge_form11(idx: usize) -> Option<Form> {
        // Indeks absolut descriptor (8..=12).
        bridge_forms11().map(|f| f[idx - 8].clone())
    }

    /// Seluruh cakupan Batch 11: (label menu, form) 15 form.
    fn batch11_all() -> Option<Vec<(String, Form)>> {
        let mut out: Vec<(String, Form)> = bridge_forms11()?
            .into_iter()
            .map(|f| ("Bridge".to_string(), f))
            .collect();
        for menu in ["Mesh", "Dot1X", "Marks"] {
            let m = descriptor_menu("roteros.jg", menu)?;
            assert!(!m.nonpublic && m.tree_visible(false), "menu {menu} tampil di pohon");
            out.extend(m.forms.into_iter().map(|f| (menu.to_string(), f)));
        }
        Some(out)
    }

    fn form11(menu: &str, idx: usize) -> Option<Form> {
        menu_form(menu, idx)
    }

    /// Path descriptor form sebagai Vec<i64> (mis. [20, 30]).
    fn form_path(f: &Form) -> Vec<i64> {
        f.node
            .get("path")
            .and_then(|p| p.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| match v {
                        Jg::Num(n) => Some(*n as i64),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Semua path `values:{type:'dynamic',path:[...]}` di form:
    /// bukti form lookup mana yang dirujuk field/filter/deck.
    fn dynamic_paths(f: &Form) -> Vec<Vec<i64>> {
        fn walk(node: &Jg, out: &mut Vec<Vec<i64>>) {
            match node {
                Jg::Array(items) => items.iter().for_each(|i| walk(i, out)),
                Jg::Object(pairs) => {
                    if node.get("type").and_then(|t| t.as_str()) == Some("dynamic") {
                        if let Some(path) = node.get("path").and_then(|p| p.as_array()) {
                            out.push(
                                path.iter()
                                    .filter_map(|v| match v {
                                        Jg::Num(n) => Some(*n as i64),
                                        _ => None,
                                    })
                                    .collect(),
                            );
                        }
                    }
                    pairs.iter().for_each(|(_, v)| walk(v, out));
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        walk(&f.node, &mut out);
        out
    }

    #[test]
    fn batch11_agregat_15_form_265_field() {
        let Some(all) = batch11_all() else { return };
        assert_eq!(all.len(), 15);
        let forms: Vec<&Form> = all.iter().map(|(_, f)| f).collect();
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 265);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Bridge [20,30]", "NAT", "Bridge [20,28]", "Hosts", "MDB",
                "Mesh", "Mesh Traceroute", "Ports", "FDB",
                "Client", "Server", "State", "Active",
                "Flow Mark", "Conn Mark",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![1, 167, 1, 16, 6, 17, 6, 8, 10, 7, 16, 2, 6, 1, 1]);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&14));
        assert_eq!(by_ty.get("query"), Some(&1));
        // Dua daftar chain lookup hidden; tiga form ro (Mesh FDB,
        // Dot1X State/Active); tidak ada nonaddable/removable.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 2);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 3);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.inherit == "iface").count(), 1);
        // Judul unik per menu: kunci runtime/nilai tidak bertabrakan.
        for menu in ["Bridge", "Mesh", "Dot1X", "Marks"] {
            let mut seen = std::collections::BTreeSet::new();
            for (m, f) in &all {
                if m == menu {
                    assert!(seen.insert(f.title.clone()), "{menu} judul dobel {}", f.title);
                }
            }
        }
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch11_bridge8_daftar_chain_filters_lookup() {
        let Some(f) = bridge_form11(8) else { return };
        // Tanpa title+name: daftar nilai lookup, hidden dari tab,
        // judul ber-akhiran path agar beda dari form Bridge utama.
        assert_form(&f, "Bridge [20,30]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 30]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Dirujuk Filters (Batch 10) sebagai sumber chain/jump:
        // filter + Jump Target dynamic path [20,30] persis form ini.
        let Some(filters) = bridge_form(7) else { return };
        assert!(dynamic_paths(&filters).contains(&vec![20, 30]));
    }

    #[test]
    fn batch11_bridge9_nat_map_action_lengkap() {
        let Some(f) = bridge_form11(9) else { return };
        assert_form(&f, "NAT", "map", 167, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge NAT Rule");
        assert_eq!(form_path(&f), vec![20, 29]);
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "ARP", "STP", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        // Komposisi matcher sama Filters: opt/group/not.
        assert_eq!(f.fields.iter().filter(|x| x.ty == "opt-bool").count(), 30);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "group").count(), 19);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "not").count(), 46);
        // Beda Filters: Chain def srcnat (bukan forward).
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "srcnat");
        assert!(chain.spec.options.is_empty(), "chain dinamis dari daftar lookup");
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        assert!(dynamic_paths(&f).contains(&vec![20, 28]), "chain NAT dari form[10]");
        assert!(dynamic_paths(&f).contains(&vec![20, 13]), "packet mark dari Marks");
        let reset = find_node(&f.node, "doit").unwrap();
        assert_eq!(reset.get("name").and_then(|v| v.as_str()), Some("Reset Counters"));
        // Nama duplikat group vs not: cond membaca inversi not.
        let mut values = HashMap::new();
        values.insert("NAT:bcc".to_string(), "yes".to_string());
        values.insert("NAT:bd".to_string(), "no".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("MAC Protocol").map(String::as_str), Some("no"));
        // Cond pada default: mac-protocol ip -> ip/ipif tampil.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("ip"), Some(&true));
        assert_eq!(c.get("ipv6"), Some(&false));
        assert_eq!(c.get("tcp"), Some(&false));
        assert_eq!(c.get("tls"), Some(&false));
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&true));
        assert_eq!(c.get("tls"), Some(&true));
        // Action 12 label lengkap (Filters hanya 8, 7/8/10 tanpa
        // label): src-nat/dst-nat/redirect/arp-reply ada di NAT.
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 12);
        assert_eq!(field::display(&action.spec, "0"), "accept");
        assert_eq!(field::display(&action.spec, "7"), "src-nat");
        assert_eq!(field::display(&action.spec, "8"), "dst-nat");
        assert_eq!(field::display(&action.spec, "9"), "redirect");
        assert_eq!(field::display(&action.spec, "10"), "arp-reply");
        assert_eq!(field::display(&action.spec, "11"), "set priority");
        assert_eq!(field::parse(&action.spec, "src-nat").unwrap(), "7");
        // Deck selon Action: pane jump/mark/to-mac/src-mac/priority.
        let deck = first_deck(&f);
        for (value, pane) in [("3", 0), ("6", 1), ("7", 2), ("8", 3), ("10", 4), ("11", 5)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(
                cond::deck_active(&deck, &nv, &HashMap::new(), 0),
                pane,
                "deck Action {value}"
            );
        }
        assert_eq!(by_name(&f, "To MAC Address").ty, "macaddr");
        assert_eq!(by_name(&f, "New Priority").spec.default_canonical(), "65537");
        assert_eq!(by_name(&f, "Passthrough").spec.default_canonical(), "yes");
        assert!(by_name(&f, "Bytes").read_only);
        assert!(by_name(&f, "Packets").read_only);
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_bridge10_daftar_chain_nat_lookup() {
        let Some(f) = bridge_form11(10) else { return };
        assert_form(&f, "Bridge [20,28]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 28]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Dua daftar chain berbeda path/judul walau field-nya sama.
        let Some(other) = bridge_form11(8) else { return };
        assert_ne!(f.title, other.title);
        assert_ne!(form_path(&f), form_path(&other));
    }

    #[test]
    fn batch11_bridge11_hosts_map_flag_dhcp() {
        let Some(f) = bridge_form11(11) else { return };
        assert_form(&f, "Hosts", "map", 16, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Host");
        assert_eq!(form_path(&f), vec![16, 3]);
        assert_eq!(node_str(&f, "nameval"), "MAC Address");
        assert_eq!(node_num(&f, "autorefresh"), Some(3000));
        assert_map_crud(&f);
        // VID opt ber-id + number anak rentang VLAN.
        assert_eq!(by_id(&f, "b7").ty, "opt-bool");
        assert_eq!(by_id(&f, "u6").spec.min, Some(1));
        assert_eq!(by_id(&f, "u6").spec.max, Some(4094));
        // Interface dinamis; On Interface + alamat status ro.
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert!(by_name(&f, "On Interface").read_only);
        assert!(by_id(&f, "u6b").read_only);
        assert_eq!(by_id(&f, "u6b").ty, "ipaddr");
        assert_eq!(by_id(&f, "a6c").ty, "ip6addr");
        assert!(by_name(&f, "DHCPv4 IP").read_only);
        // DHCPv4 Status enm opt def sentinel: belum ada status =
        // kosong, bukan label pertama palsu.
        let status = by_name(&f, "DHCPv4 Status");
        assert_eq!(status.spec.default_canonical(), "");
        assert_eq!(field::display(&status.spec, "0"), "bound");
        assert_eq!(
            field::parse(&status.spec, &field::display(&status.spec, "6")).unwrap(),
            "6"
        );
        assert_eq!(field::parse(&status.spec, "bound").unwrap(), "0");
        assert_eq!(field::parse(&status.spec, "").unwrap(), "");
        assert_eq!(by_name(&f, "DHCPv4 Expires After").ty, "age");
        // Flag kolom L/E/A/a persis descriptor.
        for (name, hint) in [
            ("local", "L"),
            ("external fdb", "E"),
            ("aged", "A"),
            ("aged on peer", "a"),
        ] {
            let x = by_name(&f, name);
            assert_eq!(x.ty, "flag", "{name}");
            assert_eq!(x.spec.hint, hint, "{name}");
        }
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_bridge12_mdb_map_addr_multinumber() {
        let Some(f) = bridge_form11(12) else { return };
        assert_form(&f, "MDB", "map", 6, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Bridge MDB Entry");
        assert_eq!(form_path(&f), vec![16, 9]);
        assert_eq!(node_str(&f, "nameval"), "Group");
        assert_eq!(node_num(&f, "autorefresh"), Some(3000));
        assert_map_crud(&f);
        assert!(by_name(&f, "Bridge").spec.options.is_empty(), "dinamis pred type 12");
        // Group addr allow 46m: IPv4/IPv6/MAC sah, hostname dan
        // prefix ditolak (kelasnya tidak ada di allow).
        let group = by_name(&f, "Group");
        assert_eq!(group.ty, "addr");
        assert_eq!(group.spec.allow, "46m");
        assert_eq!(field::parse(&group.spec, "239.0.0.1").unwrap(), "239.0.0.1");
        assert_eq!(field::parse(&group.spec, "ff02::1").unwrap(), "ff02::1");
        assert_eq!(
            field::parse(&group.spec, "01:00:5e:00:00:01").unwrap(),
            "01:00:5E:00:00:01"
        );
        assert!(field::parse(&group.spec, "contoh-host").is_err());
        assert!(field::parse(&group.spec, "239.0.0.1/32").is_err());
        assert!(field::parse(&group.spec, "01005e000001").is_err(), "MAC wajib ber-pemisah");
        // VID opt + Interface multinumber anak enm dinamis min 1
        // elemen; On Interface ro.
        assert_eq!(by_id(&f, "b7").ty, "opt-bool");
        let iface = by_name(&f, "Interface");
        assert_eq!(iface.ty, "multinumber");
        assert_eq!(iface.spec.min, Some(1));
        assert_eq!(field::parse(&iface.spec, "1,2").unwrap(), "1,2");
        assert!(field::parse(&iface.spec, "").is_err(), "min 1 elemen");
        assert!(by_name(&f, "On Interface").read_only);
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_mesh0_map_inherit_hwmp() {
        let Some(f) = form11("Mesh", 0) else { return };
        assert_form(&f, "Mesh", "map", 17, false, false, false, false);
        assert_eq!(f.inherit, "iface");
        assert_eq!(f.typevalue, Some(46));
        assert_eq!(tabs(&f), vec!["General", "HWMP"]);
        assert_map_crud(&f);
        // Contextmenu membuka query Mesh Traceroute menu yang sama.
        assert_eq!(contextmenus(&f), vec!["Mesh Traceroute"]);
        let ctx = find_node(&f.node, "contextmenu").unwrap();
        assert_eq!(ctx.get("open").and_then(|v| v.as_str()), Some("Mesh"));
        assert_eq!(ctx.get("tab").and_then(|v| v.as_str()), Some("Mesh Traceroute"));
        // MTU Mesh def 1500 nyata (bukan sentinel opt Bridge).
        assert_eq!(by_name(&f, "MTU").spec.default_canonical(), "1500");
        assert!(by_name(&f, "MAC Address").read_only);
        assert_eq!(field::display(&by_name(&f, "ARP").spec, "1"), "enabled");
        // Admin MAC opt ber-id b64 + anak r65 (geser satu dari Bridge).
        assert_eq!(by_id(&f, "b64").ty, "opt-bool");
        assert_eq!(by_id(&f, "r65").ty, "macaddr");
        // HWMP defaults persis descriptor.
        assert_eq!(by_name(&f, "Mesh Portal").spec.default_canonical(), "no");
        assert_eq!(by_name(&f, "Default Hoplimit").spec.default_canonical(), "32");
        assert_eq!(by_name(&f, "Default Hoplimit").spec.max, Some(255));
        assert_eq!(by_name(&f, "PREQ Waiting Time").spec.default_canonical(), "4");
        assert_eq!(by_name(&f, "PREQ Retries").spec.default_canonical(), "2");
        assert_eq!(by_name(&f, "PREQ Destination Only").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "PREQ Reply and Forward").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "PREP Lifetime").spec.default_canonical(), "300");
        assert_eq!(by_name(&f, "RANN Interval").spec.default_canonical(), "10");
        let delay = by_name(&f, "RANN Propagation Delay");
        assert_eq!(delay.spec.default_canonical(), "500");
        assert_eq!(delay.spec.min, Some(100));
        assert_eq!(delay.spec.max, Some(5000));
        assert_eq!(delay.spec.scale, 10);
        assert_eq!(delay.spec.postfix, "ms");
        assert_eq!(by_name(&f, "RANN Lifetime").spec.default_canonical(), "22");
        assert_eq!(by_name(&f, "Reoptimize Paths").spec.default_canonical(), "no");
    }

    #[test]
    fn batch11_mesh1_traceroute_query() {
        let Some(f) = form11("Mesh", 1) else { return };
        assert_form(&f, "Mesh Traceroute", "query", 6, false, false, false, false);
        assert_eq!(form_path(&f), vec![135, 8]);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert!(node_num(&f, "startcmd").is_some());
        assert!(node_num(&f, "cancelcmd").is_some());
        assert_query(&f);
        // Request 3 field + hasil 3 field; nama Address dobel
        // (request r2 vs hasil r4) dibedakan id-nya.
        let request = f.node.get("request").and_then(|r| r.as_array()).unwrap();
        assert_eq!(request.len(), 3);
        assert_eq!(f.fields.iter().filter(|x| x.name == "Address").count(), 2);
        assert_eq!(by_id(&f, "r2").name, "Address");
        assert_eq!(by_id(&f, "r4").name, "Address");
        assert!(by_name(&f, "Mesh").spec.options.is_empty(), "dinamis pred type 46");
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![135, 7]), "address dari Mesh FDB");
        let hoplimit = by_name(&f, "Hoplimit");
        assert_eq!(hoplimit.spec.default_canonical(), "255");
        assert_eq!(hoplimit.spec.min, Some(1));
        assert_eq!(hoplimit.spec.max, Some(255));
        assert!(field::parse(&hoplimit.spec, "0").is_err());
        let status = by_name(&f, "Status");
        assert_eq!(field::display(&status.spec, "0"), "");
        assert_eq!(field::display(&status.spec, "1"), "success");
        assert_eq!(field::display(&status.spec, "3"), "no route");
        assert_eq!(by_name(&f, "Time").ty, "number");
    }

    #[test]
    fn batch11_mesh2_ports_map_statusbar() {
        let Some(f) = form11("Mesh", 2) else { return };
        assert_form(&f, "Ports", "map", 8, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Mesh Port");
        assert_eq!(form_path(&f), vec![135, 6]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_map_crud(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert!(by_name(&f, "Mesh").spec.options.is_empty());
        assert_eq!(by_name(&f, "Path Cost").spec.default_canonical(), "10");
        assert_eq!(by_name(&f, "Hello Interval").spec.default_canonical(), "10");
        assert_eq!(by_name(&f, "Hello Interval").spec.max, Some(60));
        let port_type = by_name(&f, "Port Type");
        assert_eq!(field::display(&port_type.spec, "0"), "auto");
        assert_eq!(field::display(&port_type.spec, "1"), "WDS");
        assert_eq!(field::display(&port_type.spec, "3"), "ethernet");
        assert!(by_name(&f, "DR Address").read_only);
        // Active Type hanya di statusbar, tetap terkumpul sekali.
        assert_eq!(f.fields.iter().filter(|x| x.id == "u33").count(), 1);
        assert!(find_node(&f.node, "statusbar").is_some());
        let active = by_name(&f, "Active Type");
        assert_eq!(field::display(&active.spec, "0"), "");
        assert_eq!(field::display(&active.spec, "3"), "ethernet mesh");
        assert_eq!(field::display(&active.spec, "5"), "ethernet mixed");
        let inactive = by_name(&f, "inactive");
        assert_eq!(inactive.ty, "flag");
        assert_eq!(inactive.spec.hint, "I");
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_mesh3_fdb_map_ro() {
        let Some(f) = form11("Mesh", 3) else { return };
        assert_form(&f, "FDB", "map", 10, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "Mesh FDB Entry");
        assert_eq!(form_path(&f), vec![135, 7]);
        assert_eq!(node_str(&f, "nameval"), "MAC Address");
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        let ty = by_name(&f, "Type");
        assert_eq!(field::display(&ty.spec, "0"), "");
        assert_eq!(field::display(&ty.spec, "1"), "local");
        assert_eq!(field::display(&ty.spec, "4"), "mesh");
        assert_eq!(field::display(&ty.spec, "6"), "larval");
        for name in ["Lifetime", "Metric", "Seq. Number"] {
            assert_eq!(by_name(&f, name).ty, "number", "{name}");
        }
        assert_eq!(by_name(&f, "Age").ty, "age");
        assert_eq!(by_name(&f, "root").spec.hint, "R");
        assert_eq!(by_name(&f, "active").spec.hint, "A");
    }

    #[test]
    fn batch11_dot1x0_client_map_eap_secret() {
        let Some(f) = form11("Dot1X", 0) else { return };
        assert_form(&f, "Client", "map", 7, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Dot1X Client");
        assert_eq!(form_path(&f), vec![130, 4]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_map_crud(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        // EAP Methods multinumber anak enm berkunci 13/21/25/26:
        // default dari kunci anak, tampil label, parse label balik.
        let eap = by_name(&f, "EAP Methods");
        assert_eq!(eap.ty, "multinumber");
        assert_eq!(eap.spec.default_canonical(), "13,21,25");
        assert_eq!(
            field::display(&eap.spec, "13,21,25"),
            "EAP TLS, EAP TTLS, EAP PEAP"
        );
        assert_eq!(
            field::parse(&eap.spec, "EAP TLS, EAP MSCHAPv2").unwrap(),
            "13,26"
        );
        assert_eq!(field::parse(&eap.spec, "13,26").unwrap(), "13,26");
        assert!(field::parse(&eap.spec, "1,2,3").is_err(), "kunci 1/2/3 tidak sah");
        // Identity min 1 karakter; Password secret tersamar.
        assert_eq!(by_name(&f, "Identity").spec.min, Some(1));
        assert!(field::parse(&by_name(&f, "Identity").spec, "").is_err());
        assert_eq!(by_name(&f, "Password").ty, "secret");
        assert_eq!(by_name(&f, "Password").spec.default_canonical(), "");
        // Certificate defenum none sentinel + dinamis path cert.
        let cert = by_name(&f, "Certificate");
        assert_eq!(cert.spec.default_canonical(), "4294967295");
        assert_eq!(field::display(&cert.spec, "4294967295"), "none");
        assert_eq!(field::parse(&cert.spec, "none").unwrap(), "4294967295");
        assert!(dynamic_paths(&f).contains(&vec![19, 1]));
        // Status hanya di statusbar, tetap terkumpul satu kali.
        assert_eq!(f.fields.iter().filter(|x| x.name == "Status").count(), 1);
        assert!(find_node(&f.node, "statusbar").is_some());
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_dot1x1_server_map_cond_mac() {
        let Some(f) = form11("Dot1X", 1) else { return };
        assert_form(&f, "Server", "map", 16, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Dot1X Server");
        assert_eq!(form_path(&f), vec![130, 2]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_map_crud(&f);
        // Interface pair dinamis (ethernet + daftar kedua).
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 90]));
        // Auth. Types set bitmask def 1 = dot1x saja; cond mac
        // (bitmap mask 2) hanya aktif bila mac auth ikut dipilih.
        let auth = by_name(&f, "Auth. Types");
        assert_eq!(auth.ty, "set");
        assert_eq!(auth.spec.default_canonical(), "1");
        assert_eq!(field::display(&auth.spec, "1"), "dot1x");
        assert_eq!(field::display(&auth.spec, "2"), "mac auth");
        assert_eq!(field::display(&auth.spec, "3"), "dot1x, mac auth");
        assert_eq!(field::parse(&auth.spec, "dot1x, mac auth").unwrap(), "3");
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("mac"), Some(&false), "default dot1x saja");
        let c = conds(&f, &[("Auth. Types", "3")]);
        assert_eq!(c.get("mac"), Some(&true));
        let c = conds(&f, &[("Auth. Types", "2")]);
        assert_eq!(c.get("mac"), Some(&true));
        assert_eq!(by_name(&f, "Accounting").spec.default_canonical(), "yes");
        // Field on:'mac' tetap terkumpul; cond yang menyembunyikan.
        assert_eq!(
            field::display(&by_name(&f, "MAC Auth. Mode").spec, "1"),
            "mac as username and password"
        );
        let format = by_name(&f, "RADIUS MAC Format");
        assert_eq!(format.spec.options.len(), 6);
        assert_eq!(field::display(&format.spec, "0"), "XX:XX:XX:XX:XX:XX");
        assert_eq!(field::display(&format.spec, "12"), "xxxxxxxxxxxx");
        assert!(field::parse(&format.spec, "1").is_err(), "kunci lompat");
        // Timeout fixedpoint skala 100 def wire mentah + postfix s.
        let auth_timeout = by_name(&f, "Auth. Timeout");
        assert_eq!(auth_timeout.spec.scale, 100);
        assert_eq!(auth_timeout.spec.postfix, "s");
        assert_eq!(auth_timeout.spec.default_canonical(), "6000");
        assert_eq!(field::display(&auth_timeout.spec, "6000"), "60.00");
        assert_eq!(by_name(&f, "Retrans. Timeout").spec.default_canonical(), "3000");
        assert_eq!(
            field::display(&by_name(&f, "Retrans. Timeout").spec, "3000"),
            "30.00"
        );
        // Opt timeout + tiga opt VLAN ID rentang 1..4094.
        assert_eq!(by_id(&f, "bc").ty, "opt-bool");
        assert_eq!(by_id(&f, "ub").spec.max, Some(31536000));
        for id in ["b8", "be", "b10"] {
            assert_eq!(by_id(&f, id).ty, "opt-bool", "{id}");
        }
        for id in ["u7", "ud", "uf"] {
            assert_eq!(by_id(&f, id).spec.min, Some(1), "{id}");
            assert_eq!(by_id(&f, id).spec.max, Some(4094), "{id}");
        }
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
    }

    #[test]
    fn batch11_dot1x2_state_map_ro() {
        let Some(f) = form11("Dot1X", 2) else { return };
        assert_form(&f, "State", "map", 2, false, false, true, false);
        assert_eq!(form_path(&f), vec![130, 1]);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert!(by_name(&f, "Interface").spec.options.is_empty());
        assert_eq!(by_name(&f, "Status").ty, "string");
    }

    #[test]
    fn batch11_dot1x3_active_map_ro() {
        let Some(f) = form11("Dot1X", 3) else { return };
        assert_form(&f, "Active", "map", 6, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "Dot1X Interface");
        assert_eq!(form_path(&f), vec![130, 3]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert_eq!(by_name(&f, "Client MAC Address").ty, "macaddr");
        assert_eq!(by_name(&f, "Session ID").ty, "string");
        assert_eq!(by_name(&f, "VLAN ID").ty, "number");
        assert_eq!(by_name(&f, "Auth. Info").ty, "string");
    }

    #[test]
    fn batch11_marks0_flow_mark_autostart() {
        let Some(f) = form11("Marks", 0) else { return };
        // Tanpa title tapi ber-name: judul = name, tab tampil.
        assert_form(&f, "Flow Mark", "map", 1, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Flow Mark");
        assert_eq!(form_path(&f), vec![20, 13]);
        assert_eq!(node_num(&f, "autostart"), Some(1));
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Dirujuk deck Packet Mark Filters/NAT dynamic [20,13].
        let Some(nat) = bridge_form11(9) else { return };
        assert!(dynamic_paths(&nat).contains(&form_path(&f)));
    }

    #[test]
    fn batch11_marks1_conn_mark_autostart() {
        let Some(f) = form11("Marks", 1) else { return };
        assert_form(&f, "Conn Mark", "map", 1, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Conn Mark");
        assert_eq!(form_path(&f), vec![20, 14]);
        assert_eq!(node_num(&f, "autostart"), Some(1));
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Flow vs Conn dibedakan judul+path walau field-nya sama.
        let Some(flow) = form11("Marks", 0) else { return };
        assert_ne!(f.title, flow.title);
        assert_ne!(form_path(&f), form_path(&flow));
    }


    // ================= Batch 12: IP dasar =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    /// Menu descriptor nyata bergrup: nama menu tidak unik antar
    /// grup (Settings di Switch/IP/MPLS/Routing), jadi pencarian
    /// wajib grup+nama — pola yang sama dengan pohon menu UI.
    fn descriptor_menu_group(file: &str, group: &str, name: &str) -> Option<Menu> {
        descriptor_menus(file)?
            .into_iter()
            .find(|m| m.group == group && m.name == name)
    }

    /// Enam menu Batch 12 persis urutan BATCH-PLAN, semua grup IP.
    fn batch12_menus() -> Option<Vec<Menu>> {
        ["Addresses", "Routes", "Pool", "ARP", "VRF", "Settings"]
            .iter()
            .map(|name| descriptor_menu_group("roteros.jg", "IP", name))
            .collect()
    }

    fn form12(menu: &str, idx: usize) -> Option<Form> {
        descriptor_menu_group("roteros.jg", "IP", menu).map(|m| m.forms[idx].clone())
    }

    /// Node field mentah ber-id di pohon form (atribut descriptor
    /// yang tidak masuk model, mis. maskid/hostnonzero/override).
    fn field_node<'a>(node: &'a Jg, id: &str) -> Option<&'a Jg> {
        match node {
            Jg::Array(items) => items.iter().find_map(|i| field_node(i, id)),
            Jg::Object(pairs) => {
                if desc::node_id(node).as_deref() == Some(id) {
                    Some(node)
                } else {
                    pairs.iter().find_map(|(_, v)| field_node(v, id))
                }
            }
            _ => None,
        }
    }

    #[test]
    fn batch12_agregat_8_form_111_field() {
        let Some(menus) = batch12_menus() else { return };
        assert_eq!(menus.len(), 6);
        for m in &menus {
            assert_eq!(m.group, "IP", "menu {} wajib grup IP", m.name);
            assert!(!m.nonpublic && m.tree_visible(false), "IP>{} tampil di pohon", m.name);
            assert_eq!(menu_key(m), format!("IP>{}", m.name));
        }
        let forms: Vec<&Form> = menus.iter().flat_map(|m| m.forms.iter()).collect();
        assert_eq!(forms.len(), 8);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 111);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Address", "All Routes", "Routes", "Pools", "Used Addresses",
                "ARP List", "VRF", "IP Settings",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![5, 10, 50, 6, 4, 10, 4, 22]);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&7));
        assert_eq!(by_ty.get("item"), Some(&1));
        // Satu form hide+nonpublic (All Routes generik), satu ro
        // (Used Addresses), satu inherit route (Routes).
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.inherit == "route").count(), 1);
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch12_addresses0_address_map_network() {
        let Some(f) = form12("Addresses", 0) else { return };
        assert_form(&f, "Address", "map", 5, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Address");
        assert_eq!(form_path(&f), vec![20, 1]);
        assert_eq!(node_str(&f, "nameval"), "Address");
        assert_eq!(node_num(&f, "refetchonchange"), Some(1));
        assert_eq!(tabs(&f), vec!["Umum"]);
        assert_map_crud(&f);
        // Interface dinamis [20,0]; VRF ro dinamis ke form VRF
        // Batch 12 sendiri [20,101].
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 101]));
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis dari router");
        assert!(by_name(&f, "VRF").read_only);
        // Address network hostnonzero+zeroinvalid+maskid u3:
        // host-bits sah (192.168.88.1/24), 0.0.0.0/prefix ditolak.
        let addr = by_id(&f, "u1");
        assert_eq!(addr.ty, "network");
        let raw = field_node(&f.node, "u1").unwrap();
        assert_eq!(raw.get("maskid").and_then(|v| v.as_str()), Some("u3"));
        assert!(desc::node_flag(raw, "hostnonzero"));
        assert!(addr.spec.zero_invalid);
        assert_eq!(field::parse(&addr.spec, "192.168.88.1/24").unwrap(), "192.168.88.1/24");
        assert_eq!(
            field::parse(&addr.spec, "192.168.88.1/255.255.255.0").unwrap(),
            "192.168.88.1/24"
        );
        assert!(field::parse(&addr.spec, "0.0.0.0/24").is_err(), "zeroinvalid network");
        assert!(field::parse(&addr.spec, "192.168.88.1/33").is_err());
        // Network opt: kosong sah (belum diset), terisi IPv4 polos.
        let network = by_id(&f, "u2");
        assert!(network.spec.optional);
        assert_eq!(field::parse(&network.spec, "").unwrap(), "");
        assert_eq!(field::parse(&network.spec, "192.168.88.0").unwrap(), "192.168.88.0");
        assert!(field::parse(&network.spec, "192.168.88.0/24").is_err());
        // slave flag hint S.
        assert_eq!(by_name(&f, "slave").ty, "flag");
        assert_eq!(by_name(&f, "slave").spec.hint, "S");
    }

    #[test]
    fn batch12_routes0_all_routes_generic_hide() {
        let Some(f) = form12("Routes", 0) else { return };
        // Form generik induk Routes: hide+nonpublic, bukan tab;
        // tetap di model untuk dispatch typeon rtype + slot type.
        assert_form(&f, "All Routes", "map", 10, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(f.generic, "route");
        assert_eq!(node_str(&f, "name"), "Route");
        assert_eq!(form_path(&f), vec![44, 21]);
        assert_eq!(node_str(&f, "typeon"), "rtype");
        assert_eq!(node_num(&f, "maxobjs"), Some(10000));
        assert!(node_str(&f, "maxobjsmsg").contains("too many routes"));
        assert_eq!(tabs(&f), vec!["Umum", "General"]);
        assert_map_crud(&f);
        // Id duplikat raw nonpublic + presentasi numflag tanpa nama
        // (u22 active, u112 type): satu nilai wire per id, default
        // kemunculan pertama (raw) menang di defaults_map.
        let defaults = defaults_map(&f.fields);
        assert_eq!(defaults.get("u22").map(String::as_str), Some("0"));
        assert_eq!(defaults.get("u112").map(String::as_str), Some("0"));
        assert!(by_name(&f, "rtype").nonpublic && by_name(&f, "rtype").read_only);
        assert!(by_name(&f, "type").nonpublic && by_name(&f, "type").read_only);
        let contrib = f.fields.iter().find(|x| x.name == "u22").unwrap();
        assert_eq!(contrib.ty, "numflag");
        assert_eq!(field::display(&contrib.spec, "4"), "active (A)");
        assert_eq!(field::parse(&contrib.spec, "active").unwrap(), "4");
        let rtype = f.fields.iter().find(|x| x.name == "u112").unwrap();
        assert_eq!(rtype.ty, "numflag");
        assert_eq!(rtype.spec.options.len(), 15);
        assert_eq!(field::display(&rtype.spec, "3"), "static (S)");
        assert_eq!(field::display(&rtype.spec, "8"), "BGP (b)");
        assert_eq!(field::parse(&rtype.spec, "OSPF").unwrap(), "6");
        // Dst/Gateway nonpublic addr allow 46i: v4/v6/nama sah,
        // prefix ditolak (tidak ada '/' di allow).
        for name in ["Dst. Address", "Gateway"] {
            let x = by_name(&f, name);
            assert!(x.nonpublic, "{name} nonpublic di form generik");
            assert_eq!(x.spec.allow, "46i");
            assert!(field::parse(&x.spec, "192.168.88.1").is_ok());
            assert!(field::parse(&x.spec, "2001:db8::1").is_ok());
            assert!(field::parse(&x.spec, "ether1").is_ok());
            assert!(field::parse(&x.spec, "192.168.88.0/24").is_err());
        }
        // Flag kolom: H/+ /I; cond inactive dari slot active.
        assert_eq!(by_name(&f, "Hw Offloaded").spec.hint, "H");
        assert_eq!(by_name(&f, "ECMP").spec.hint, "+");
        assert_eq!(by_name(&f, "inactive").spec.hint, "I");
        let c = conds(&f, &[("active", "0")]);
        assert_eq!(c.get("inactive"), Some(&true));
        let c = conds(&f, &[("active", "4")]);
        assert_eq!(c.get("inactive"), Some(&false));
    }

    #[test]
    fn batch12_routes1_routes_inherit_route() {
        let Some(f) = form12("Routes", 1) else { return };
        // Turunan generic route: tanpa path/name sendiri, dispatch
        // lewat typevalue 2 pada form generik All Routes.
        assert_form(&f, "Routes", "map", 50, false, false, false, false);
        assert_eq!(f.inherit, "route");
        assert_eq!(f.typevalue, Some(2));
        assert_eq!(form_path(&f), Vec::<i64>::new());
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(
            tabs(&f),
            vec!["General", "Status", "BGP", "RIP", "OSPF", "MPLS", "ISIS"]
        );
        assert_map_crud(&f);
        // Dinamis: Interface [20,0], Routing Table [44,20] x2.
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert_eq!(dynamic_paths(&f).iter().filter(|p| **p == vec![44, 20]).count(), 2);
        // Dst allow 4v/ override+hardfilter: prefix v4 sah, v6 tidak.
        let dst = by_name(&f, "Dst. Address");
        assert_eq!(dst.spec.allow, "4v/");
        let raw = field_node(&f.node, "m105").unwrap();
        assert!(desc::node_flag(raw, "override") && desc::node_flag(raw, "hardfilter"));
        assert_eq!(field::parse(&dst.spec, "0.0.0.0/0").unwrap(), "0.0.0.0/0");
        assert!(field::parse(&dst.spec, "2001:db8::/64").is_err());
        assert!(field::parse(&dst.spec, "192.168.88.0/33").is_err());
        // Gateway allow 46iv: v4/v6/nama interface sah.
        let gw = by_name(&f, "Gateway");
        assert_eq!(gw.spec.allow, "46iv");
        assert!(field::parse(&gw.spec, "192.168.88.1").is_ok());
        assert!(field::parse(&gw.spec, "2001:db8::1").is_ok());
        assert!(field::parse(&gw.spec, "ether1").is_ok());
        // Immediate Gateway hyperlink opt ke path [44,16].
        let imm = by_name(&f, "Immediate Gateway");
        assert_eq!(imm.ty, "hyperlink");
        let raw = field_node(&f.node, "u21").unwrap();
        assert_eq!(
            raw.get("path").and_then(|p| p.as_array()).map(|a| a.len()),
            Some(2)
        );
        // opt wrapper: default belum diset, inner enm/number utuh.
        let check = by_name(&f, "Check Gateway");
        assert_eq!(check.ty, "opt>enm");
        assert_eq!(check.spec.default_canonical(), "");
        let inner = check.spec.inner.as_ref().unwrap();
        assert_eq!(inner.options.len(), 4);
        assert_eq!(field::display(&check.spec, "2"), "ping");
        assert_eq!(field::parse(&check.spec, "ping").unwrap(), "2");
        assert_eq!(field::parse(&check.spec, "").unwrap(), "");
        let distance = by_name(&f, "Distance");
        let inner = distance.spec.inner.as_ref().unwrap();
        assert_eq!(inner.min, Some(1));
        assert_eq!(inner.max, Some(255));
        assert!(field::parse(&distance.spec, "0").is_err());
        assert!(field::parse(&distance.spec, "255").is_ok());
        assert!(by_name(&f, "VRF Interface").spec.inner.is_some());
        assert!(by_name(&f, "Routing Table").spec.options.is_empty(), "dinamis");
        assert_eq!(by_name(&f, "Blackhole").spec.default_canonical(), "no");
        // Status/BGP/RIP/OSPF/MPLS/ISIS mayoritas ro.
        assert!(by_name(&f, "Belongs To").read_only);
        assert_eq!(field::display(&by_name(&f, "AFI").spec, "1"), "ip");
        assert_eq!(field::display(&by_name(&f, "Contribution").spec, "4"), "active");
        assert_eq!(by_name(&f, "Nexthops").ty, "multi");
        assert!(by_name(&f, "Nexthops").read_only);
        assert_eq!(field::display(&by_name(&f, "OSPF Type").spec, "2"), "external type 1");
        assert_eq!(field::display(&by_name(&f, "ISIS Type").spec, "0"), "l1");
        // Cond tab protokol dari slot type form generik: tanpa
        // gabungan generik semua tampil (slot tak dikenal); dengan
        // gabungan, tipe rute menentukan tab yang tampil.
        let Some(menus) = descriptor_menus("roteros.jg") else { return };
        let nv = name_values_map_with_generic(&menus, &f, &HashMap::new());
        assert_eq!(nv.get("type").map(String::as_str), Some("0"));
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        for name in ["bgp", "rip", "ospf", "mpls", "isis"] {
            assert_eq!(c.get(name), Some(&false), "type 0: {name} sembunyi");
        }
        // type 8 = BGP: hanya tab BGP yang menyala.
        let mut values = HashMap::new();
        values.insert("All Routes:u112".to_string(), "8".to_string());
        let nv = name_values_map_with_generic(&menus, &f, &values);
        assert_eq!(nv.get("type").map(String::as_str), Some("8"));
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("bgp"), Some(&true));
        assert_eq!(c.get("ospf"), Some(&false));
        assert_eq!(c.get("rip"), Some(&false));
        // type 6 = OSPF, type 4 = RIP, type 26 = ISIS.
        for (value, name) in [("6", "ospf"), ("4", "rip"), ("26", "isis")] {
            let mut values = HashMap::new();
            values.insert("All Routes:u112".to_string(), value.to_string());
            let nv = name_values_map_with_generic(&menus, &f, &values);
            let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
            assert_eq!(c.get(name), Some(&true), "type {value}: {name} tampil");
            assert_eq!(c.get("bgp"), Some(&false), "type {value}: bgp sembunyi");
        }
        // crs_prestera syscap 53: caps belum diketahui tetap tampil,
        // caps lain menyembunyikan Suppress Hw Offload.
        let mut caps = DeviceCaps::default();
        caps.syscaps = [18].into_iter().collect();
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("crs_prestera"), Some(&false));
        caps.syscaps = [53].into_iter().collect();
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("crs_prestera"), Some(&true));
    }

    #[test]
    fn batch12_pool0_pools_map() {
        let Some(f) = form12("Pool", 0) else { return };
        assert_form(&f, "Pools", "map", 6, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "IP Pool");
        assert_eq!(form_path(&f), vec![84, 2]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "pool");
        assert_eq!(node_num(&f, "autorefresh"), Some(5000));
        assert_map_crud(&f);
        // Name min 1; Addresses multinetwork min 1 beranak network
        // range (rentang a-b sah di elemennya).
        let name = by_name(&f, "Name");
        assert_eq!(name.spec.min, Some(1));
        assert!(field::parse(&name.spec, "").is_err());
        let addrs = by_name(&f, "Addresses");
        assert_eq!(addrs.ty, "multinetwork");
        assert_eq!(addrs.spec.min, Some(1));
        assert_eq!(
            field::parse(&addrs.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        assert_eq!(
            field::parse(&addrs.spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert!(field::parse(&addrs.spec, "192.168.88.20-192.168.88.10").is_err());
        assert_eq!(
            field::parse(&addrs.spec, "192.168.88.10-192.168.88.20,192.168.89.0/24")
                .unwrap(),
            "192.168.88.10-192.168.88.20,192.168.89.0/24"
        );
        // Next Pool defenum none=0 + dinamis ke form ini sendiri
        // [84,2]: label none tampil, nilai pool lain bebas dinamis.
        let next = by_name(&f, "Next Pool");
        assert_eq!(next.spec.default_canonical(), "0");
        assert_eq!(field::display(&next.spec, "0"), "none");
        assert_eq!(field::parse(&next.spec, "none").unwrap(), "0");
        assert!(dynamic_paths(&f).contains(&vec![84, 2]));
        // Total/Used/Available integer ro.
        for name in ["Total", "Used", "Available"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
            assert_eq!(by_name(&f, name).ty, "integer");
        }
    }

    #[test]
    fn batch12_pool1_used_addresses_ro() {
        let Some(f) = form12("Pool", 1) else { return };
        // Form ro utuh: tambah/hapus/edit tertutup walau field-nya
        // sendiri tidak ber-ro (gerbang form yang menang).
        assert_form(&f, "Used Addresses", "map", 4, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "IP Pool Address");
        assert_eq!(form_path(&f), vec![84, 1]);
        assert_eq!(node_str(&f, "nameval"), "Address");
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert!(dynamic_paths(&f).contains(&vec![84, 2]), "Pool dari Pools");
        assert!(by_name(&f, "Pool").spec.options.is_empty(), "dinamis");
        assert_eq!(by_name(&f, "Address").ty, "ipaddr");
        assert!(field::parse(&by_name(&f, "Address").spec, "192.168.88.10").is_ok());
        assert!(field::parse(&by_name(&f, "Address").spec, "2001:db8::1").is_err());
        assert_eq!(by_name(&f, "Owner").ty, "string");
        assert_eq!(by_name(&f, "Info").ty, "string");
    }

    #[test]
    fn batch12_arp0_arp_list_map_contextmenu() {
        let Some(f) = form12("ARP", 0) else { return };
        assert_form(&f, "ARP List", "map", 10, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "ARP");
        assert_eq!(form_path(&f), vec![20, 8]);
        assert_eq!(node_str(&f, "nameval"), "IP Address");
        assert_eq!(node_num(&f, "autorefresh"), Some(5000));
        assert_eq!(
            contextmenus(&f),
            vec!["Make Static", "Ping", "MAC Ping", "Telnet", "MAC Telnet", "Torch"]
        );
        assert_map_crud(&f);
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 101]));
        assert!(by_name(&f, "VRF").read_only);
        // MAC Address opt ber-id b7 (bool pengaktif) + anak macaddr
        // r2 tanpa nama: keduanya field wire terpisah.
        assert_eq!(by_id(&f, "b7").ty, "opt-bool");
        assert_eq!(by_id(&f, "b7").name, "MAC Address");
        assert_eq!(by_id(&f, "r2").ty, "macaddr");
        assert_eq!(
            field::parse(&by_id(&f, "r2").spec, "aa-bb-cc-dd-ee-ff").unwrap(),
            "AA:BB:CC:DD:EE:FF"
        );
        // Id duplikat b5: Published bool + published flag hint P,
        // satu nilai wire; Status string ro.
        let defaults = defaults_map(&f.fields);
        assert_eq!(defaults.get("b5").map(String::as_str), Some("no"));
        assert_eq!(by_name(&f, "Published").ty, "bool");
        assert_eq!(by_name(&f, "published").ty, "flag");
        assert_eq!(by_name(&f, "published").spec.hint, "P");
        assert_eq!(by_name(&f, "complete").spec.hint, "C");
        assert_eq!(by_name(&f, "DHCP").spec.hint, "H");
        assert!(by_name(&f, "Status").read_only);
    }

    #[test]
    fn batch12_vrf0_vrf_map_multi() {
        let Some(f) = form12("VRF", 0) else { return };
        assert_form(&f, "VRF", "map", 4, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "VRF");
        assert_eq!(form_path(&f), vec![20, 101]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "vrf");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_map_crud(&f);
        // Name string tanpa min (beda Pool Name min 1).
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_eq!(by_name(&f, "Name").spec.min, None);
        // Interfaces multi beranak enm u4 dinamis pair [20,0]+
        // [20,90]: multi dan anaknya sama-sama terkumpul (4 field
        // inventaris), pilihan dari router.
        let ifaces = by_name(&f, "Interfaces");
        assert_eq!(ifaces.ty, "multi");
        assert_eq!(by_id(&f, "u4").ty, "enm");
        assert!(by_id(&f, "u4").spec.options.is_empty(), "dinamis pair");
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 90]));
        assert_eq!(by_name(&f, "builtin").ty, "flag");
        assert_eq!(by_name(&f, "builtin").spec.hint, "*");
        // Form VRF IP ini beda dari form VRF turunan iface di menu
        // Interfaces (Batch 8, 0-field hide): judul sama, menu dan
        // isi beda — identitas wajib grup+menu+judul.
        let Some(iface_vrf) = form8(24) else { return };
        assert_eq!(iface_vrf.title, "VRF");
        assert_eq!(iface_vrf.fields.len(), 0);
        assert_ne!(f.fields.len(), iface_vrf.fields.len());
    }

    #[test]
    fn batch12_settings0_ip_settings_item() {
        let Some(f) = form12("Settings", 0) else { return };
        // Tanpa name, ber-title: judul dari title (pola Batch 11).
        assert_form(&f, "IP Settings", "item", 22, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 17]);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(tabs(&f), vec!["Umum"]);
        assert_item(&f, "b12", "yes");
        // Nama menu Settings bentrok 5 menu antar grup: yang ini
        // wajib IP>Settings item 22-field, bukan Switch>Settings.
        let Some(menus) = descriptor_menus("roteros.jg") else { return };
        let settings: Vec<&Menu> = menus.iter().filter(|m| m.name == "Settings").collect();
        assert_eq!(settings.len(), 5, "Settings di Switch x2/IP/MPLS/Routing");
        let keys: std::collections::BTreeSet<String> =
            settings.iter().map(|m| menu_key(m)).collect();
        assert!(keys.contains("IP>Settings"));
        assert!(keys.contains("Switch>Settings"));
        assert!(keys.contains("MPLS>Settings"));
        assert!(keys.contains("Routing>Settings"));
        let ip = settings.iter().find(|m| m.group == "IP").unwrap();
        assert_eq!(ip.forms[0].title, "IP Settings");
        assert_eq!(ip.forms[0].ty, "item");
        // Bool/enm/number/interval/bytes inti.
        assert_eq!(by_name(&f, "IP Forward").ty, "bool");
        assert_eq!(field::display(&by_name(&f, "RP Filter").spec, "1"), "strict");
        assert_eq!(field::parse(&by_name(&f, "RP Filter").spec, "loose").unwrap(), "2");
        assert_eq!(
            field::display(&by_name(&f, "IPv4 Multipath Hash Policy").spec, "2"),
            "l3-inner"
        );
        assert_eq!(field::display(&by_name(&f, "TCP Timestamps").spec, "1"), "random-offset");
        assert_eq!(by_name(&f, "Max Neighbor Entries").spec.max, Some(2147483647));
        assert_eq!(by_name(&f, "ARP Timeout").ty, "interval");
        assert_eq!(by_name(&f, "IPv4 Fragment Threshold Bytes").ty, "bytes");
        assert_eq!(by_name(&f, "IPv4 Fragment Timeout").ty, "interval");
        // Status fastpath/fasttrack 6 field ro di ekor form.
        let ro: Vec<&str> = f
            .fields
            .iter()
            .filter(|x| x.read_only)
            .map(|x| x.name.as_str())
            .collect();
        assert_eq!(
            ro,
            vec![
                "IPv4 Fast Path Active", "IPv4 Fast Path Packets",
                "IPv4 Fast Path Bytes", "IPv4 Fasttrack Active",
                "IPv4 Fasttrack Packets", "IPv4 Fasttrack Bytes",
            ]
        );
        assert_eq!(by_name(&f, "IPv4 Fast Path Packets").ty, "bigdecimal");
        assert_eq!(by_name(&f, "IPv4 Fast Path Bytes").ty, "bigbytes");
    }

    // ================= Batch 13: IP DHCP =================
    // Fixture descriptor nyata 7.25.2 (`dhcp.jg`, grup IP) + engine
    // mock lokal. Belum router nyata: tidak ada login/nilai
    // perangkat di test ini, DHCPv6 grup IPv6 bukan cakupan batch.

    /// Tiga menu Batch 13 persis urutan BATCH-PLAN, semua grup IP.
    fn batch13_menus() -> Option<Vec<Menu>> {
        ["DHCP Client", "DHCP Server", "DHCP Relay"]
            .iter()
            .map(|name| descriptor_menu_group("dhcp.jg", "IP", name))
            .collect()
    }

    fn form13(menu: &str, idx: usize) -> Option<Form> {
        descriptor_menu_group("dhcp.jg", "IP", menu).map(|m| m.forms[idx].clone())
    }

    /// Node doit di dalam form map (Release/Renew/Make Static/dst):
    /// cmd descriptor utuh + engine mock cancel lalu confirm,
    /// berlabel belum ke router nyata.
    fn assert_doit_node(f: &Form, name: &str, cmd: i64) {
        fn find<'a>(node: &'a Jg, name: &str) -> Option<&'a Jg> {
            match node {
                Jg::Array(items) => items.iter().find_map(|i| find(i, name)),
                Jg::Object(pairs) => {
                    if node.get("type").and_then(|t| t.as_str()) == Some("doit")
                        && node.get("name").and_then(|n| n.as_str()) == Some(name)
                    {
                        Some(node)
                    } else {
                        pairs.iter().find_map(|(_, v)| find(v, name))
                    }
                }
                _ => None,
            }
        }
        let node = find(&f.node, name).unwrap_or_else(|| panic!("{} doit {name}", f.title));
        assert_eq!(
            match node.get("cmd") {
                Some(Jg::Num(n)) => Some(*n as i64),
                _ => None,
            },
            Some(cmd),
            "{} doit {name} cmd",
            f.title
        );
        let mut doit = engine::DoitEngine::default();
        doit.request();
        doit.cancel();
        assert_eq!(doit.state, engine::DoitState::Cancelled);
        doit.request();
        doit.confirm(name);
        match &doit.state {
            engine::DoitState::Done(msg) => {
                assert!(msg.contains("mock"), "{msg}");
                assert!(msg.contains("belum ke router nyata"), "{msg}");
            }
            other => panic!("doit state {other:?}"),
        }
    }

    /// Setup wizard mock: langkah = tab descriptor, maju sampai
    /// selesai berlabel belum diterapkan, mundur, dan batal.
    fn assert_setup(f: &Form) {
        assert_eq!(f.ty, "setup");
        let steps = tabs(f);
        let mut wizard = engine::SetupWizard::new(steps.clone());
        assert_eq!(wizard.steps, steps);
        assert_eq!(wizard.current, 0);
        wizard.next();
        assert_eq!(wizard.current, 1);
        wizard.back();
        assert_eq!(wizard.current, 0);
        for _ in 0..steps.len() {
            wizard.next();
        }
        assert!(wizard.finished);
        assert!(
            wizard.log.iter().any(|l| l.contains("mock") && l.contains("belum diterapkan")),
            "label mock jujur: {:?}",
            wizard.log
        );
        let mut wizard = engine::SetupWizard::new(steps);
        wizard.cancel();
        assert!(wizard.cancelled && !wizard.finished);
    }

    #[test]
    fn batch13_agregat_12_form_166_field() {
        let Some(menus) = batch13_menus() else { return };
        assert_eq!(menus.len(), 3);
        for m in &menus {
            assert_eq!(m.group, "IP", "menu {} wajib grup IP", m.name);
            assert!(!m.nonpublic && m.tree_visible(false), "IP>{} tampil di pohon", m.name);
            assert_eq!(menu_key(m), format!("IP>{}", m.name));
        }
        // dhcp.jg juga memuat DHCPv6 grup IPv6 (Batch 35): nama menu
        // DHCP Client/Server/Relay bentrok antar grup, identitas
        // wajib grup+nama dan cakupan batch ini hanya grup IP.
        let Some(all) = descriptor_menus("dhcp.jg") else { return };
        let ip_names: Vec<&str> = all
            .iter()
            .filter(|m| m.group == "IP")
            .map(|m| m.name.as_str())
            .collect();
        assert_eq!(ip_names, vec!["DHCP Client", "DHCP Server", "DHCP Relay"]);
        assert!(all.iter().any(|m| m.group == "IPv6" && m.name == "DHCPv6 Client"));
        let forms: Vec<&Form> = menus.iter().flat_map(|m| m.forms.iter()).collect();
        assert_eq!(forms.len(), 12);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 166);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "DHCP Client", "DHCP Client Options", "DHCP", "DHCP Config",
                "DHCP Setup", "Networks", "Leases", "Options", "Option Sets",
                "Option Matcher", "Alerts", "DHCP Relay",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![29, 4, 28, 5, 8, 15, 47, 5, 2, 7, 5, 11]);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&10));
        assert_eq!(by_ty.get("item"), Some(&1));
        assert_eq!(by_ty.get("setup"), Some(&1));
        // Tidak ada form hide/nonpublic/ro/nonaddable/removable di
        // area ini: semua tab tampil, gerbang CRUD map terbuka.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch13_client0_dhcp_client_map_route_cond() {
        let Some(f) = form13("DHCP Client", 0) else { return };
        assert_form(&f, "DHCP Client", "map", 29, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Client");
        assert_eq!(form_path(&f), vec![43, 1]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "client");
        assert_eq!(tabs(&f), vec!["DHCP", "Advanced", "Status"]);
        assert_map_crud(&f);
        // Dinamis: Interface [20,0] ber-pred slot caps, DHCP Options
        // ke form Client Options batch ini [43,5], Routing Tables
        // ke [44,20]; pilihan dari router, bukan hardcode.
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![43, 5]));
        assert!(dynamic_paths(&f).contains(&vec![44, 20]));
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis dari router");
        assert_eq!(by_name(&f, "Use Peer DNS").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "Use Peer NTP").spec.default_canonical(), "yes");
        let route = by_name(&f, "Add Default Route");
        assert_eq!(route.spec.default_canonical(), "1");
        assert_eq!(field::display(&route.spec, "2"), "special classless");
        assert_eq!(field::parse(&route.spec, "special classless").unwrap(), "2");
        // Cond route: field on:'route' tampil hanya bila Add
        // Default Route bukan no (0).
        assert_eq!(conds(&f, &[("Add Default Route", "0")]).get("route"), Some(&false));
        assert_eq!(conds(&f, &[("Add Default Route", "1")]).get("route"), Some(&true));
        assert_eq!(conds(&f, &[("Add Default Route", "2")]).get("route"), Some(&true));
        // Id duplikat uf: Default Route Distance number + opt number
        // di tuple Routing Tables adalah satu nilai wire; default
        // kemunculan pertama (min 1) menang di defaults_map.
        let ufs: Vec<&Field> = f.fields.iter().filter(|x| x.id == "uf").collect();
        assert_eq!(ufs.len(), 2);
        assert_eq!(ufs[0].name, "Default Route Distance");
        assert_eq!(ufs[1].ty, "opt>number");
        assert_eq!(defaults_map(&f.fields).get("uf").map(String::as_str), Some("1"));
        assert_eq!(by_name(&f, "Routing Tables").spec.default_canonical(), "");
        assert_eq!(field::display(&by_id(&f, "u17").spec, "4294967295"), "default");
        assert!(by_id(&f, "u16").spec.options.is_empty(), "dinamis routing table");
        assert_eq!(field::display(&by_name(&f, "Check Gateway").spec, "3"), "bfd");
        // opt:1 number: kosong sah (belum diset), di luar maks ditolak.
        for (name, max) in [("VLAN Priority", 7), ("DSCP", 63)] {
            let x = by_name(&f, name);
            assert!(x.spec.optional && x.spec.max == Some(max), "{name}");
            assert_eq!(field::parse(&x.spec, "").unwrap(), "");
            assert!(field::parse(&x.spec, &(max + 1).to_string()).is_err(), "{name} maks");
        }
        assert_eq!(by_name(&f, "Script").ty, "script");
        // Status ro: IP Address network maskid u67, Status enm
        // statusbar, doit Release/Renew di dalam form map.
        let ip = by_name(&f, "IP Address");
        assert!(ip.read_only && ip.spec.optional);
        assert_eq!(
            field_node(&f.node, "u66").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u67")
        );
        assert_eq!(field::parse(&ip.spec, "192.168.88.10/24").unwrap(), "192.168.88.10/24");
        for name in ["Gateway", "DHCP Server", "Expires After", "Primary DNS"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
        }
        assert_eq!(by_name(&f, "CAPS Managers").ty, "multiipaddr");
        assert!(by_name(&f, "CAPS Managers").read_only);
        assert_eq!(field::display(&by_name(&f, "Status").spec, "3"), "bound");
        assert_eq!(field::parse(&by_name(&f, "Status").spec, "bound").unwrap(), "3");
        assert_doit_node(&f, "Release", 5);
        assert_doit_node(&f, "Renew", 4);
    }

    #[test]
    fn batch13_client1_options_map_preset() {
        let Some(f) = form13("DHCP Client", 1) else { return };
        assert_form(&f, "DHCP Client Options", "map", 4, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Client Option");
        assert_eq!(form_path(&f), vec![43, 5]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "option");
        assert_map_crud(&f);
        assert!(find_node(&f.node, "preset").is_some(), "node preset descriptor utuh");
        assert_eq!(by_name(&f, "Name").spec.min, Some(1));
        assert!(field::parse(&by_name(&f, "Name").spec, "").is_err());
        let code = by_name(&f, "Code");
        assert_eq!((code.spec.min, code.spec.max), (Some(1), Some(254)));
        assert!(field::parse(&code.spec, "0").is_err());
        assert!(field::parse(&code.spec, "255").is_err());
        assert_eq!(field::parse(&code.spec, "254").unwrap(), "254");
        assert!(by_name(&f, "Raw Value").read_only);
    }

    #[test]
    fn batch13_server0_dhcp_map_cond_set() {
        let Some(f) = form13("DHCP Server", 0) else { return };
        assert_form(&f, "DHCP", "map", 28, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Server");
        assert_eq!(form_path(&f), vec![23, 0]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "server");
        assert_eq!(tabs(&f), vec!["General", "Queues", "Script"]);
        assert_map_crud(&f);
        // Dinamis: Interface [20,0], Address Pool [84,2] (Pool
        // Batch 12), Option Set [23,9], Address List [20,34],
        // antrean [20,9] x2 (Insert/Parent).
        for path in [vec![20, 0], vec![84, 2], vec![23, 9], vec![20, 34]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        assert_eq!(dynamic_paths(&f).iter().filter(|p| **p == vec![20, 9]).count(), 2);
        let lease = by_name(&f, "Lease Time");
        assert_eq!(lease.spec.default_canonical(), "1800");
        assert_eq!(field::display(&lease.spec, "1800"), "30m");
        assert_eq!(field::parse(&lease.spec, "1h").unwrap(), "3600");
        // Interval berlabel statis: def sentinel tampil forever,
        // label lease time = 0; cond dynbootp hanya Bootp dynamic.
        let bootp = by_name(&f, "Bootp Lease Time");
        assert_eq!(bootp.spec.default_canonical(), "4294967295");
        assert_eq!(field::display(&bootp.spec, "4294967295"), "forever");
        assert_eq!(field::parse(&bootp.spec, "forever").unwrap(), "4294967295");
        assert_eq!(field::parse(&bootp.spec, "lease time").unwrap(), "0");
        assert_eq!(conds(&f, &[("Bootp Support", "2")]).get("dynbootp"), Some(&true));
        assert_eq!(conds(&f, &[("Bootp Support", "1")]).get("dynbootp"), Some(&false));
        // Address Pool defenum static-only=0 + dinamis pool.
        let pool = by_name(&f, "Address Pool");
        assert_eq!(pool.spec.def_option, Some(("0".into(), "static-only".into())));
        assert_eq!(field::display(&pool.spec, "0"), "static-only");
        assert_eq!(field::parse(&pool.spec, "static-only").unwrap(), "0");
        // Set bitmask: kunci descriptor adalah posisi bit.
        let ids = by_name(&f, "Dynamic Lease Identifiers");
        assert_eq!(ids.ty, "set");
        assert_eq!(field::display(&ids.spec, "0"), "(none)");
        assert_eq!(field::parse(&ids.spec, "MAC Address, Option 82").unwrap(), "5");
        assert_eq!(field::display(&ids.spec, "5"), "MAC Address, Option 82");
        // Option Set enm opt def sentinel tanpa label descriptor:
        // nilai wire mentah dipertahankan, tidak dikarang labelnya.
        let optset = by_name(&f, "DHCP Option Set");
        assert!(optset.spec.optional);
        assert_eq!(optset.spec.default_canonical(), "4294967295");
        assert_eq!(field::parse(&optset.spec, "").unwrap(), "");
        assert_eq!(by_name(&f, "Address List").ty, "multistring");
        assert_eq!(
            field::parse(&by_name(&f, "Address List").spec, "daftar-a,daftar-b").unwrap(),
            "daftar-a,daftar-b"
        );
        // Authoritative kunci jarang; Client MAC Limit sentinel opt.
        let auth = by_name(&f, "Authoritative");
        assert_eq!(field::display(&auth.spec, "65536"), "no");
        assert_eq!(field::parse(&auth.spec, "after 10s delay").unwrap(), "10");
        let limit = by_name(&f, "Client MAC Limit");
        assert!(limit.spec.optional);
        assert_eq!(limit.spec.default_canonical(), "4294967295");
        assert_eq!(field::parse(&limit.spec, "").unwrap(), "");
        assert_eq!(field::display(&by_name(&f, "Use RADIUS").spec, "2"), "accounting");
        // Cond adddns hidedynamicly: pred tidak dibalik, suffix
        // tampil hanya bila Add DNS Entries menyala.
        assert_eq!(
            conds(&f, &[("Add DNS Entries For Leases", "yes")]).get("adddns"),
            Some(&true)
        );
        assert_eq!(
            conds(&f, &[("Add DNS Entries For Leases", "no")]).get("adddns"),
            Some(&false)
        );
        let suffix = by_name(&f, "DNS Entry Suffix");
        assert_eq!((suffix.spec.min, suffix.spec.max), (Some(1), Some(64)));
        assert!(field::parse(&suffix.spec, "").is_err());
        // Insert Queue Before pair dinamis+statis first/bottom.
        let insert = by_name(&f, "Insert Queue Before");
        assert_eq!(field::display(&insert.spec, "0"), "first");
        assert_eq!(field::display(&insert.spec, "4294967295"), "bottom");
        assert_eq!(field::parse(&insert.spec, "bottom").unwrap(), "4294967295");
        assert!(by_name(&f, "Parent Queue").spec.optional);
        assert_eq!(by_name(&f, "Lease Script").ty, "script");
    }

    #[test]
    fn batch13_server1_config_item_union() {
        let Some(f) = form13("DHCP Server", 1) else { return };
        // Tanpa name, ber-title: judul dari title (pola Batch 11/12).
        assert_form(&f, "DHCP Config", "item", 5, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![23, 5]);
        assert_item(&f, "b3", "yes");
        // Interval berlabel statis immediately/never.
        let store = by_name(&f, "Store Leases On Disk");
        assert_eq!(field::display(&store.spec, "0"), "immediately");
        assert_eq!(field::parse(&store.spec, "never").unwrap(), "4294967295");
        assert_eq!(by_name(&f, "Interim Update").ty, "interval");
        // Radius Password union single: anak enm b4 (Empty/Same As
        // User) + string s5 min 1 sama-sama field wire terkumpul;
        // union-nya sendiri tanpa id bukan field inventaris.
        let union = find_node(&f.node, "union").expect("union Radius Password");
        assert_eq!(union.get("name").and_then(|n| n.as_str()), Some("Radius Password"));
        assert!(desc::node_flag(union, "single"));
        assert_eq!(field::display(&by_id(&f, "b4").spec, "1"), "Same As User");
        assert_eq!(by_id(&f, "s5").ty, "string");
        assert_eq!(by_id(&f, "s5").spec.min, Some(1));
    }

    #[test]
    fn batch13_server2_setup_wizard() {
        let Some(f) = form13("DHCP Server", 2) else { return };
        assert_form(&f, "DHCP Setup", "setup", 8, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        // Path sama dengan form DHCP map [23,0]: wizard membuat
        // objek yang sama, identitas form tetap judul+tipe.
        assert_eq!(form_path(&f), vec![23, 0]);
        let Some(map) = form13("DHCP Server", 0) else { return };
        assert_eq!(form_path(&map), form_path(&f));
        assert_ne!(map.ty, f.ty);
        assert_eq!(
            tabs(&f),
            vec![
                "Select interface to run DHCP server on",
                "Select network for DHCP addresses",
                "Select gateway for given network",
                "If this is remote network, enter address of DHCP relay",
                "Select pool of ip addresses given out by DHCP server",
                "Select whether the DHCP server sends DNS servers to clients",
                "Select DNS servers (leave empty to use servers from DNS settings)",
                "Select lease time",
            ]
        );
        assert_setup(&f);
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        let space = by_name(&f, "DHCP Address Space");
        assert_eq!(space.ty, "network");
        assert_eq!(
            field_node(&f.node, "u15").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u16")
        );
        assert_eq!(
            field::parse(&space.spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert!(by_name(&f, "DHCP Relay").spec.optional);
        // Addresses to Give Out multinetwork min 1 beranak network
        // range: rentang a-b sah, kosong ditolak min elemen.
        let give = by_name(&f, "Addresses to Give Out");
        assert_eq!(give.ty, "multinetwork");
        assert_eq!(give.spec.min, Some(1));
        assert_eq!(
            field::parse(&give.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        assert!(field::parse(&give.spec, "").is_err());
        assert_eq!(by_name(&f, "Send DNS").ty, "bool");
        assert_eq!(by_name(&f, "DNS Servers").ty, "multiipaddr");
        assert_eq!(by_name(&f, "Lease Time").spec.default_canonical(), "1800");
    }

    #[test]
    fn batch13_server3_networks_map_cond() {
        let Some(f) = form13("DHCP Server", 3) else { return };
        assert_form(&f, "Networks", "map", 15, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Network");
        assert_eq!(form_path(&f), vec![23, 2]);
        assert_eq!(node_str(&f, "nameval"), "Address");
        assert_map_crud(&f);
        assert!(dynamic_paths(&f).contains(&vec![23, 6]));
        assert!(dynamic_paths(&f).contains(&vec![23, 9]));
        let addr = by_name(&f, "Address");
        assert_eq!(addr.ty, "network");
        assert_eq!(
            field_node(&f.node, "u1").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u2")
        );
        // Gateway multiipaddr maks 2 elemen.
        let gw = by_name(&f, "Gateway");
        assert_eq!(gw.spec.max, Some(2));
        assert_eq!(
            field::parse(&gw.spec, "192.168.88.1,192.168.88.2").unwrap(),
            "192.168.88.1,192.168.88.2"
        );
        assert!(field::parse(&gw.spec, "192.168.88.1,192.168.88.2,192.168.88.3").is_err());
        // Netmask opt: tampil dotted, parse prefix/dotted identik.
        let mask = by_name(&f, "Netmask");
        assert!(mask.spec.optional);
        assert_eq!(field::display(&mask.spec, "24"), "255.255.255.0");
        assert_eq!(field::parse(&mask.spec, "255.255.255.0").unwrap(), "24");
        assert_eq!(field::parse(&mask.spec, "").unwrap(), "");
        // Cond nndns/nnntp hidedynamicly: server tampil hanya bila
        // No DNS/No NTP mati (pred bool 0, tidak dibalik).
        assert_eq!(conds(&f, &[("No DNS", "no")]).get("nndns"), Some(&true));
        assert_eq!(conds(&f, &[("No DNS", "yes")]).get("nndns"), Some(&false));
        assert_eq!(conds(&f, &[("No NTP", "no")]).get("nnntp"), Some(&true));
        assert_eq!(conds(&f, &[("No NTP", "yes")]).get("nnntp"), Some(&false));
        for name in ["DNS Servers", "WINS Servers", "NTP Servers", "CAPS Managers"] {
            assert_eq!(by_name(&f, name).ty, "multiipaddr", "{name}");
        }
        // Next Server opt ber-id bf + anak ipaddr u7 tanpa nama:
        // dua field wire terpisah (pola ARP Batch 12).
        assert_eq!(by_id(&f, "bf").ty, "opt-bool");
        assert_eq!(by_id(&f, "bf").name, "Next Server");
        assert_eq!(by_id(&f, "u7").ty, "ipaddr");
        assert!(by_name(&f, "Boot File Name").spec.optional);
        assert_eq!(by_name(&f, "DHCP Options").ty, "multinumber");
    }

    #[test]
    fn batch13_server4_leases_map_cond_dynamic() {
        let Some(f) = form13("DHCP Server", 4) else { return };
        assert_form(&f, "Leases", "map", 47, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Lease");
        assert_eq!(form_path(&f), vec![23, 1]);
        assert_eq!(node_num(&f, "refetchonchange"), Some(1));
        // nameval objek concat Address + Active Address.
        let nameval = f.node.get("nameval").expect("nameval Leases");
        assert_eq!(nameval.get("type").and_then(|t| t.as_str()), Some("concat"));
        assert_eq!(nameval.get("first").and_then(|t| t.as_str()), Some("Address"));
        assert_eq!(nameval.get("second").and_then(|t| t.as_str()), Some("Active Address"));
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some(", "));
        assert_eq!(tabs(&f), vec!["General", "Active"]);
        assert_eq!(contextmenus(&f), vec!["Ping"]);
        assert_map_crud(&f);
        for path in [vec![84, 2], vec![23, 0], vec![23, 6], vec![23, 9], vec![20, 34], vec![20, 10]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        assert_eq!(dynamic_paths(&f).iter().filter(|p| **p == vec![20, 9]).count(), 2);
        // Cond stat/rostat/dyn atas slot dynamic: lease statis
        // (dynamic=no) membuka field stat + rostat; lease dinamis
        // menyembunyikan stat, rostat jadi makero, Make Static
        // (on dyn) tampil. Slot belum diketahui = semua tampil.
        let c = conds(&f, &[("dynamic", "no")]);
        assert_eq!(c.get("stat"), Some(&true));
        assert_eq!(c.get("rostat"), Some(&true));
        assert_eq!(c.get("dyn"), Some(&false));
        let c = conds(&f, &[("dynamic", "yes")]);
        assert_eq!(c.get("stat"), Some(&false));
        assert_eq!(c.get("rostat"), Some(&false));
        assert_eq!(c.get("dyn"), Some(&true));
        assert!(cond::collect_makero_conds(&f.node).contains("rostat"));
        // Address union single on rostat: ipaddr u65 + enm pool
        // u7a dinamis [84,2] sama-sama terkumpul.
        assert_eq!(by_id(&f, "u65").ty, "ipaddr");
        assert_eq!(by_id(&f, "u7a").ty, "enm");
        assert!(by_id(&f, "u7a").spec.options.is_empty(), "dinamis pool");
        assert_eq!(
            field::parse(&by_name(&f, "MAC Address").spec, "aa-bb-cc-dd-ee-ff").unwrap(),
            "AA:BB:CC:DD:EE:FF"
        );
        // Circuit/Remote ID raw opt: hex kanonik huruf besar.
        for id in ["r9d", "r9e"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "raw");
            assert!(x.spec.optional);
            assert_eq!(field::parse(&x.spec, "de ad:be-ef").unwrap(), "DEADBEEF");
            assert!(field::parse(&x.spec, "XYZ").is_err());
        }
        // Server defenum all=0 + dinamis [23,0].
        let server = by_name(&f, "Server");
        assert_eq!(server.spec.def_option, Some(("0".into(), "all".into())));
        assert_eq!(field::display(&server.spec, "0"), "all");
        // Routes multi tuple addr req: contoh tuple utuh sah,
        // multi-nya sendiri ber-default kosong.
        let routes = by_name(&f, "Routes");
        assert_eq!(routes.ty, "multi");
        assert_eq!(routes.spec.default_canonical(), "");
        assert_eq!(by_id(&f, "m94").spec.allow, "4v/");
        assert_eq!(by_id(&f, "m95").spec.allow, "4iv");
        assert_eq!(by_id(&f, "u96").ty, "opt>number");
        // opt ber-id beranak bool/enm: bool pengaktif + nilai anak
        // terpisah, default anak descriptor dipertahankan.
        assert_eq!(by_id(&f, "b8a").ty, "opt-bool");
        assert_eq!(by_id(&f, "b83").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "b88").ty, "opt-bool");
        assert_eq!(field::display(&by_id(&f, "u80").spec, "4294967295"), "bottom");
        assert_eq!(by_id(&f, "b89").ty, "opt-bool");
        assert_eq!(field::display(&by_id(&f, "u12").spec, "0"), "none");
        assert_eq!(by_id(&f, "b87").ty, "opt-bool");
        assert!(by_id(&f, "u86").spec.options.is_empty(), "dinamis queue type");
        // Tab Active mayoritas ro; lookup Bridge Port tanpa id
        // bukan field inventaris, node-nya utuh untuk renderer.
        for name in ["Active Address", "Active MAC Address", "Active Host Name", "Expires After"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
        }
        let lookup = find_node(&f.node, "lookup").expect("lookup Bridge Port");
        assert_eq!(lookup.get("name").and_then(|n| n.as_str()), Some("Bridge Port"));
        assert_eq!(lookup.get("src").and_then(|n| n.as_str()), Some("Active MAC Address"));
        assert_eq!(lookup.get("val").and_then(|n| n.as_str()), Some("Interface"));
        // Last Seen age berlabel sometime/never.
        let seen = by_name(&f, "Last Seen");
        assert_eq!(field::display(&seen.spec, "4294967295"), "never");
        assert_eq!(field::parse(&seen.spec, "sometime").unwrap(), "4294967294");
        assert_eq!(field::display(&by_name(&f, "Status").spec, "4"), "bound");
        // Id duplikat b7e: Block Access bool + blocked flag hint B,
        // satu nilai wire, default pertama menang.
        assert_eq!(defaults_map(&f.fields).get("b7e").map(String::as_str), Some("no"));
        assert_eq!(by_name(&f, "Block Access").ty, "bool");
        assert_eq!(by_name(&f, "blocked").ty, "flag");
        assert_eq!(by_name(&f, "blocked").spec.hint, "B");
        assert_eq!(by_name(&f, "radius").spec.hint, "R");
        assert_doit_node(&f, "Make Static", 3);
        assert_doit_node(&f, "Send Reconfigure", 4);
        assert_doit_node(&f, "Check Status", 2);
    }

    #[test]
    fn batch13_server5_options_map() {
        let Some(f) = form13("DHCP Server", 5) else { return };
        assert_form(&f, "Options", "map", 5, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Option");
        assert_eq!(form_path(&f), vec![23, 6]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "option");
        assert_eq!(node_num(&f, "refetchonchange"), Some(1));
        assert_map_crud(&f);
        let code = by_name(&f, "Code");
        assert_eq!(code.spec.default_canonical(), "1");
        assert_eq!((code.spec.min, code.spec.max), (Some(1), Some(254)));
        assert!(field::parse(&code.spec, "255").is_err());
        assert_eq!(by_name(&f, "Force").ty, "bool");
        assert!(by_name(&f, "Raw Value").read_only);
    }

    #[test]
    fn batch13_server6_option_sets_map() {
        let Some(f) = form13("DHCP Server", 6) else { return };
        assert_form(&f, "Option Sets", "map", 2, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Option Set");
        assert_eq!(form_path(&f), vec![23, 9]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "set");
        assert_map_crud(&f);
        // Options multinumber dinamis ke form Options [23,6].
        assert!(dynamic_paths(&f).contains(&vec![23, 6]));
        let options = by_name(&f, "Options");
        assert_eq!(options.ty, "multinumber");
        assert_eq!(field::parse(&options.spec, "1, 2").unwrap(), "1,2");
    }

    #[test]
    fn batch13_server7_option_matcher_map() {
        let Some(f) = form13("DHCP Server", 7) else { return };
        assert_form(&f, "Option Matcher", "map", 7, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Option Matcher");
        assert_eq!(form_path(&f), vec![23, 13]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "match");
        assert_map_crud(&f);
        for path in [vec![23, 0], vec![84, 2], vec![23, 9]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        // Server defenum all=sentinel (beda Leases all=0): defid
        // descriptor dipertahankan apa adanya per form.
        let server = by_name(&f, "Server");
        assert_eq!(
            server.spec.def_option,
            Some(("4294967295".into(), "all".into()))
        );
        assert_eq!(field::display(&server.spec, "4294967295"), "all");
        assert_eq!(field::parse(&server.spec, "all").unwrap(), "4294967295");
        assert_eq!(
            by_name(&f, "Address Pool").spec.def_option,
            Some(("0".into(), "static-only".into()))
        );
        assert!(by_name(&f, "Option Set").spec.optional);
        let code = by_name(&f, "Code");
        assert_eq!(code.spec.default_canonical(), "1");
        assert!(field::parse(&code.spec, "0").is_err());
        assert_eq!(field::display(&by_name(&f, "Matching Type").spec, "1"), "substring");
        assert_eq!(field::parse(&by_name(&f, "Matching Type").spec, "exact").unwrap(), "0");
    }

    #[test]
    fn batch13_server8_alerts_map_multiraw_mac() {
        let Some(f) = form13("DHCP Server", 8) else { return };
        assert_form(&f, "Alerts", "map", 5, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Alert");
        assert_eq!(form_path(&f), vec![43, 3]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_map_crud(&f);
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        // multiraw beranak macaddr: elemen MAC, bukan hex raw —
        // default contoh anak MAC valid round-trip (fix generik
        // Batch 13 di field.rs), hex polos ditolak.
        for name in ["Valid Servers", "Unknown Servers"] {
            let x = by_name(&f, name);
            assert_eq!(x.ty, "multiraw", "{name}");
            assert_eq!(x.spec.default_canonical(), "00:00:00:00:00:00", "{name}");
            assert_eq!(
                field::parse(&x.spec, "aa:bb:cc:dd:ee:ff,11:22:33:44:55:66").unwrap(),
                "AA:BB:CC:DD:EE:FF,11:22:33:44:55:66",
                "{name}"
            );
            assert!(field::parse(&x.spec, "DEADBEEF").is_err(), "{name} bukan hex raw");
        }
        assert!(by_name(&f, "Unknown Servers").read_only);
        assert!(by_name(&f, "Unknown Servers").spec.optional);
        let timeout = by_name(&f, "Alert Timeout");
        assert!(timeout.spec.optional);
        assert_eq!(timeout.spec.default_canonical(), "3600");
        assert_eq!(field::display(&timeout.spec, "3600"), "1h");
        assert_eq!(by_name(&f, "On Alert").ty, "script");
        assert_doit_node(&f, "Reset Alert", 1);
    }

    #[test]
    fn batch13_relay0_dhcp_relay_map_status() {
        let Some(f) = form13("DHCP Relay", 0) else { return };
        assert_form(&f, "DHCP Relay", "map", 11, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DHCP Relay");
        assert_eq!(form_path(&f), vec![23, 4]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "prefix"), "relay");
        assert_eq!(tabs(&f), vec!["General", "Status"]);
        assert_map_crud(&f);
        // Dinamis Interface [20,0] + DHCP Server VRF [20,101]
        // (form VRF Batch 12).
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 101]));
        assert!(by_name(&f, "DHCP Server VRF").spec.options.is_empty(), "dinamis VRF");
        // DHCP Server multiipaddr min 1 maks 10 beranak ipaddr
        // zeroinvalid: kosong dan 0.0.0.0 ditolak, 11 elemen ditolak.
        let servers = by_name(&f, "DHCP Server");
        assert_eq!(servers.ty, "multiipaddr");
        assert_eq!((servers.spec.min, servers.spec.max), (Some(1), Some(10)));
        assert_eq!(
            field::parse(&servers.spec, "192.168.88.1,192.168.88.2").unwrap(),
            "192.168.88.1,192.168.88.2"
        );
        assert!(field::parse(&servers.spec, "").is_err());
        assert!(field::parse(&servers.spec, "0.0.0.0").is_err(), "zeroinvalid anak");
        let eleven = (1..=11)
            .map(|i| format!("192.168.88.{i}"))
            .collect::<Vec<_>>()
            .join(",");
        assert!(field::parse(&servers.spec, &eleven).is_err(), "maks 10 elemen");
        assert!(by_name(&f, "Delay Threshold").spec.optional);
        assert!(by_name(&f, "Local Address").spec.optional);
        // Cond addrelayinfo: Remote ID tampil hanya bila menyala.
        assert_eq!(conds(&f, &[("Add Relay Info", "yes")]).get("addrelayinfo"), Some(&true));
        assert_eq!(conds(&f, &[("Add Relay Info", "no")]).get("addrelayinfo"), Some(&false));
        // Node status beranak Requests/Responses ro terkumpul.
        assert!(find_node(&f.node, "status").is_some());
        for name in ["Requests", "Responses"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
            assert_eq!(by_name(&f, name).ty, "number", "{name}");
        }
        assert_doit_node(&f, "Reset Counters", 1);
        let reset = find_node(&f.node, "doit").expect("doit Reset Counters");
        assert!(desc::node_flag(reset, "global"), "doit global descriptor utuh");
    }

    // ================= Batch 14: IP DNS/Neighbors/Services/SNMP/TFTP =================
    // Fixture descriptor nyata 7.25.2 (`roteros.jg`, grup IP) + engine
    // mock lokal. Belum router nyata: tidak ada login/nilai perangkat
    // di test ini; Neighbors IPv6 grup IPv6 bukan cakupan batch.

    /// Lima menu Batch 14 persis urutan BATCH-PLAN, semua grup IP.
    fn batch14_menus() -> Option<Vec<Menu>> {
        ["DNS", "Neighbors", "Services", "SNMP", "TFTP"]
            .iter()
            .map(|name| descriptor_menu_group("roteros.jg", "IP", name))
            .collect()
    }

    fn form14(menu: &str, idx: usize) -> Option<Form> {
        descriptor_menu_group("roteros.jg", "IP", menu).map(|m| m.forms[idx].clone())
    }

    #[test]
    fn batch14_agregat_15_form_195_field() {
        let Some(menus) = batch14_menus() else { return };
        assert_eq!(menus.len(), 5);
        for m in &menus {
            assert_eq!(m.group, "IP", "menu {} wajib grup IP", m.name);
            assert!(!m.nonpublic && m.tree_visible(false), "IP>{} tampil di pohon", m.name);
            assert_eq!(menu_key(m), format!("IP>{}", m.name));
        }
        // Nama Neighbors/Services bentrok antar grup/file (IPv6
        // Neighbors, Dude Services): identitas wajib grup+nama dan
        // cakupan batch ini hanya grup IP di roteros.jg.
        let Some(all) = descriptor_menus("roteros.jg") else { return };
        assert_eq!(
            all.iter().filter(|m| m.name == "Neighbors").count(),
            1,
            "di roteros.jg hanya IP>Neighbors"
        );
        let forms: Vec<&Form> = menus.iter().flat_map(|m| m.forms.iter()).collect();
        assert_eq!(forms.len(), 15);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 195);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Settings", "Static", "Cache", "Adlist", "Forwarders",
                "Neighbors", "Discovery Settings", "LLDP",
                "Services", "Web Server",
                "SNMP Settings", "Communities", "Trap Generators",
                "TFTP Rules", "Settings",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![19, 30, 15, 7, 4, 19, 20, 15, 17, 11, 16, 12, 1, 8, 1]);
        let mut by_ty: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &forms {
            *by_ty.entry(f.ty.as_str()).or_default() += 1;
        }
        assert_eq!(by_ty.get("map"), Some(&10));
        assert_eq!(by_ty.get("item"), Some(&5));
        // Satu hide+nonpublic (Trap Generators), empat ro (Cache,
        // Neighbors, LLDP, Trap Generators), satu nonaddable
        // (Services), nol removable.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 4);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Judul Settings muncul dua kali di batch ini (DNS/TFTP):
        // identitas form wajib grup+menu+judul.
        assert_eq!(titles.iter().filter(|t| **t == "Settings").count(), 2);
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch14_dns0_settings_item_doh_cond() {
        let Some(f) = form14("DNS", 0) else { return };
        assert_form(&f, "Settings", "item", 19, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DNS Settings");
        assert_eq!(form_path(&f), vec![14, 2]);
        assert_eq!(node_num(&f, "autorefresh"), Some(3000));
        assert_eq!(tabs(&f), vec!["Umum"]);
        assert_item(&f, "b3", "yes");
        // Dinamis mDNS interface [20,0] + VRF [20,101] (Batch 12).
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(dynamic_paths(&f).contains(&vec![20, 101]));
        assert!(by_name(&f, "VRF").spec.options.is_empty(), "dinamis dari router");
        // Servers multi beranak addr allow 46v: v4/v6/nama sah,
        // prefix ditolak (tidak ada '/' di allow).
        let servers = by_name(&f, "Servers");
        assert_eq!(servers.ty, "multi");
        assert_eq!(servers.spec.children[0].allow, "46v");
        assert_eq!(
            field::parse(&servers.spec, "192.168.88.1,2001:db8::53").unwrap(),
            "192.168.88.1,2001:db8::53"
        );
        assert!(field::parse(&servers.spec, "dns.example").is_ok());
        assert!(field::parse(&servers.spec, "192.168.88.0/24").is_err());
        assert!(by_name(&f, "Dynamic Servers").read_only);
        // Cond doh: field DoH tampil hanya bila Use DoH Server
        // terisi (pred not string kosong, hidedynamicly tidak
        // membalik pred).
        assert_eq!(conds(&f, &[("Use DoH Server", "")]).get("doh"), Some(&false));
        assert_eq!(
            conds(&f, &[("Use DoH Server", "https://dns.example/dns-query")]).get("doh"),
            Some(&true)
        );
        assert!(by_name(&f, "Use DoH Server").spec.optional);
        // fixedpoint skala 1000: tampil 3 desimal, wire mentah.
        let timeout = by_name(&f, "DoH Timeout");
        assert_eq!(timeout.ty, "fixedpoint");
        assert_eq!(field::parse(&timeout.spec, "1.5").unwrap(), "1500");
        assert_eq!(field::display(&timeout.spec, "1500"), "1.500");
        assert_eq!(by_name(&f, "Query Server Timeout").ty, "fixedpoint");
        // mDNS multinumber dinamis interface; batas number inti.
        let mdns = by_name(&f, "mDNS Repeater Interfaces");
        assert_eq!(mdns.ty, "multinumber");
        assert_eq!(field::parse(&mdns.spec, "1,2").unwrap(), "1,2");
        let udp = by_name(&f, "Max UDP Packet Size");
        assert_eq!(udp.spec.default_canonical(), "4096");
        assert_eq!((udp.spec.min, udp.spec.max), (Some(50), Some(65507)));
        assert!(field::parse(&udp.spec, "49").is_err());
        assert_eq!(by_name(&f, "Cache Size").spec.default_canonical(), "2048");
        assert_eq!(by_name(&f, "Cache Size").spec.min, Some(64));
        assert_eq!(by_name(&f, "Cache Max TTL").ty, "interval");
        assert!(by_name(&f, "Cache Used").read_only);
        assert!(by_name(&f, "Address List Extra Time").spec.optional);
    }

    #[test]
    fn batch14_dns1_static_deck_type() {
        let Some(f) = form14("DNS", 1) else { return };
        assert_form(&f, "Static", "map", 30, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DNS Static Entry");
        assert_eq!(form_path(&f), vec![14, 3]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "fulltitle"), "DNS Static");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_map_crud(&f);
        // Type enm berkunci jarang termasuk FWD/NXDOMAIN 65280/65281.
        let ty = by_name(&f, "Type");
        assert_eq!(ty.spec.default_canonical(), "1");
        assert_eq!(field::display(&ty.spec, "1"), "A");
        assert_eq!(field::display(&ty.spec, "65280"), "FWD");
        assert_eq!(field::parse(&ty.spec, "NXDOMAIN").unwrap(), "65281");
        assert!(field::parse(&ty.spec, "3").is_err(), "kunci 3 tidak ada di Static");
        // Deck selon Type: pane per nilai Type, NXDOMAIN tanpa pane
        // (tidak ada field nilai), FWD pane union Forward To.
        let deck = find_node(&f.node, "deck").expect("deck Static");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Type"));
        let panes = deck.get("panes").and_then(|p| p.as_array()).unwrap();
        let vals: Vec<i64> = panes
            .iter()
            .filter_map(|p| p.get("vals").and_then(|v| v.as_array()))
            .filter_map(|a| a.first())
            .filter_map(|v| match v {
                Jg::Num(n) => Some(*n as i64),
                _ => None,
            })
            .collect();
        assert_eq!(vals, vec![1, 28, 2, 5, 15, 16, 33, 65280]);
        assert!(!vals.contains(&65281), "NXDOMAIN tanpa pane nilai");
        // Cond notfwd: TTL sembunyi hanya untuk FWD.
        assert_eq!(conds(&f, &[("Type", "1")]).get("notfwd"), Some(&true));
        assert_eq!(conds(&f, &[("Type", "65280")]).get("notfwd"), Some(&false));
        assert_eq!(conds(&f, &[("Type", "65281")]).get("notfwd"), Some(&true));
        assert_eq!(by_name(&f, "TTL").spec.default_canonical(), "86400");
        // Id duplikat deck (bisa diedit) vs union Value
        // ro/nonpublic/opt: satu nilai wire, default pertama
        // (deck) menang; kemunculan Value tetap terkumpul.
        let u5: Vec<&Field> = f.fields.iter().filter(|x| x.id == "u5").collect();
        assert_eq!(u5.len(), 2);
        assert_eq!(u5[0].name, "Address");
        assert!(!u5[0].read_only);
        assert!(u5[1].read_only && u5[1].spec.optional);
        assert_eq!(
            defaults_map(&f.fields).get("u5").map(String::as_str),
            Some("192.168.88.1"),
            "default deck Address, bukan contoh kosong union Value"
        );
        // zeroinvalid Address/IPv6; min string pane NS/CName/dst.
        assert!(field::parse(&by_name(&f, "Address").spec, "0.0.0.0").is_err());
        assert!(field::parse(&by_name(&f, "IPv6 Address").spec, "::").is_err());
        for name in ["NS", "CName", "MX Exchange", "Srv. Target"] {
            assert_eq!(by_name(&f, name).spec.min, Some(1), "{name}");
            assert!(field::parse(&by_name(&f, name).spec, "").is_err(), "{name} min 1");
        }
        assert_eq!(by_name(&f, "MX Preference").spec.max, Some(65535));
        // Forward To union opt single: anak ip/ip6/enm dinamis
        // Forwarders [14,6]/string sama-sama terkumpul.
        assert!(dynamic_paths(&f).contains(&vec![14, 6]));
        assert_eq!(
            dynamic_paths(&f).iter().filter(|p| **p == vec![14, 6]).count(),
            2,
            "deck FWD + union Value"
        );
        assert!(by_id(&f, "u25").spec.options.is_empty(), "dinamis Forwarders");
        assert!(by_id(&f, "u20").spec.optional && by_id(&f, "a21").spec.optional);
        assert!(by_name(&f, "Match Subdomain").ty == "bool");
        assert!(by_name(&f, "Address List").spec.optional);
    }

    #[test]
    fn batch14_dns2_cache_ro_doit_global() {
        let Some(f) = form14("DNS", 2) else { return };
        // Form ro utuh: tambah/hapus/edit tertutup, tapi doit
        // global Flush Cache tetap ada di descriptor.
        assert_form(&f, "Cache", "map", 15, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "DNS Entry");
        assert_eq!(form_path(&f), vec![14, 1]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_num(&f, "autorefresh"), Some(3000));
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert_doit_node(&f, "Flush Cache", 1);
        let flush = find_node(&f.node, "doit").expect("doit Flush Cache");
        assert!(desc::node_flag(flush, "global"), "doit global descriptor utuh");
        // Type enm opt ro berkunci jarang; Data union ro beranak
        // ip/ip6/string/number tanpa nama sama-sama terkumpul.
        let ty = by_name(&f, "Type");
        assert!(ty.read_only && ty.spec.optional);
        assert_eq!(field::display(&ty.spec, "33"), "SRV");
        assert!(find_node(&f.node, "union").is_some(), "union Data utuh");
        for id in ["u5", "a13", "s6", "u9", "sa", "u1b", "s1c", "sb"] {
            assert!(by_id(&f, id).read_only, "{id} ro dari union Data");
        }
        // TTL age ro; flag static/negative hint S/N.
        let ttl = by_name(&f, "TTL");
        assert_eq!(ttl.ty, "age");
        assert!(ttl.read_only);
        assert_eq!(field::display(&ttl.spec, "3600"), "1h");
        assert_eq!(field::parse(&ttl.spec, "1h").unwrap(), "3600");
        assert_eq!(by_name(&f, "static").spec.hint, "S");
        assert_eq!(by_name(&f, "negative").spec.hint, "N");
    }

    #[test]
    fn batch14_dns3_adlist_supportmsgid_cond() {
        let Some(f) = form14("DNS", 3) else { return };
        assert_form(&f, "Adlist", "map", 7, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "DNS Adlist Entry");
        assert_eq!(form_path(&f), vec![14, 5]);
        assert_eq!(node_num(&f, "autorefresh"), Some(3000));
        assert_map_crud(&f);
        // Id duplikat s1: Old File [72] vs File [72,5] satu nilai
        // wire, dipilih cond supportmsgid — caps belum diketahui
        // (support_msgs_known=true) menampilkan File baru.
        let s1: Vec<&Field> = f.fields.iter().filter(|x| x.id == "s1").collect();
        assert_eq!(s1.len(), 2);
        assert_eq!(s1[0].name, "Old File");
        assert_eq!(s1[1].name, "File");
        assert!(s1.iter().all(|x| x.spec.optional));
        assert!(dynamic_paths(&f).contains(&vec![72]));
        assert!(dynamic_paths(&f).contains(&vec![72, 5]));
        let c = cond::collect_conds(&f.node, &HashMap::new(), &DeviceCaps::default());
        assert_eq!(c.get("newfileman"), Some(&true));
        assert_eq!(c.get("oldfileman"), Some(&false));
        let mut caps = DeviceCaps::default();
        caps.support_msgs_known = false;
        let c = cond::collect_conds(&f.node, &HashMap::new(), &caps);
        assert_eq!(c.get("newfileman"), Some(&false));
        assert_eq!(c.get("oldfileman"), Some(&true));
        // Doit Pause global + Reload per baris.
        assert_doit_node(&f, "Pause", 1);
        assert_doit_node(&f, "Reload", 2);
        assert!(by_name(&f, "URL").spec.optional);
        assert_eq!(by_name(&f, "SSL Verify").ty, "bool");
        for name in ["Match Count", "Name Count"] {
            assert!(by_name(&f, name).read_only, "{name} ro");
            assert_eq!(by_name(&f, name).ty, "integer");
        }
        assert_eq!(by_name(&f, "Pause Duration").ty, "interval");
    }

    #[test]
    fn batch14_dns4_forwarders_map() {
        let Some(f) = form14("DNS", 4) else { return };
        assert_form(&f, "Forwarders", "map", 4, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Forwarders");
        assert_eq!(form_path(&f), vec![14, 6]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_map_crud(&f);
        // Name id sfe0010 sama dengan VRF Name Batch 12, beda form.
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_eq!(by_name(&f, "Name").spec.min, Some(1));
        // DNS Servers multi addr allow 46D: v4/v6/domain sah.
        let servers = by_name(&f, "DNS Servers");
        assert_eq!(servers.spec.children[0].allow, "46D");
        assert!(field::parse(&servers.spec, "192.168.88.1").is_ok());
        assert!(field::parse(&servers.spec, "2001:db8::53").is_ok());
        assert!(field::parse(&servers.spec, "dns.example").is_ok());
        assert!(field::parse(&servers.spec, "192.168.88.0/24").is_err());
        assert_eq!(by_name(&f, "DoH Servers").ty, "multistring");
        assert_eq!(by_name(&f, "Verify DoH Certificate").ty, "bool");
    }

    #[test]
    fn batch14_neighbors0_neighbors_ro_unpacking_holes() {
        let Some(f) = form14("Neighbors", 0) else { return };
        assert_form(&f, "Neighbors", "map", 19, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "Neighbour");
        assert_eq!(form_path(&f), vec![10, 1]);
        assert_eq!(node_str(&f, "nameval"), "MAC Address");
        assert_eq!(node_str(&f, "alias"), "Identity");
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(
            contextmenus(&f),
            vec!["Ping", "MAC Ping", "Telnet", "MAC Telnet", "Torch"]
        );
        assert_map_crud(&f);
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis dari router");
        assert!(by_name(&f, "IP Address").read_only && by_name(&f, "IP Address").spec.optional);
        assert_eq!(
            field::parse(&by_name(&f, "MAC Address").spec, "aa-bb-cc-dd-ee-ff").unwrap(),
            "AA:BB:CC:DD:EE:FF"
        );
        // Version tipe sendiri; teks bukan versi ditolak.
        let version = by_name(&f, "Version");
        assert_eq!(version.ty, "version");
        assert_eq!(field::parse(&version.spec, "7.25.2").unwrap(), "7.25.2");
        assert!(field::parse(&version.spec, "tujuh").is_err());
        // Unpacking enm berlabel kosong ganda (lubang 2/4/5/6):
        // tampil nilai wire-nya, input kosong ditolak, semua nilai
        // round-trip — fix generik Batch 14 di field.rs.
        let unpack = by_name(&f, "Unpacking");
        assert_eq!(unpack.spec.options.len(), 8);
        assert_eq!(field::display(&unpack.spec, "0"), "none");
        assert_eq!(field::display(&unpack.spec, "3"), "uncompress headers");
        for wire in ["2", "4", "5", "6"] {
            assert_eq!(field::display(&unpack.spec, wire), wire, "lubang {wire}");
            assert_eq!(field::parse(&unpack.spec, wire).unwrap(), wire);
            field::validate(&unpack.spec, wire).unwrap();
        }
        assert!(field::parse(&unpack.spec, "").is_err(), "kosong bukan lubang pertama");
        // Discovered By set bitmask CDP/LLDP/MNDP.
        let discovered = by_name(&f, "Discovered By");
        assert_eq!(discovered.ty, "set");
        assert_eq!(field::display(&discovered.spec, "0"), "(none)");
        assert_eq!(field::display(&discovered.spec, "5"), "CDP, MNDP");
        assert_eq!(field::parse(&discovered.spec, "CDP, MNDP").unwrap(), "5");
        // System Caps multibits beranak enm: label <-> daftar kunci.
        for name in ["System Caps", "System Caps Enabled"] {
            let caps = by_name(&f, name);
            assert_eq!(caps.ty, "multibits", "{name}");
            assert_eq!(field::parse(&caps.spec, "bridge,router").unwrap(), "2,4", "{name}");
            assert_eq!(field::display(&caps.spec, "2,4"), "bridge, router", "{name}");
        }
        assert_eq!(by_name(&f, "Running").ty, "multistring");
        assert!(by_name(&f, "Running").spec.optional);
        assert_eq!(by_name(&f, "Uptime").ty, "interval");
    }

    #[test]
    fn batch14_neighbors1_discovery_settings_item_cond() {
        let Some(f) = form14("Neighbors", 1) else { return };
        // Tanpa name, ber-title; path [20,17] sama dengan IP
        // Settings Batch 12 — identitas grup+menu+judul.
        assert_form(&f, "Discovery Settings", "item", 20, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 17]);
        let Some(ip_settings) = form12("Settings", 0) else { return };
        assert_eq!(form_path(&ip_settings), form_path(&f));
        assert_ne!(ip_settings.title, f.title);
        assert_item(&f, "b50", "yes");
        // Empat bool caps nonpublic+ro penentu cond has*.
        for name in ["haspoeout", "isattiny", "haspoein", "hascrsprestera"] {
            let x = by_name(&f, name);
            assert!(x.nonpublic && x.read_only, "{name} caps nonpublic ro");
        }
        // Discovery Interface List not ber-id b34 (bool inversi) +
        // anak enm Interface dinamis [20,90] terpisah.
        let not = by_id(&f, "b34");
        assert_eq!(not.ty, "not");
        assert_eq!(not.spec.ty, "bool");
        assert_eq!(not.spec.default_canonical(), "no");
        assert!(dynamic_paths(&f).contains(&vec![20, 90]));
        assert!(by_name(&f, "Interface").spec.options.is_empty(), "dinamis dari router");
        let interval = by_name(&f, "Discover Interval");
        assert_eq!((interval.spec.min, interval.spec.max), (Some(5), Some(32767)));
        // Cond haspoeout = AND dua pred (haspoeout=1, isattiny=0).
        let c = conds(&f, &[("haspoeout", "yes"), ("isattiny", "no")]);
        assert_eq!(c.get("haspoeout"), Some(&true));
        let c = conds(&f, &[("haspoeout", "yes"), ("isattiny", "yes")]);
        assert_eq!(c.get("haspoeout"), Some(&false));
        let c = conds(&f, &[("haspoeout", "no"), ("isattiny", "no")]);
        assert_eq!(c.get("haspoeout"), Some(&false));
        assert_eq!(conds(&f, &[("haspoein", "yes")]).get("haspoein"), Some(&true));
        assert_eq!(
            conds(&f, &[("hascrsprestera", "yes")]).get("hascrsprestera"),
            Some(&true)
        );
        assert_eq!(conds(&f, &[("LLDP MED", "yes")]).get("hasmedenabled"), Some(&true));
        assert_eq!(conds(&f, &[("LLDP MED", "no")]).get("hasmedenabled"), Some(&false));
        assert_eq!(
            conds(&f, &[("Add DNS Entries", "yes")]).get("hasdnsenabled"),
            Some(&true)
        );
        let vlan = by_name(&f, "LLDP MED Network Policy VLAN");
        assert!(vlan.spec.optional);
        assert_eq!(vlan.spec.default_canonical(), "1");
        assert_eq!(vlan.spec.max, Some(4094));
        let suffix = by_name(&f, "Add DNS Entries Suffix");
        assert_eq!((suffix.spec.min, suffix.spec.max), (Some(1), Some(64)));
        // Protocol set + Mode enm.
        assert_eq!(field::parse(&by_name(&f, "Protocol").spec, "LLDP, MNDP").unwrap(), "6");
        assert_eq!(field::display(&by_name(&f, "Mode").spec, "1"), "tx only");
        assert_eq!(field::parse(&by_name(&f, "Mode").spec, "rx only").unwrap(), "2");
    }

    #[test]
    fn batch14_neighbors2_lldp_ro_filteron_bitmap() {
        let Some(f) = form14("Neighbors", 2) else { return };
        assert_form(&f, "LLDP", "map", 15, false, false, true, false);
        assert_eq!(node_str(&f, "name"), "LLDP");
        // Path sama dengan form Neighbors [10,1]: LLDP adalah
        // tampilan tersaring (filteron islldp) objek yang sama.
        assert_eq!(form_path(&f), vec![10, 1]);
        assert_eq!(node_str(&f, "filteron"), "islldp");
        assert_eq!(node_str(&f, "nameval"), "MAC Address");
        assert_eq!(
            contextmenus(&f),
            vec!["Ping", "MAC Ping", "Telnet", "MAC Telnet", "Torch"]
        );
        assert_map_crud(&f);
        // Cond islldp bitmap mask 2 atas Discovered By (number
        // nonpublic di form ini, set di form Neighbors).
        let discovered = by_name(&f, "Discovered By");
        assert_eq!(discovered.ty, "number");
        assert!(discovered.nonpublic);
        assert_eq!(conds(&f, &[("Discovered By", "2")]).get("islldp"), Some(&true));
        assert_eq!(conds(&f, &[("Discovered By", "3")]).get("islldp"), Some(&true));
        assert_eq!(conds(&f, &[("Discovered By", "1")]).get("islldp"), Some(&false));
        assert_eq!(conds(&f, &[("Discovered By", "0")]).get("islldp"), Some(&false));
        // Subtype enm berkunci mulai 1.
        assert_eq!(
            field::display(&by_name(&f, "LLDP Chassis Id Subtype").spec, "4"),
            "mac-address"
        );
        assert_eq!(
            field::parse(&by_name(&f, "LLDP Port Id Subtype").spec, "local").unwrap(),
            "7"
        );
        // Dua set satu id u11 beda nama: satu nilai wire di
        // defaults, kedua nama membaca nilai yang sama.
        let u11: Vec<&Field> = f.fields.iter().filter(|x| x.id == "u11").collect();
        assert_eq!(u11.len(), 2);
        assert_eq!(u11[0].name, "LLDP System Caps");
        assert_eq!(u11[1].name, "LLDP System Caps Enabled");
        let defaults = defaults_map(&f.fields);
        assert_eq!(defaults.get("u11").map(String::as_str), Some("0"));
        assert_eq!(field::display(&u11[0].spec, "20"), "bridge, router");
        assert_eq!(by_name(&f, "LLDP TTL").ty, "interval");
    }

    #[test]
    fn batch14_services0_services_nonaddable_cert_cond() {
        let Some(f) = form14("Services", 0) else { return };
        // nonaddable tapi tidak ro: tambah/hapus tertutup, edit
        // baris (port/available-from/enable) tetap terbuka.
        assert_form(&f, "Services", "map", 17, false, true, false, false);
        assert_eq!(node_str(&f, "name"), "IP Service");
        assert_eq!(form_path(&f), vec![68, 1]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "treeon"), "Parent");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "refetchonchange"), Some(1));
        assert!(!f.can_add() && !f.can_remove() && f.can_edit_rows());
        assert_map_crud(&f);
        // Parent nonpublic def sentinel = akar pohon treeon.
        let parent = by_name(&f, "Parent");
        assert!(parent.nonpublic);
        assert_eq!(parent.spec.default_canonical(), "4294967295");
        assert!(by_name(&f, "Name").read_only);
        let port = by_name(&f, "Port");
        assert_eq!((port.spec.min, port.spec.max), (Some(1), Some(65535)));
        assert!(field::parse(&port.spec, "0").is_err());
        assert!(field::parse(&port.spec, "65536").is_err());
        // Available From multi union network/network6: campuran
        // v4+v6 sah, anak u1/a3 terkumpul terpisah.
        let available = by_name(&f, "Available From");
        assert_eq!(available.ty, "multi");
        assert_eq!(
            field::parse(&available.spec, "192.168.88.0/24,2001:db8::/64").unwrap(),
            "192.168.88.0/24,2001:db8::/64"
        );
        assert_eq!(by_id(&f, "u1").ty, "network");
        assert_eq!(by_id(&f, "a3").ty, "network6");
        assert_eq!(
            field_node(&f.node, "u1").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u2")
        );
        // Certificate def sentinel mengalahkan defenum none=0:
        // default sentinel, cond cert mati sampai dipilih; label
        // none tetap bisa di-parse ke defid 0 descriptor.
        let cert = by_name(&f, "Certificate");
        assert_eq!(cert.spec.def_option, Some(("0".into(), "none".into())));
        assert_eq!(cert.spec.default_canonical(), "4294967295");
        assert_eq!(field::display(&cert.spec, "0"), "none");
        assert_eq!(field::parse(&cert.spec, "none").unwrap(), "0");
        assert!(dynamic_paths(&f).contains(&vec![19, 1]));
        assert_eq!(
            conds(&f, &[("Certificate", "4294967295")]).get("cert"),
            Some(&false)
        );
        assert_eq!(conds(&f, &[("Certificate", "1")]).get("cert"), Some(&true));
        assert_eq!(field::display(&by_name(&f, "TLS Version").spec, "2"), "only v1.2");
        assert_eq!(field::parse(&by_name(&f, "TLS Version").spec, "any").unwrap(), "0");
        // Cond conn/nondyn atas slot connection/dynamic.
        assert_eq!(conds(&f, &[("connection", "yes")]).get("conn"), Some(&true));
        assert_eq!(conds(&f, &[("connection", "no")]).get("conn"), Some(&false));
        assert_eq!(conds(&f, &[("dynamic", "no")]).get("nondyn"), Some(&true));
        assert_eq!(conds(&f, &[("dynamic", "yes")]).get("nondyn"), Some(&false));
        // Tuple Remote anak ad/ue + Local/Protocol/Container ro;
        // flag connection hint c.
        for id in ["ad", "ue"] {
            assert_eq!(by_id(&f, id).name, id, "anak tuple tanpa nama");
        }
        assert!(by_name(&f, "Local").read_only);
        assert_eq!(field::display(&by_name(&f, "Protocol").spec, "17"), "udp");
        assert!(dynamic_paths(&f).contains(&vec![146, 1]));
        assert!(dynamic_paths(&f).contains(&vec![20, 101]));
        let sessions = by_name(&f, "Max Sessions");
        assert_eq!((sessions.spec.min, sessions.spec.max), (Some(1), Some(1000)));
        assert_eq!(by_name(&f, "connection").spec.hint, "c");
    }

    #[test]
    fn batch14_services1_web_server_item_idx_cond() {
        let Some(f) = form14("Services", 1) else { return };
        assert_form(&f, "Web Server", "item", 11, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![70, 2]);
        assert_eq!(node_num(&f, "autostart"), Some(1));
        assert_item(&f, "b3", "yes");
        // Cond plain-idx/secure-idx = AND dua bool 0: Home Page
        // tampil hanya bila WebFig dan Graphs sama-sama mati.
        let c = conds(&f, &[("WebFig", "no"), ("Graphs", "no")]);
        assert_eq!(c.get("plain-idx"), Some(&true));
        let c = conds(&f, &[("WebFig", "yes"), ("Graphs", "no")]);
        assert_eq!(c.get("plain-idx"), Some(&false));
        let c = conds(&f, &[("WebFig", "no"), ("Graphs", "yes")]);
        assert_eq!(c.get("plain-idx"), Some(&false));
        let c = conds(&f, &[("Secure WebFig", "no"), ("Secure Graphs", "no")]);
        assert_eq!(c.get("secure-idx"), Some(&true));
        let c = conds(&f, &[("Secure WebFig", "yes"), ("Secure Graphs", "no")]);
        assert_eq!(c.get("secure-idx"), Some(&false));
        for name in [
            "Home Page", "WebFig", "Graphs", "REST API", "CRL", "SCEP",
            "ACME Challenge", "Secure Home Page", "Secure WebFig",
            "Secure Graphs", "Secure REST API",
        ] {
            assert_eq!(by_name(&f, name).ty, "bool", "{name}");
        }
    }

    #[test]
    fn batch14_snmp0_settings_item_trap() {
        let Some(f) = form14("SNMP", 0) else { return };
        assert_form(&f, "SNMP Settings", "item", 16, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        // Path satu elemen [34]: induk Communities/Trap Generators.
        assert_eq!(form_path(&f), vec![34]);
        assert_item(&f, "b1", "yes");
        for path in [vec![34, 1], vec![34, 2], vec![20, 0], vec![20, 101]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        assert!(by_name(&f, "Engine ID suffix").spec.optional);
        assert!(by_name(&f, "Engine ID").read_only);
        // Trap Target multi union ip/ip6, anak u10/ae terkumpul.
        let target = by_name(&f, "Trap Target");
        assert_eq!(
            field::parse(&target.spec, "192.168.88.1,2001:db8::1").unwrap(),
            "192.168.88.1,2001:db8::1"
        );
        assert_eq!(by_id(&f, "u10").ty, "ipaddr");
        assert_eq!(by_id(&f, "ae").ty, "ip6addr");
        assert!(by_name(&f, "Trap Community").spec.options.is_empty(), "dinamis Communities");
        // Trap Version enm lubang label kosong TUNGGAL di 2
        // (array ["1","2","","3"]): beda dari Unpacking berlabel
        // kosong ganda, lubang tunggal tampil kosong dan
        // round-trip-nya utuh (pola Status Batch 8); label
        // "2" adalah wire 1, bukan lubang wire 2.
        let version = by_name(&f, "Trap Version");
        assert_eq!(field::display(&version.spec, "0"), "1");
        assert_eq!(field::display(&version.spec, "1"), "2");
        assert_eq!(field::display(&version.spec, "3"), "3");
        assert_eq!(field::display(&version.spec, "2"), "");
        assert_eq!(field::parse(&version.spec, "").unwrap(), "2");
        assert_eq!(field::parse(&version.spec, "2").unwrap(), "1");
        field::validate(&version.spec, "2").unwrap();
        // Trap Generators multinumber dinamis form hide [34,2];
        // Trap Interfaces multi enm defenum all=0 anak u19.
        let generators = by_name(&f, "Trap Generators");
        assert_eq!(generators.ty, "multinumber");
        assert_eq!(field::parse(&generators.spec, "1,2").unwrap(), "1,2");
        let interfaces = by_name(&f, "Trap Interfaces");
        assert_eq!(interfaces.ty, "multi");
        assert_eq!(by_id(&f, "u19").spec.def_option, Some(("0".into(), "all".into())));
        assert_eq!(field::display(&by_id(&f, "u19").spec, "0"), "all");
        assert_eq!(field::parse(&interfaces.spec, "all").unwrap(), "0");
        // Src. Address union ip/ip6 tanpa nama + VRF dinamis.
        assert_eq!(by_id(&f, "u1b").ty, "ipaddr");
        assert_eq!(by_id(&f, "a1c").ty, "ip6addr");
        assert!(by_name(&f, "VRF").spec.options.is_empty(), "dinamis dari router");
    }

    #[test]
    fn batch14_snmp1_communities_map_secret_preset() {
        let Some(f) = form14("SNMP", 1) else { return };
        assert_form(&f, "Communities", "map", 12, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "SNMP Community");
        assert_eq!(form_path(&f), vec![34, 1]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "fulltitle"), "SNMP Communities");
        assert_map_crud(&f);
        assert!(find_node(&f.node, "preset").is_some(), "node preset descriptor utuh");
        assert_eq!(by_name(&f, "Name").spec.min, Some(1));
        assert!(field::parse(&by_name(&f, "Name").spec, "").is_err());
        // Addresses multi union network/network6 campuran sah.
        let addresses = by_name(&f, "Addresses");
        assert_eq!(
            field::parse(&addresses.spec, "192.168.88.0/24,2001:db8::/64").unwrap(),
            "192.168.88.0/24,2001:db8::/64"
        );
        assert_eq!(by_id(&f, "u8").ty, "network");
        assert_eq!(by_id(&f, "a16").ty, "network6");
        assert_eq!(field::display(&by_name(&f, "Security").spec, "2"), "private");
        assert_eq!(field::parse(&by_name(&f, "Security").spec, "authorized").unwrap(), "1");
        // Read Access def 1, Write Access tanpa def.
        assert_eq!(by_name(&f, "Read Access").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "Write Access").spec.default_canonical(), "no");
        assert_eq!(by_name(&f, "Denied OIDs").ty, "multistring");
        assert_eq!(
            field::display(&by_name(&f, "Authentication Protocol").spec, "2"),
            "SHA256"
        );
        assert_eq!(
            field::parse(&by_name(&f, "Encryption Protocol").spec, "AES").unwrap(),
            "1"
        );
        // Secret: nilai tersimpan apa adanya, tampil tersamar
        // (round-trip display dilewati assert_round_trip).
        for name in ["Authentication Password", "Encryption Password"] {
            let x = by_name(&f, name);
            assert_eq!(x.ty, "secret", "{name}");
            assert_eq!(field::parse(&x.spec, "contoh-rahasia-mock").unwrap(), "contoh-rahasia-mock");
            assert_ne!(field::display(&x.spec, "contoh-rahasia-mock"), "contoh-rahasia-mock");
        }
    }

    #[test]
    fn batch14_snmp2_trap_generators_hide_ro_lookup() {
        let Some(f) = form14("SNMP", 2) else { return };
        // hide+ro+nonpublic+autostart: daftar nilai lookup untuk
        // multinumber Trap Generators di SNMP Settings, bukan tab.
        assert_form(&f, "Trap Generators", "map", 1, true, false, true, false);
        assert!(f.nonpublic);
        assert_eq!(node_str(&f, "name"), "Trap");
        assert_eq!(form_path(&f), vec![34, 2]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_num(&f, "autostart"), Some(1));
        assert!(!f.can_add() && !f.can_remove() && !f.can_edit_rows());
        assert_map_crud(&f);
        assert_eq!(f.fields[0].name, "Name");
        assert_eq!(f.fields[0].id, "sfe0010");
        // Dirujuk SNMP Settings sebagai sumber dynamic [34,2].
        let Some(settings) = form14("SNMP", 0) else { return };
        assert!(dynamic_paths(&settings).contains(&form_path(&f)));
    }

    #[test]
    fn batch14_tftp0_rules_map_ordered_range() {
        let Some(f) = form14("TFTP", 0) else { return };
        assert_form(&f, "TFTP Rules", "map", 8, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "TFTP");
        assert_eq!(form_path(&f), vec![64, 1]);
        // nameval adalah field multi IP Addresses itu sendiri.
        assert_eq!(node_str(&f, "nameval"), "IP Addresses");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(5000));
        assert_map_crud(&f);
        // IP Addresses multi union network range:1/network6:
        // rentang a-b, prefix v4, dan prefix v6 sama-sama sah.
        let addresses = by_name(&f, "IP Addresses");
        assert_eq!(addresses.ty, "multi");
        assert_eq!(
            field::parse(&addresses.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        assert_eq!(
            field::parse(&addresses.spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert_eq!(
            field::parse(&addresses.spec, "2001:db8::/64").unwrap(),
            "2001:db8::/64"
        );
        assert_eq!(by_id(&f, "ua").ty, "network");
        assert_eq!(by_id(&f, "a7").ty, "network6");
        assert!(by_id(&f, "ua").spec.range_pair, "range:1 descriptor utuh");
        assert_eq!(by_name(&f, "Req. Filename").ty, "string");
        assert_eq!(by_name(&f, "Real Filename").ty, "string");
        // Allow/Read Only def 1; Hits number ro.
        assert_eq!(by_name(&f, "Allow").spec.default_canonical(), "yes");
        assert_eq!(by_name(&f, "Read Only").spec.default_canonical(), "yes");
        assert!(by_name(&f, "Hits").read_only);
        assert_eq!(by_name(&f, "Hits").ty, "number");
    }

    #[test]
    fn batch14_tftp1_settings_item_enm_sparse() {
        let Some(f) = form14("TFTP", 1) else { return };
        // Judul Settings sama dengan DNS Settings Batch 14 dan
        // IP Settings Batch 12: identitas grup+menu+judul.
        assert_form(&f, "Settings", "item", 1, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "TFTP Settings");
        assert_eq!(form_path(&f), vec![64, 2]);
        assert_item(&f, "u1", "4096");
        let Some(dns_settings) = form14("DNS", 0) else { return };
        assert_eq!(dns_settings.title, f.title);
        assert_ne!(form_path(&dns_settings), form_path(&f));
        // Max Block Size enm berkunci jarang = labelnya sendiri.
        // Koreksi Batch 16: enm ini beranak c[] number min 512 =
        // combo editable (pola MAC Protocol/Protocol/Port/Key
        // Size), jadi nilai bebas >= 512 sah — bukan enm tertutup
        // seperti diasumsikan test awal Batch 14.
        let block = by_name(&f, "Max Block Size");
        assert_eq!(block.spec.default_canonical(), "512");
        assert_eq!(block.spec.options.len(), 4);
        for wire in ["512", "1454", "4096", "8192"] {
            assert_eq!(field::display(&block.spec, wire), wire);
            assert_eq!(field::parse(&block.spec, wire).unwrap(), wire);
        }
        assert_eq!(block.spec.children.len(), 1);
        assert_eq!(field::parse(&block.spec, "1024").unwrap(), "1024");
        assert!(field::parse(&block.spec, "511").is_err(), "di bawah min anak");
    }

    // ================= Batch 15: IP Firewall I — Filter =================
    // Fixture descriptor nyata 7.25.2 (`roteros.jg`, grup IP, menu
    // Firewall form[0:2]) + engine mock lokal. Belum router nyata:
    // tidak ada login/nilai perangkat di test ini; NAT/Mangle/Raw/
    // dst Batch 16-17 dan Firewall IPv6 bukan cakupan batch.

    /// Menu Firewall utuh 14 form; Batch 15 mengambil form[0:2].
    fn batch15_menu() -> Option<Menu> {
        let menu = descriptor_menu_group("roteros.jg", "IP", "Firewall")?;
        assert_eq!(menu.forms.len(), 14, "menu Firewall 7.25.2 = 14 form");
        Some(menu)
    }

    fn form15(idx: usize) -> Option<Form> {
        batch15_menu().map(|m| m.forms[idx].clone())
    }

    #[test]
    fn batch15_agregat_2_form_174_field() {
        let Some(menu) = batch15_menu() else { return };
        assert_eq!(menu.group, "IP");
        assert!(!menu.nonpublic && menu.tree_visible(false), "IP>Firewall tampil di pohon");
        assert_eq!(menu_key(&menu), "IP>Firewall");
        // Nama Firewall bentrok antar grup/file (IPv6 Firewall di
        // ipv6.jg): identitas wajib grup+nama, cakupan batch ini
        // hanya grup IP di roteros.jg.
        let Some(all) = descriptor_menus("roteros.jg") else { return };
        assert_eq!(all.iter().filter(|m| m.name == "Firewall").count(), 1);
        let forms: Vec<&Form> = menu.forms[..2].iter().collect();
        assert_eq!(forms.len(), 2);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 174);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Filter Rules", "Firewall [20,2]"]);
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![173, 1]);
        assert!(forms.iter().all(|f| f.ty == "map"));
        // Satu hide (daftar chain lookup), nol ro/nonaddable/
        // removable/nonpublic: gerbang CRUD map terbuka descriptor.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Komposisi matcher Filter Rules: 44 opt ber-id + 41 not +
        // 6 group, semuanya bool wire; 2 field ro (Bytes/Packets).
        let f = forms[0];
        assert_eq!(f.fields.iter().filter(|x| x.ty == "opt-bool").count(), 44);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "not").count(), 41);
        assert_eq!(f.fields.iter().filter(|x| x.ty == "group").count(), 6);
        for x in f.fields.iter().filter(|x| matches!(x.ty.as_str(), "group" | "not")) {
            assert_eq!(x.spec.ty, "bool", "{} {} spec bool", x.name, x.id);
            assert_eq!(x.spec.default_canonical(), "no", "{} {}", x.name, x.id);
        }
        assert_eq!(f.fields.iter().filter(|x| x.read_only).count(), 2);
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch15_filter0_general_map_cond_dynamic() {
        let Some(f) = form15(0) else { return };
        assert_form(&f, "Filter Rules", "map", 173, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Firewall Rule");
        assert_eq!(form_path(&f), vec![20, 3]);
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        // nameval concat bersarang Src:Port -> Dst:Port.
        let nameval = f.node.get("nameval").expect("nameval Filter");
        assert_eq!(nameval.get("type").and_then(|t| t.as_str()), Some("concat"));
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some("->"));
        let first = nameval.get("first").expect("concat first");
        assert_eq!(first.get("first").and_then(|t| t.as_str()), Some("Src. Address"));
        assert_eq!(first.get("second").and_then(|t| t.as_str()), Some("Src. Port"));
        // Chain string dinamis daftar chain [20,2] def forward;
        // filter/columnalias/doit descriptor utuh.
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "forward");
        assert!(chain.spec.options.is_empty() && chain.spec.specials.is_empty());
        assert!(dynamic_paths(&f).contains(&vec![20, 2]));
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        let alias = find_node(&f.node, "columnalias").unwrap();
        assert_eq!(alias.get("name").and_then(|v| v.as_str()), Some("Action"));
        // Matcher alamat: opt + not tanpa nama + network range/maskid.
        assert_eq!(by_id(&f, "b1a2").ty, "opt-bool");
        assert_eq!(by_id(&f, "bc8").ty, "not");
        let src_addr = by_id(&f, "u32");
        assert_eq!(src_addr.ty, "network");
        assert!(src_addr.spec.range_pair, "range:1 descriptor utuh");
        assert_eq!(
            field_node(&f.node, "u32").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u33")
        );
        assert_eq!(
            field::parse(&src_addr.spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert_eq!(
            field::parse(&src_addr.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        // Address list string dinamis [20,34] (sumber Batch 17).
        assert_eq!(by_id(&f, "s59").ty, "string");
        assert!(dynamic_paths(&f).contains(&vec![20, 34]));
        // Protocol-Num number ber-specials label protokol.
        let proto_num = by_name(&f, "Protocol-Num");
        assert_eq!(proto_num.spec.default_canonical(), "6");
        assert_eq!(field::display(&proto_num.spec, "6"), "tcp");
        assert_eq!(field::display(&proto_num.spec, "17"), "udp");
        assert_eq!(field::parse(&proto_num.spec, "icmp").unwrap(), "1");
        assert_eq!(proto_num.spec.max, Some(255));
        assert!(field::parse(&proto_num.spec, "256").is_err());
        // Cond tcp/tcpudp/icmp: opt Protocol + not + nomor protokol.
        // Default descriptor (Protocol no) semuanya mati.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        for name in ["tcp", "tcpudp", "icmp"] {
            assert_eq!(c.get(name), Some(&false), "cond {name} default");
        }
        for (num, tcp, tcpudp, icmp) in [
            ("6", true, true, false),
            ("17", false, true, false),
            ("1", false, false, true),
            ("58", false, false, true),
        ] {
            let c = conds(
                &f,
                &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", num)],
            );
            assert_eq!(c.get("tcp"), Some(&tcp), "tcp proto {num}");
            assert_eq!(c.get("tcpudp"), Some(&tcpudp), "tcpudp proto {num}");
            assert_eq!(c.get("icmp"), Some(&icmp), "icmp proto {num}");
        }
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "yes"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&false), "inversi aktif menyembunyikan tcp");
        // Port numberrangelist max 65535 per elemen (fix Batch 15),
        // tampil hanya pada cond tcpudp.
        let src_port = by_id(&f, "U62");
        assert_eq!(src_port.ty, "numberrangelist");
        assert_eq!(src_port.spec.max, Some(65535));
        assert_eq!(field::parse(&src_port.spec, "80,443,8000..8010").unwrap(), "80,443,8000..8010");
        assert!(field::parse(&src_port.spec, "65536").is_err());
        assert!(field::parse(&src_port.spec, "0..65536").is_err());
        assert_eq!(
            field_node(&f.node, "b1b7").unwrap().get("on").and_then(|v| v.as_str()),
            Some("tcpudp")
        );
        // Interface enm pair dinamis [20,0] + statis all-*; daftar
        // interface dinamis [20,90] tanpa pilihan statis.
        let in_iface = by_id(&f, "u1");
        assert_eq!(in_iface.spec.options.len(), 4);
        assert_eq!(in_iface.spec.default_canonical(), "16777216");
        assert_eq!(field::display(&in_iface.spec, "16777216"), "all ethernet");
        assert_eq!(field::parse(&in_iface.spec, "all ppp").unwrap(), "16777219");
        assert!(dynamic_paths(&f).contains(&vec![20, 0]));
        assert!(by_id(&f, "u44e").spec.options.is_empty(), "dinamis interface list");
        assert!(dynamic_paths(&f).contains(&vec![20, 90]));
        // Mark dinamis: packet [20,13], conn [20,14], routing
        // [44,20] ber-pred slot usage.
        assert!(dynamic_paths(&f).contains(&vec![20, 13]));
        assert!(dynamic_paths(&f).contains(&vec![20, 14]));
        assert!(dynamic_paths(&f).contains(&vec![44, 20]));
        // Connection Type string ber-saran statis: kanonik nama itu
        // sendiri, bukan indeks (fix Batch 15).
        let conn_type = by_id(&f, "s4d");
        assert_eq!(conn_type.ty, "string");
        assert!(conn_type.spec.specials.is_empty());
        assert_eq!(conn_type.spec.options.len(), 7);
        assert_eq!(field::parse(&conn_type.spec, "ftp").unwrap(), "ftp");
        assert_eq!(field::display(&conn_type.spec, "ftp"), "ftp");
        // Connection State/NAT State set berkunci jarang.
        let state = by_id(&f, "u81");
        assert_eq!(state.ty, "set");
        assert_eq!(state.spec.options.len(), 5);
        assert_eq!(field::parse(&state.spec, "established,related").unwrap(), "6");
        assert_eq!(field::display(&state.spec, "6"), "established, related");
        assert_eq!(field::display(&by_id(&f, "u82").spec, "64"), "srcnat");
        assert!(field::parse(&state.spec, "bogus").is_err());
        // Nama duplikat: kemunculan pertama menang di name_values
        // (TCP Flags opt, Limit not, Address Type src, Burst Limit).
        let mut values = HashMap::new();
        values.insert("Filter Rules:b197".to_string(), "yes".to_string());
        values.insert("Filter Rules:u56".to_string(), "fin=1".to_string());
        values.insert("Filter Rules:b2a".to_string(), "yes".to_string());
        values.insert("Filter Rules:b1a0".to_string(), "no".to_string());
        values.insert("Filter Rules:u49".to_string(), "1".to_string());
        values.insert("Filter Rules:u4a".to_string(), "5".to_string());
        values.insert("Filter Rules:u12".to_string(), "5".to_string());
        values.insert("Filter Rules:u37".to_string(), "9".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("TCP Flags").map(String::as_str), Some("yes"));
        assert_eq!(nv.get("Limit").map(String::as_str), Some("yes"));
        assert_eq!(nv.get("Address Type").map(String::as_str), Some("1"));
        assert_eq!(nv.get("Burst").map(String::as_str), Some("5"));
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
        assert!(find_node(&f.node, "invalid").is_some());
    }

    #[test]
    fn batch15_filter0_advanced_matcher() {
        let Some(f) = form15(0) else { return };
        // Layer7 dinamis [20,45]; Content string bebas.
        assert!(by_id(&f, "u71").spec.options.is_empty(), "dinamis L7");
        assert!(dynamic_paths(&f).contains(&vec![20, 45]));
        assert_eq!(by_id(&f, "s22").ty, "string");
        // Connection Bytes numberrange max:0 sentinel tanpa batas
        // (fix Batch 15): rentang besar sah, default valid.
        let bytes = by_id(&f, "u4e");
        assert_eq!(bytes.ty, "numberrange");
        assert_eq!(bytes.spec.max, None, "max:0 sentinel, bukan batas nol");
        assert_eq!(field::parse(&bytes.spec, "0..1000000").unwrap(), "0..1000000");
        assert_eq!(
            field_node(&f.node, "u4e").unwrap().get("highid").and_then(|v| v.as_str()),
            Some("u4f")
        );
        assert_eq!(by_id(&f, "u7c").ty, "numberrange");
        // PCC enm berkunci jarang + tuple number min:1.
        let pcc = by_id(&f, "u77");
        assert_eq!(field::parse(&pcc.spec, "src address").unwrap(), "1");
        assert!(field::parse(&pcc.spec, "0").is_err());
        assert_eq!(by_id(&f, "u78").spec.min, Some(1));
        assert_eq!(by_id(&f, "u78").spec.default_canonical(), "1");
        // MAC + bridge port pair + daftar bridge dinamis.
        assert_eq!(by_id(&f, "rf").ty, "macaddr");
        assert_eq!(field::display(&by_id(&f, "u54").spec, "16777217"), "all wireless");
        assert!(by_id(&f, "u44c").spec.options.is_empty(), "dinamis bridge port list");
        // IPsec Policy tuple enm in/out + none/ipsec.
        assert_eq!(field::display(&by_id(&f, "u84").spec, "0"), "in");
        assert_eq!(field::parse(&by_id(&f, "u85").spec, "ipsec").unwrap(), "1");
        assert_eq!(by_id(&f, "s450").ty, "string", "TLS Host");
        // Prioritas/DSCP batas descriptor.
        assert_eq!(by_id(&f, "u72").spec.max, Some(63), "Ingress Priority");
        assert_eq!(by_id(&f, "u7f").spec.max, Some(65535), "Priority");
        assert_eq!(by_id(&f, "u69").spec.max, Some(63), "DSCP");
        // TCP MSS/Packet Size deflow/defhigh = default descriptor
        // (fix Batch 15), tampil hanya pada cond tcp untuk MSS.
        let mss = by_id(&f, "u4b");
        assert_eq!(mss.spec.default_canonical(), "1460..65535");
        assert_eq!(field::display(&mss.spec, "1460..65535"), "1460 - 65535");
        assert!(field::parse(&mss.spec, "0..65536").is_err());
        assert_eq!(by_id(&f, "u50").spec.default_canonical(), "0..65535");
        assert_eq!(
            field_node(&f.node, "b1ac").unwrap().get("on").and_then(|v| v.as_str()),
            Some("tcp")
        );
        // TOS group/not + number radix hex.
        assert_eq!(by_id(&f, "b1c7").ty, "group");
        assert_eq!(by_id(&f, "b1c8").ty, "not");
        let tos = by_id(&f, "u1c9");
        assert_eq!(tos.spec.radix, 16);
        assert_eq!(field::display(&tos.spec, "255"), "FF");
        assert_eq!(field::parse(&tos.spec, "FF").unwrap(), "255");
        let tos_mask = by_name(&f, "Tos Mask");
        assert_eq!(tos_mask.spec.default_canonical(), "255");
        assert!(tos_mask.spec.optional, "opt:1 descriptor utuh");
        // Random def 50 rentang 1..99.
        let random = by_id(&f, "u40");
        assert_eq!(random.spec.default_canonical(), "50");
        assert!(field::parse(&random.spec, "100").is_err());
        // TCP Flags multitristate maskid + label tristate.
        let flags = by_id(&f, "u56");
        assert_eq!(flags.ty, "multitristate");
        assert_eq!(
            field_node(&f.node, "u56").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u57")
        );
        assert_eq!(field::parse(&flags.spec, "fin,syn=0").unwrap(), "fin=1,syn=0");
        assert!(field::parse(&flags.spec, "bogus=1").is_err());
        // ICMP Options: number ber-lubang label kosong ganda di
        // specials (fix Batch 15) + numberrange opt.
        let icmp = by_id(&f, "uc");
        assert_eq!(icmp.ty, "number");
        assert_eq!(field::display(&icmp.spec, "0"), "echo reply");
        assert_eq!(field::display(&icmp.spec, "3"), "destination unreachable");
        for hole in ["1", "2", "6", "7"] {
            assert_eq!(field::display(&icmp.spec, hole), hole, "lubang {hole} tampil wire");
            assert_eq!(field::parse(&icmp.spec, hole).unwrap(), hole);
        }
        assert_eq!(field::parse(&icmp.spec, "echo request").unwrap(), "8");
        assert!(field::parse(&icmp.spec, "").is_err(), "kosong bukan lubang pertama");
        assert!(by_id(&f, "ud").spec.optional, "ICMP code opt:1");
        assert_eq!(field::parse(&by_id(&f, "ud").spec, "").unwrap(), "");
        // IPv4 Options enm berkunci pangkat dua; TTL tuple.
        let ip_opt = by_id(&f, "u48");
        assert_eq!(field::parse(&ip_opt.spec, "any").unwrap(), "512");
        assert!(field::parse(&ip_opt.spec, "3").is_err());
        assert_eq!(field::display(&by_id(&f, "u7a").spec, "0"), "equal");
        assert_eq!(by_id(&f, "u7b").spec.max, Some(255));
    }

    #[test]
    fn batch15_filter0_extra_limit_time_psd() {
        let Some(f) = form15(0) else { return };
        // Nth tuple number def 2.
        assert_eq!(by_id(&f, "u45").spec.default_canonical(), "2");
        assert_eq!(by_id(&f, "u47").ty, "number");
        // Connection Limit group/not/tuple; Netmask def mask wire
        // 4294967295 = /32 (fix Batch 15).
        assert_eq!(by_id(&f, "b19f").ty, "group");
        assert_eq!(by_id(&f, "b2a").ty, "not");
        assert_eq!(by_id(&f, "u2b").spec.default_canonical(), "100");
        let netmask = by_name(&f, "Netmask");
        assert_eq!(netmask.ty, "netmask");
        assert_eq!(netmask.spec.default_canonical(), "32");
        assert_eq!(field::display(&netmask.spec, "32"), "255.255.255.255");
        assert_eq!(field::parse(&netmask.spec, "/24").unwrap(), "24");
        assert_eq!(field::parse(&netmask.spec, "255.255.255.0").unwrap(), "24");
        // Address Type multibits min:1: default kunci anak pertama
        // (fix Batch 15), label <-> daftar kunci, kosong ditolak.
        let addr_type = by_id(&f, "u49");
        assert_eq!(addr_type.ty, "multibits");
        assert_eq!(addr_type.spec.min, Some(1));
        assert_eq!(addr_type.spec.default_canonical(), "1");
        assert_eq!(field::display(&addr_type.spec, "1"), "unicast");
        assert_eq!(field::parse(&addr_type.spec, "unicast,multicast").unwrap(), "1,5");
        assert!(field::parse(&addr_type.spec, "").is_err(), "min 1 elemen");
        assert!(field::parse(&addr_type.spec, "bogus").is_err());
        // Hotspot multitristate maskid/optid descriptor utuh.
        let hotspot = by_name(&f, "Hotspot");
        assert_eq!(hotspot.ty, "multitristate");
        let raw = field_node(&f.node, "u5e").unwrap();
        assert_eq!(raw.get("maskid").and_then(|v| v.as_str()), Some("u5f"));
        assert_eq!(raw.get("optid").and_then(|v| v.as_str()), Some("b1b5"));
        assert_eq!(field::parse(&hotspot.spec, "auth,http=0").unwrap(), "auth=1,http=0");
        // IP Fragment bool tanpa nama di dalam opt.
        assert_eq!(by_id(&f, "b61").ty, "bool");
        assert_eq!(by_id(&f, "b61").spec.default_canonical(), "no");
        // Limit group: bigunit + enm satuan + Burst + Mode radio.
        assert_eq!(by_id(&f, "b1a0").ty, "group");
        let rate = by_id(&f, "q87");
        assert_eq!(rate.ty, "bigunit");
        assert_eq!(rate.spec.default_canonical(), "1");
        assert_eq!(rate.spec.max, Some(32000000000));
        assert_eq!(field::parse(&rate.spec, "10M").unwrap(), "10000000");
        assert_eq!(field::display(&by_id(&f, "u11").spec, "60"), "min");
        assert_eq!(by_id(&f, "u12").spec.default_canonical(), "5");
        assert_eq!(field::parse(&by_name(&f, "Mode").spec, "bit").unwrap(), "1");
        // Dst. Limit: unit + Limit By berkunci jarang + Expire
        // fixedpoint berskala def wire 10000 = 100.00s.
        assert_eq!(by_id(&f, "u36").ty, "unit");
        assert_eq!(field::parse(&by_name(&f, "Limit By").spec, "src. address").unwrap(), "4");
        let expire = by_name(&f, "Expire");
        assert_eq!(expire.spec.default_canonical(), "10000");
        assert_eq!(field::display(&expire.spec, "10000"), "100.00");
        assert_eq!(field::parse(&expire.spec, "100.00").unwrap(), "10000");
        // Time group: interval tuple + Days set def 127 semua hari.
        assert_eq!(by_id(&f, "u3e").spec.max, Some(86399));
        assert_eq!(by_id(&f, "u3f").spec.default_canonical(), "86400");
        assert_eq!(field::display(&by_id(&f, "u3f").spec, "86400"), "1d");
        let days = by_name(&f, "Days");
        assert_eq!(days.spec.default_canonical(), "127");
        assert_eq!(
            field::display(&days.spec, "127"),
            "sun, mon, tue, wed, thu, fri, sat"
        );
        // PSD group ber-on tcpudp; Delay interval berskala def wire
        // 300 skala 100 = 3s, min wire 1.
        for id in ["u41", "u42", "u43", "u44"] {
            assert_eq!(
                field_node(&f.node, id).unwrap().get("on").and_then(|v| v.as_str()),
                Some("tcpudp"),
                "{id} on tcpudp"
            );
        }
        assert_eq!(by_name(&f, "Weight Threshold").spec.default_canonical(), "21");
        let delay = by_name(&f, "Delay Threshold");
        assert_eq!(delay.spec.default_canonical(), "300");
        assert_eq!(field::display(&delay.spec, "300"), "3s");
        assert_eq!(field::parse(&delay.spec, "3s").unwrap(), "300");
        assert!(field::parse(&delay.spec, "0s").is_err(), "di bawah min wire");
        // Filter cond dyn/nondyn: slot dynamic belum diketahui =
        // keduanya tampil; nilai slot menentukan salah satu.
        let c = conds(&f, &[]);
        assert_eq!(c.get("dyn"), Some(&true));
        assert_eq!(c.get("nondyn"), Some(&true));
        let c = conds(&f, &[("dynamic", "yes")]);
        assert_eq!(c.get("dyn"), Some(&true));
        assert_eq!(c.get("nondyn"), Some(&false));
        let c = conds(&f, &[("dynamic", "no")]);
        assert_eq!(c.get("dyn"), Some(&false));
        assert_eq!(c.get("nondyn"), Some(&true));
    }

    #[test]
    fn batch15_filter0_action_deck_statistics() {
        let Some(f) = form15(0) else { return };
        // Action enm berkunci lompat 11 pilihan; icons descriptor
        // lebih luas dari pilihan Filter (peta ikon bersama).
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 11);
        assert_eq!(action.spec.default_canonical(), "0");
        assert_eq!(field::display(&action.spec, "0"), "accept");
        assert_eq!(field::display(&action.spec, "10"), "drop");
        assert_eq!(field::display(&action.spec, "40"), "fasttrack connection");
        assert!(field::parse(&action.spec, "9").is_err(), "kunci 9 tidak ada di Filter");
        let icons = f.node.get("icons").and_then(|v| match v {
            Jg::Object(pairs) => Some(pairs.len()),
            _ => None,
        });
        assert_eq!(icons, Some(28));
        // Log bool + Log Prefix string opt max 31.
        assert_eq!(by_name(&f, "Log").spec.default_canonical(), "no");
        let prefix = by_name(&f, "Log Prefix");
        assert_eq!(prefix.spec.max, Some(31));
        assert!(prefix.spec.optional);
        assert_eq!(field::parse(&prefix.spec, "").unwrap(), "");
        // Deck selon Action: reject/jump/address-list/fasttrack.
        let deck = find_node(&f.node, "deck").expect("deck Action");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Action"));
        for (value, pane) in [("11", 0), ("1", 1), ("5", 2), ("6", 2), ("40", 3)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(
                cond::deck_active(deck, &nv, &HashMap::new(), 0),
                pane,
                "deck Action {value}"
            );
        }
        // Action tanpa pane (accept) jatuh ke pilihan manual,
        // pola deck Batch 8/10/14.
        let nv: HashMap<String, String> =
            [("Action".to_string(), "0".to_string())].into_iter().collect();
        assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), 0, "manual fallback");
        // Isi pane: Reject With berkunci jarang, Jump/Address List
        // dinamis, Timeout interval ber-specials sentinel.
        let reject = by_name(&f, "Reject With");
        assert_eq!(field::display(&reject.spec, "7"), "tcp reset");
        assert!(field::parse(&reject.spec, "4").is_err());
        assert!(by_name(&f, "Jump Target").spec.options.is_empty(), "dinamis chain");
        assert!(by_name(&f, "Address List").spec.options.is_empty(), "dinamis address list");
        let timeout = by_name(&f, "Timeout");
        assert_eq!(timeout.spec.default_canonical(), "0");
        assert_eq!(field::display(&timeout.spec, "0"), "none dynamic");
        assert_eq!(field::display(&timeout.spec, "4294967295"), "none static");
        assert_eq!(field::parse(&timeout.spec, "none static").unwrap(), "4294967295");
        // Hw. Offload def yes ber-on prestera (cond syscap 53):
        // caps belum diketahui tampil, cocok tampil, salah sembunyi.
        let hw = by_name(&f, "Hw. Offload");
        assert_eq!(hw.spec.default_canonical(), "yes");
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("prestera"), Some(&true), "caps belum diketahui tampil");
        let mut caps = DeviceCaps::default();
        caps.syscaps.insert(53);
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("prestera"), Some(&true));
        let mut caps = DeviceCaps::default();
        caps.syscaps.insert(1);
        let c = cond::collect_conds(&f.node, &nv, &caps);
        assert_eq!(c.get("prestera"), Some(&false));
        // Statistics ro + graphbox kurva Rate/Packet Rate mock.
        assert!(by_name(&f, "Bytes").read_only);
        assert_eq!(by_name(&f, "Bytes").ty, "bigbytes");
        assert!(by_name(&f, "Packets").read_only);
        assert_eq!(by_name(&f, "Packets").ty, "bigdecimal");
        assert!(find_node(&f.node, "graphbox").is_some());
        assert!(find_node(&f.node, "bigbitchangerate").is_some());
        assert!(find_node(&f.node, "bigchangerate").is_some());
        // Doit Reset Counters cmd 2 + Reset All Counters cmd 1
        // global, engine mock berlabel belum router nyata.
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
        let reset_all = f
            .node
            .get("c")
            .and_then(|c| c.as_array())
            .and_then(|items| {
                items.iter().find(|n| {
                    n.get("type").and_then(|t| t.as_str()) == Some("doit")
                        && n.get("name").and_then(|v| v.as_str()) == Some("Reset All Counters")
                })
            })
            .expect("doit Reset All Counters");
        assert!(desc::node_flag(reset_all, "global"), "doit global descriptor utuh");
    }

    #[test]
    fn batch15_filter1_daftar_chain_lookup() {
        let Some(f) = form15(1) else { return };
        // Tanpa title dan name kosong: daftar nilai lookup chain,
        // hidden dari strip tab, judul ber-akhiran path (Batch 11).
        assert_form(&f, "Firewall [20,2]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 2]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_eq!(by_name(&f, "Name").ty, "string");
        assert_map_crud(&f);
        // Path daftar ini adalah sumber dinamis Chain/Jump Target/
        // filter Filter Rules form[0] batch yang sama.
        let Some(filter) = form15(0) else { return };
        assert!(dynamic_paths(&filter).contains(&form_path(&f)));
        assert_eq!(
            dynamic_paths(&filter).iter().filter(|p| **p == vec![20, 2]).count(),
            3,
            "Chain + Jump Target + filter"
        );
        assert_ne!(f.title, filter.title);
    }

    // ================= Batch 16: IP Firewall II — NAT/Mangle =================
    // Fixture descriptor nyata 7.25.2 (`roteros.jg`, grup IP, menu
    // Firewall form[2:6]) + engine mock lokal. Belum router nyata:
    // tidak ada login/nilai perangkat di test ini; Raw/dst
    // Batch 17 dan Firewall IPv6 bukan cakupan batch.

    /// Menu Firewall utuh 14 form; Batch 16 mengambil form[2:6].
    fn batch16_menu() -> Option<Menu> {
        let menu = descriptor_menu_group("roteros.jg", "IP", "Firewall")?;
        assert_eq!(menu.forms.len(), 14, "menu Firewall 7.25.2 = 14 form");
        Some(menu)
    }

    fn form16(idx: usize) -> Option<Form> {
        // Indeks absolut descriptor (2..=5).
        batch16_menu().map(|m| m.forms[idx].clone())
    }

    #[test]
    fn batch16_agregat_4_form_355_field() {
        let Some(menu) = batch16_menu() else { return };
        assert_eq!(menu.group, "IP");
        assert_eq!(menu_key(&menu), "IP>Firewall");
        let forms: Vec<&Form> = menu.forms[2..6].iter().collect();
        assert_eq!(forms.len(), 4);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 355);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(titles, vec!["NAT", "Firewall [20,4]", "Mangle", "Firewall [20,6]"]);
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![169, 1, 184, 1]);
        assert!(forms.iter().all(|f| f.ty == "map"));
        // Dua hide (daftar chain lookup), nol ro/nonaddable/
        // removable/nonpublic: gerbang CRUD map terbuka descriptor.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 2);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Komposisi matcher: NAT 42 opt + 37 not + 6 group,
        // Mangle 44 + 41 + 6 (sama Filter); 2 field ro per form
        // (Bytes/Packets Statistics).
        for (f, opt, not) in [(forms[0], 42, 37), (forms[2], 44, 41)] {
            assert_eq!(f.fields.iter().filter(|x| x.ty == "opt-bool").count(), opt, "{}", f.title);
            assert_eq!(f.fields.iter().filter(|x| x.ty == "not").count(), not, "{}", f.title);
            assert_eq!(f.fields.iter().filter(|x| x.ty == "group").count(), 6, "{}", f.title);
            for x in f.fields.iter().filter(|x| matches!(x.ty.as_str(), "group" | "not")) {
                assert_eq!(x.spec.ty, "bool", "{} {} {}", f.title, x.name, x.id);
                assert_eq!(x.spec.default_canonical(), "no", "{} {}", f.title, x.id);
            }
            assert_eq!(f.fields.iter().filter(|x| x.read_only).count(), 2, "{}", f.title);
            // Id unik di dalam form (duplikat hanya antar form).
            let uniq: std::collections::BTreeSet<&str> =
                f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len(), f.fields.len(), "{} id unik", f.title);
        }
        // Id dipakai ulang antar form beda arti: identitas nilai
        // wajib judul form + id (kunci name_values_map), bukan id
        // saja — u3f2 Reject With NAT vs New Priority Mangle
        // tidak bertabrakan.
        assert_eq!(by_id(forms[0], "u3f2").name, "Reject With");
        assert_eq!(by_id(forms[2], "u3f2").name, "New Priority");
        assert_eq!(by_id(forms[0], "u3f3").name, "Socksify Service");
        assert_eq!(by_id(forms[2], "u3f3").name, "New DSCP (TOS)");
        assert_eq!(by_id(forms[0], "u3f4").name, "SOCKS5 Server");
        assert_eq!(by_id(forms[2], "u3f4").name, "Route Dst.");
        let mut values = HashMap::new();
        values.insert("NAT:u3f2".to_string(), "7".to_string());
        values.insert("Mangle:u3f2".to_string(), "5".to_string());
        assert_eq!(
            name_values_map(forms[0], &values).get("Reject With").map(String::as_str),
            Some("7")
        );
        assert_eq!(
            name_values_map(forms[2], &values).get("New Priority").map(String::as_str),
            Some("5")
        );
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch16_nat2_general_map_cond_dynamic() {
        let Some(f) = form16(2) else { return };
        assert_form(&f, "NAT", "map", 169, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "NAT Rule");
        assert_eq!(form_path(&f), vec![20, 5]);
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        // nameval concat Src:Port -> Dst:Port sama Filter/Mangle.
        let nameval = f.node.get("nameval").expect("nameval NAT");
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some("->"));
        // Chain dinamis daftar chain NAT [20,4] def srcnat;
        // filter/columnalias descriptor utuh.
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "srcnat");
        assert!(chain.spec.options.is_empty() && chain.spec.specials.is_empty());
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        assert_eq!(
            dynamic_paths(&f).iter().filter(|p| **p == vec![20, 4]).count(),
            3,
            "Chain + Jump Target + filter"
        );
        // Sumber dinamis bersama matcher: interface [20,0],
        // interface list [20,90], address list [20,34], packet/
        // conn/routing mark, Layer7 [20,45].
        for path in [vec![20, 0], vec![20, 90], vec![20, 34], vec![20, 13],
                     vec![20, 14], vec![44, 20], vec![20, 45]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        // NAT tidak punya matcher Connection State/NAT State, TLS
        // Host, TCP Flags, Hw. Offload (ada di Filter/Mangle).
        for name in ["Connection State", "Connection NAT State", "TLS Host",
                     "TCP Flags", "Hw. Offload"] {
            assert!(
                f.fields.iter().all(|x| x.name != name),
                "NAT tidak punya {name}"
            );
        }
        // Cond protokol bersama: default mati, tcp/udp/icmp
        // mengikuti Protocol-Num, inversi menyembunyikan.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        for name in ["tcp", "tcpudp", "icmp"] {
            assert_eq!(c.get(name), Some(&false), "cond {name} default");
        }
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", "17")],
        );
        assert_eq!(c.get("tcp"), Some(&false));
        assert_eq!(c.get("tcpudp"), Some(&true));
        assert_eq!(c.get("icmp"), Some(&false));
        // Satuan Limit enm combo beranak number min:1 (fix
        // Batch 16): nilai bebas sah di luar sec/min/hour.
        let unit = by_id(&f, "u11");
        assert_eq!(unit.spec.children.len(), 1);
        assert_eq!(field::parse(&unit.spec, "min").unwrap(), "60");
        assert_eq!(field::parse(&unit.spec, "2").unwrap(), "2");
        assert_eq!(field::display(&unit.spec, "2"), "2");
        assert!(field::parse(&unit.spec, "0").is_err(), "di bawah min anak");
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
        assert!(find_node(&f.node, "invalid").is_some());
    }

    #[test]
    fn batch16_nat2_action_deck_cond_socksify() {
        let Some(f) = form16(2) else { return };
        // Action NAT 15 pilihan berkunci lompat; reject/drop/
        // fasttrack bukan pilihan NAT, icons bersama 28 tanpa
        // ikon endpoint-independent-nat (26) — apa adanya.
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 15);
        assert_eq!(action.spec.default_canonical(), "0");
        assert_eq!(field::display(&action.spec, "21"), "masquerade");
        assert_eq!(field::display(&action.spec, "22"), "dst-nat");
        assert_eq!(field::display(&action.spec, "26"), "endpoint-independent-nat");
        assert_eq!(field::parse(&action.spec, "socksify").unwrap(), "27");
        for bogus in ["10", "11", "40"] {
            assert!(field::parse(&action.spec, bogus).is_err(), "kunci {bogus} bukan NAT");
        }
        let icons = f.node.get("icons").and_then(|v| match v {
            Jg::Object(pairs) => Some(pairs),
            _ => None,
        }).expect("icons NAT");
        assert_eq!(icons.len(), 28);
        assert!(icons.iter().all(|(k, _)| k != "26"), "ikon 26 memang tidak ada");
        // Deck selon Action 5 pane, termasuk pane Reject With
        // vals[11] yang tidak terjangkau dari pilihan Action NAT
        // (salinan descriptor bersama) — tidak dikarang pilihan.
        let deck = find_node(&f.node, "deck").expect("deck Action NAT");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Action"));
        assert_eq!(deck.get("panes").and_then(|p| p.as_array()).map(|p| p.len()), Some(5));
        for (value, pane) in [("11", 0), ("1", 1), ("5", 2), ("6", 2),
                              ("20", 3), ("21", 3), ("23", 3), ("24", 3),
                              ("26", 3), ("27", 4)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), pane,
                       "deck NAT {value}");
        }
        // Cond hidedynamicly atas Action: same=24, ein=26,
        // nredir=bukan 23/21 (To Addresses sembunyi untuk
        // redirect/masquerade walau pane NAT-nya aktif).
        for (value, same, ein, nredir) in [
            ("0", false, false, true),
            ("20", false, false, true),
            ("21", false, false, false),
            ("23", false, false, false),
            ("24", true, false, true),
            ("26", false, true, true),
        ] {
            let c = conds(&f, &[("Action", value)]);
            assert_eq!(c.get("same"), Some(&same), "same action {value}");
            assert_eq!(c.get("ein"), Some(&ein), "ein action {value}");
            assert_eq!(c.get("nredir"), Some(&nredir), "nredir action {value}");
        }
        // To Addresses opt on nredir + network range/maskid;
        // To Ports numberrange deflow/defhigh 0..65535.
        assert_eq!(by_id(&f, "b3ee").ty, "opt-bool");
        assert_eq!(
            field_node(&f.node, "b3ee").unwrap().get("on").and_then(|v| v.as_str()),
            Some("nredir")
        );
        let to_addr = by_id(&f, "u3e8");
        assert_eq!(to_addr.ty, "network");
        assert!(to_addr.spec.range_pair);
        assert_eq!(
            field_node(&f.node, "u3e8").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u3e9")
        );
        assert_eq!(
            field::parse(&to_addr.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        assert_eq!(field::parse(&to_addr.spec, "192.168.88.0/24").unwrap(), "192.168.88.0/24");
        let to_ports = by_id(&f, "u3ea");
        assert_eq!(to_ports.ty, "numberrange");
        assert_eq!(to_ports.spec.default_canonical(), "0..65535");
        assert_eq!(to_ports.spec.max, Some(65535));
        assert_eq!(
            field_node(&f.node, "u3ea").unwrap().get("highid").and_then(|v| v.as_str()),
            Some("u3eb")
        );
        assert_eq!(field::parse(&to_ports.spec, "8080..8090").unwrap(), "8080..8090");
        assert!(field::parse(&to_ports.spec, "0..65536").is_err());
        // Not by Dst. on same, Randomise Ports on ein: bool def no.
        for (id, on) in [("b3ed", "same"), ("b3f2", "ein")] {
            assert_eq!(by_id(&f, id).ty, "bool");
            assert_eq!(by_id(&f, id).spec.default_canonical(), "no");
            assert_eq!(
                field_node(&f.node, id).unwrap().get("on").and_then(|v| v.as_str()),
                Some(on)
            );
        }
        // Pane socksify: service enm dinamis [164,0] belum
        // dipilih, server ipaddr, port min 1 maks 65535.
        let svc = by_id(&f, "u3f3");
        assert!(svc.spec.options.is_empty(), "dinamis socksify service");
        assert_eq!(svc.spec.default_canonical(), "");
        assert!(dynamic_paths(&f).contains(&vec![164, 0]));
        assert_eq!(by_id(&f, "u3f4").ty, "ipaddr");
        let port = by_id(&f, "u3f5");
        assert_eq!(port.spec.min, Some(1));
        assert_eq!(port.spec.max, Some(65535));
        assert_eq!(port.spec.default_canonical(), "1");
        assert!(field::parse(&port.spec, "0").is_err());
        assert!(field::parse(&port.spec, "65536").is_err());
        // Statistics ro + graphbox + doit reset mock.
        assert!(by_name(&f, "Bytes").read_only);
        assert!(by_name(&f, "Packets").read_only);
        assert!(find_node(&f.node, "graphbox").is_some());
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
    }

    #[test]
    fn batch16_nat3_daftar_chain_lookup() {
        let Some(f) = form16(3) else { return };
        assert_form(&f, "Firewall [20,4]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 4]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Sumber dinamis Chain/Jump Target/filter NAT form[2];
        // beda path dari daftar chain Filter [20,2] Batch 15.
        let Some(nat) = form16(2) else { return };
        assert_eq!(
            dynamic_paths(&nat).iter().filter(|p| **p == form_path(&f)).count(),
            3
        );
        assert_ne!(form_path(&f), vec![20, 2]);
        assert_ne!(f.title, nat.title);
    }

    #[test]
    fn batch16_mangle4_general_map_cond_dynamic() {
        let Some(f) = form16(4) else { return };
        assert_form(&f, "Mangle", "map", 184, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Mangle Rule");
        assert_eq!(form_path(&f), vec![20, 7]);
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        // Chain dinamis daftar chain Mangle [20,6] def prerouting.
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "prerouting");
        assert_eq!(
            dynamic_paths(&f).iter().filter(|p| **p == vec![20, 6]).count(),
            3,
            "Chain + Jump Target + filter"
        );
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        // Mark dinamis muncul dua kali: matcher + pane Action
        // (packet [20,13], conn [20,14], routing [44,20]).
        for path in [vec![20, 13], vec![20, 14], vec![44, 20]] {
            assert_eq!(
                dynamic_paths(&f).iter().filter(|p| **p == path).count(),
                2,
                "dinamis {path:?} matcher+action"
            );
        }
        // Matcher lengkap seperti Filter: Connection State/NAT
        // State set, TLS Host, TCP Flags ada; Hw. Offload tidak.
        assert_eq!(field::display(&by_id(&f, "u81").spec, "6"), "established, related");
        assert_eq!(field::display(&by_id(&f, "u82").spec, "64"), "srcnat");
        assert_eq!(by_id(&f, "s450").ty, "string", "TLS Host");
        assert_eq!(by_id(&f, "u56").ty, "multitristate", "TCP Flags");
        assert!(f.fields.iter().all(|x| x.name != "Hw. Offload"));
        // Cond protokol + dyn/nondyn slot dynamic.
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&true));
        assert_eq!(c.get("tcpudp"), Some(&true));
        assert_eq!(c.get("icmp"), Some(&false));
        let c = conds(&f, &[("dynamic", "yes")]);
        assert_eq!(c.get("dyn"), Some(&true));
        assert_eq!(c.get("nondyn"), Some(&false));
        // Nama duplikat kemunculan pertama menang (pola Batch 15).
        let mut values = HashMap::new();
        values.insert("Mangle:b197".to_string(), "yes".to_string());
        values.insert("Mangle:u56".to_string(), "fin=1".to_string());
        values.insert("Mangle:u49".to_string(), "1".to_string());
        values.insert("Mangle:u4a".to_string(), "5".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("TCP Flags").map(String::as_str), Some("yes"));
        assert_eq!(nv.get("Address Type").map(String::as_str), Some("1"));
    }

    #[test]
    fn batch16_mangle4_action_deck_alias_combo() {
        let Some(f) = form16(4) else { return };
        // Action Mangle 21 pilihan; icons bersama 28 tanpa ikon
        // sniff TZSP/PC, clear DF, route (7/8/39/41).
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 21);
        assert_eq!(field::display(&action.spec, "30"), "mark packet");
        assert_eq!(field::display(&action.spec, "36"), "mark routing");
        assert_eq!(field::parse(&action.spec, "route").unwrap(), "41");
        for bogus in ["11", "20", "21", "38"] {
            assert!(field::parse(&action.spec, bogus).is_err(), "kunci {bogus} bukan Mangle");
        }
        let icons = f.node.get("icons").and_then(|v| match v {
            Jg::Object(pairs) => Some(pairs),
            _ => None,
        }).expect("icons Mangle");
        assert_eq!(icons.len(), 28);
        for missing in ["7", "8", "39", "41"] {
            assert!(icons.iter().all(|(k, _)| k != missing), "ikon {missing} tidak ada");
        }
        // Deck 13 pane selon Action.
        let deck = find_node(&f.node, "deck").expect("deck Action Mangle");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Action"));
        assert_eq!(deck.get("panes").and_then(|p| p.as_array()).map(|p| p.len()), Some(13));
        for (value, pane) in [("1", 0), ("5", 1), ("6", 1), ("30", 2), ("31", 3),
                              ("36", 4), ("32", 5), ("33", 6), ("35", 7), ("37", 8),
                              ("34", 9), ("39", 10), ("41", 11), ("7", 12), ("8", 12)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), pane,
                       "deck Mangle {value}");
        }
        // Passthrough: satu bool asli def yes di pane mark packet
        // + 9 alias di pane lain, target alias = field yang sama
        // (fix generik Batch 16 di cond.rs), bukan 10 nilai wire.
        let passthrough: Vec<&Field> =
            f.fields.iter().filter(|x| x.name == "Passthrough").collect();
        assert_eq!(passthrough.len(), 1);
        assert_eq!(passthrough[0].id, "b3f1");
        assert_eq!(passthrough[0].ty, "bool");
        assert_eq!(passthrough[0].spec.default_canonical(), "yes");
        fn count_alias(node: &Jg) -> usize {
            match node {
                Jg::Array(items) => items.iter().map(count_alias).sum(),
                Jg::Object(pairs) => {
                    let here = usize::from(
                        node.get("type").and_then(|t| t.as_str()) == Some("alias")
                            && node.get("name").and_then(|n| n.as_str()) == Some("Passthrough"),
                    );
                    here + pairs.iter().map(|(_, v)| count_alias(v)).sum::<usize>()
                }
                _ => 0,
            }
        }
        assert_eq!(count_alias(&f.node), 9);
        let aliases = cond::collect_alias_targets(&f.node);
        assert_eq!(aliases.len(), 1);
        assert_eq!(
            aliases["Passthrough"].get("id").and_then(|v| v.as_str()),
            Some("b3f1")
        );
        // Mark baru: packet/conn string dinamis, routing enm
        // dinamis ber-pred slot usage belum dipilih.
        assert!(by_id(&f, "s3e9").spec.options.is_empty(), "dinamis packet mark");
        assert!(by_id(&f, "s3ec").spec.options.is_empty(), "dinamis conn mark");
        let routing = by_id(&f, "u3f0");
        assert_eq!(routing.ty, "enm");
        assert!(routing.spec.options.is_empty(), "dinamis routing mark");
        assert_eq!(routing.spec.default_canonical(), "");
        // Enm combo editable (fix Batch 16 field.rs): nilai
        // khusus label + angka bebas berbatas anak number.
        let mss = by_id(&f, "u3eb");
        assert_eq!(mss.name, "New TCP MSS");
        assert_eq!(mss.spec.children.len(), 1);
        assert_eq!(mss.spec.children[0].ty, "number");
        assert_eq!(mss.spec.children[0].max, Some(65535));
        assert_eq!(field::display(&mss.spec, "65535"), "clamp to pmtu");
        assert_eq!(field::parse(&mss.spec, "clamp to pmtu").unwrap(), "65535");
        assert_eq!(field::parse(&mss.spec, "1400").unwrap(), "1400");
        assert_eq!(field::display(&mss.spec, "1400"), "1400");
        assert!(field::parse(&mss.spec, "65536").is_err());
        assert!(field::parse(&mss.spec, "bogus").is_err());
        let dscp = by_id(&f, "u3f3");
        assert_eq!(field::display(&dscp.spec, "255"), "from priority");
        assert_eq!(field::parse(&dscp.spec, "from priority to high 3 bits").unwrap(), "254");
        assert_eq!(field::parse(&dscp.spec, "46").unwrap(), "46");
        assert!(field::parse(&dscp.spec, "64").is_err(), "di atas max anak 63");
        let priority = by_id(&f, "u3f2");
        assert_eq!(field::display(&priority.spec, "65536"), "from dscp");
        assert_eq!(field::parse(&priority.spec, "from ingress").unwrap(), "65537");
        assert_eq!(field::parse(&priority.spec, "5").unwrap(), "5");
        assert_eq!(field::display(&priority.spec, "5"), "5");
        // TTL Action radio enm + New TTL maks 255.
        let ttl_action = by_id(&f, "u3ee");
        assert_eq!(
            field_node(&f.node, "u3ee").unwrap().get("radio").and_then(|v| match v {
                Jg::Num(n) => Some(*n as i64),
                _ => None,
            }),
            Some(1)
        );
        assert_eq!(field::parse(&ttl_action.spec, "increment").unwrap(), "1");
        assert_eq!(by_id(&f, "u3ef").spec.max, Some(255));
        assert!(field::parse(&by_id(&f, "u3ef").spec, "256").is_err());
        // Route Dst. ipaddr zeroinvalid: 0.0.0.0 ditolak.
        let route_dst = by_id(&f, "u3f4");
        assert!(route_dst.spec.zero_invalid);
        assert_eq!(field::parse(&route_dst.spec, "192.168.88.1").unwrap(), "192.168.88.1");
        assert!(field::parse(&route_dst.spec, "0.0.0.0").is_err());
        // Sniff: target ipaddr + port + ID on snifpc (Action=8
        // sniff PC saja, bukan 7 sniff TZSP).
        assert_eq!(by_id(&f, "u6e").ty, "ipaddr");
        assert_eq!(by_id(&f, "u6f").spec.max, Some(65535));
        assert_eq!(
            field_node(&f.node, "u70").unwrap().get("on").and_then(|v| v.as_str()),
            Some("snifpc")
        );
        for (value, snifpc) in [("7", false), ("8", true), ("30", false)] {
            let c = conds(&f, &[("Action", value)]);
            assert_eq!(c.get("snifpc"), Some(&snifpc), "snifpc action {value}");
        }
        // Statistics ro + graphbox + doit reset mock.
        assert!(by_name(&f, "Bytes").read_only);
        assert!(by_name(&f, "Packets").read_only);
        assert!(find_node(&f.node, "graphbox").is_some());
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
    }

    #[test]
    fn batch16_mangle5_daftar_chain_lookup() {
        let Some(f) = form16(5) else { return };
        assert_form(&f, "Firewall [20,6]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 6]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Sumber dinamis Chain/Jump Target/filter Mangle form[4];
        // tiga daftar chain Firewall beda path per tabel rule.
        let Some(mangle) = form16(4) else { return };
        assert_eq!(
            dynamic_paths(&mangle).iter().filter(|p| **p == form_path(&f)).count(),
            3
        );
        assert_ne!(form_path(&f), vec![20, 2]);
        assert_ne!(form_path(&f), vec![20, 4]);
        assert_ne!(f.title, mangle.title);
    }
    // ================= Batch 17: IP Firewall III =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    fn batch17_menu() -> Option<Menu> {
        let menu = descriptor_menu_group("roteros.jg", "IP", "Firewall")?;
        assert_eq!(menu.forms.len(), 14, "menu Firewall 7.25.2 = 14 form");
        Some(menu)
    }

    fn form17(idx: usize) -> Option<Form> {
        // Indeks absolut descriptor (6..=13).
        batch17_menu().map(|m| m.forms[idx].clone())
    }

    #[test]
    fn batch17_agregat_8_form_202_field() {
        let Some(menu) = batch17_menu() else { return };
        assert_eq!(menu.group, "IP");
        assert_eq!(menu_key(&menu), "IP>Firewall");
        let forms: Vec<&Form> = menu.forms[6..14].iter().collect();
        assert_eq!(forms.len(), 8);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 202);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Raw",
                "Firewall [20,86]",
                "Service Ports",
                "Connections",
                "Tracking",
                "Address Lists",
                "Firewall [20,34]",
                "Layer7 Protocols"
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![130, 1, 4, 37, 21, 6, 1, 2]);
        // Tujuh map + satu item singleton (Tracking).
        assert_eq!(forms.iter().filter(|f| f.ty == "map").count(), 7);
        assert_eq!(forms.iter().filter(|f| f.ty == "item").count(), 1);
        // Dua hide (daftar chain + daftar nama list lookup), satu
        // ro+removable (Connections), satu nonaddable (Service
        // Ports), nol nonpublic.
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 2);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 1);
        // Komposisi matcher Raw lebih ramping dari Filter/Mangle:
        // 31 opt + 28 not + 5 group, semuanya bool wire; 2 field
        // ro (Bytes/Packets Statistics).
        let raw = forms[0];
        assert_eq!(raw.fields.iter().filter(|x| x.ty == "opt-bool").count(), 31);
        assert_eq!(raw.fields.iter().filter(|x| x.ty == "not").count(), 28);
        assert_eq!(raw.fields.iter().filter(|x| x.ty == "group").count(), 5);
        for x in raw.fields.iter().filter(|x| matches!(x.ty.as_str(), "group" | "not")) {
            assert_eq!(x.spec.ty, "bool", "{} {} spec bool", x.name, x.id);
            assert_eq!(x.spec.default_canonical(), "no", "{} {}", x.name, x.id);
        }
        assert_eq!(raw.fields.iter().filter(|x| x.read_only).count(), 2);
        // Id unik di dalam form kecuali Connections: statusbar
        // Max Entries memakai id ue yang sama dengan Reply Dst.
        // Port (satu nilai wire, default pertama menang).
        for f in &forms {
            let uniq: std::collections::BTreeSet<&str> =
                f.fields.iter().map(|x| x.id.as_str()).collect();
            let dup = if f.title == "Connections" { 1 } else { 0 };
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
        }
        let conn = forms[3];
        let ue: Vec<&Field> = conn.fields.iter().filter(|x| x.id == "ue").collect();
        assert_eq!(ue.len(), 2);
        assert_eq!(ue[0].name, "Reply Dst. Port");
        assert_eq!(ue[1].name, "Max Entries");
        assert_eq!(defaults_map(&conn.fields).len(), 36);
        // Id dipakai ulang antar form beda arti: identitas nilai
        // wajib judul form + id, bukan id saja — sfe0010 Name
        // lookup vs List Address Lists vs Name Layer7; u11 satuan
        // Limit Raw vs ICMP Code Connections vs Enabled Tracking.
        assert_eq!(by_id(forms[1], "sfe0010").name, "Name");
        assert_eq!(by_id(forms[5], "sfe0010").name, "List");
        assert_eq!(by_id(forms[7], "sfe0010").name, "Name");
        assert_eq!(by_id(forms[0], "u11").ty, "enm");
        assert_eq!(by_id(forms[3], "u11").name, "ICMP Code");
        assert_eq!(by_id(forms[4], "u11").name, "Enabled");
        let mut values = HashMap::new();
        values.insert("Address Lists:sfe0010".to_string(), "daftar-mock".to_string());
        values.insert("Layer7 Protocols:sfe0010".to_string(), "l7-mock".to_string());
        assert_eq!(
            name_values_map(forms[5], &values).get("List").map(String::as_str),
            Some("daftar-mock")
        );
        assert_eq!(
            name_values_map(forms[7], &values).get("Name").map(String::as_str),
            Some("l7-mock")
        );
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch17_raw6_general_map_cond_dynamic() {
        let Some(f) = form17(6) else { return };
        assert_form(&f, "Raw", "map", 130, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Raw Rule");
        assert_eq!(form_path(&f), vec![20, 87]);
        assert_eq!(node_str(&f, "iconon"), "Action");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]
        );
        assert_map_crud(&f);
        // nameval concat Src:Port -> Dst:Port sama tabel rule lain.
        let nameval = f.node.get("nameval").expect("nameval Raw");
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some("->"));
        // Chain dinamis daftar chain Raw [20,86] def prerouting;
        // filter/columnalias descriptor utuh.
        let chain = by_name(&f, "Chain");
        assert_eq!(chain.spec.default_canonical(), "prerouting");
        assert!(chain.spec.options.is_empty() && chain.spec.specials.is_empty());
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("Chain"));
        assert_eq!(
            dynamic_paths(&f).iter().filter(|p| **p == vec![20, 86]).count(),
            3,
            "Chain + Jump Target + filter"
        );
        // Sumber dinamis bersama matcher: interface [20,0],
        // interface list [20,90], address list [20,34].
        for path in [vec![20, 0], vec![20, 90], vec![20, 34]] {
            assert!(dynamic_paths(&f).contains(&path), "dinamis {path:?}");
        }
        // Raw bekerja sebelum connection tracking: tidak ada
        // matcher mark/Layer7/connection-state (sumber dinamisnya
        // pun tidak dirujuk), tidak ada Hw. Offload.
        for path in [vec![20, 13], vec![20, 14], vec![44, 20], vec![20, 45]] {
            assert!(!dynamic_paths(&f).contains(&path), "Raw tanpa dinamis {path:?}");
        }
        for name in ["Connection State", "Connection NAT State", "Hw. Offload"] {
            assert!(
                f.fields.iter().all(|x| x.name != name),
                "Raw tidak punya {name}"
            );
        }
        // Cond protokol bersama: default mati, tcp/udp/icmp
        // mengikuti Protocol-Num, inversi menyembunyikan.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        for name in ["tcp", "tcpudp", "icmp"] {
            assert_eq!(c.get(name), Some(&false), "cond {name} default");
        }
        for (num, tcp, tcpudp, icmp) in [
            ("6", true, true, false),
            ("17", false, true, false),
            ("1", false, false, true),
        ] {
            let c = conds(
                &f,
                &[("Protocol", "yes"), ("Protocol-Not", "no"), ("Protocol-Num", num)],
            );
            assert_eq!(c.get("tcp"), Some(&tcp), "tcp proto {num}");
            assert_eq!(c.get("tcpudp"), Some(&tcpudp), "tcpudp proto {num}");
            assert_eq!(c.get("icmp"), Some(&icmp), "icmp proto {num}");
        }
        let c = conds(
            &f,
            &[("Protocol", "yes"), ("Protocol-Not", "yes"), ("Protocol-Num", "6")],
        );
        assert_eq!(c.get("tcp"), Some(&false), "inversi aktif menyembunyikan tcp");
        // Cond dyn/nondyn slot dynamic.
        let c = conds(&f, &[("dynamic", "yes")]);
        assert_eq!(c.get("dyn"), Some(&true));
        assert_eq!(c.get("nondyn"), Some(&false));
        // Any. Port numberrangelist max 65535 per elemen, on tcpudp.
        let any_port = by_id(&f, "U64");
        assert_eq!(any_port.ty, "numberrangelist");
        assert_eq!(any_port.spec.max, Some(65535));
        assert_eq!(
            field::parse(&any_port.spec, "80,443,8000..8010").unwrap(),
            "80,443,8000..8010"
        );
        assert!(field::parse(&any_port.spec, "65536").is_err());
        assert_eq!(
            field_node(&f.node, "b1b9").unwrap().get("on").and_then(|v| v.as_str()),
            Some("tcpudp")
        );
        // Content opt hide:1 + string bebas; TLS Host string.
        assert_eq!(by_id(&f, "b19c").ty, "opt-bool");
        assert!(desc::node_flag(field_node(&f.node, "b19c").unwrap(), "hide"));
        assert_eq!(by_id(&f, "s22").ty, "string");
        assert_eq!(by_id(&f, "s450").ty, "string", "TLS Host");
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "enable").is_some());
        assert!(find_node(&f.node, "invalid").is_some());
        assert!(find_node(&f.node, "dynamic").is_some());
    }

    #[test]
    fn batch17_raw6_action_deck_timeout() {
        let Some(f) = form17(6) else { return };
        // Action Raw 9 pilihan berkunci lompat termasuk no track
        // (42, khas Raw); reject/fasttrack bukan pilihan Raw.
        let action = by_name(&f, "Action");
        assert_eq!(action.spec.options.len(), 9);
        assert_eq!(action.spec.default_canonical(), "0");
        assert_eq!(field::display(&action.spec, "42"), "no track");
        assert_eq!(field::parse(&action.spec, "drop").unwrap(), "10");
        assert_eq!(
            field::parse(&action.spec, "add src to address list").unwrap(),
            "5"
        );
        for bogus in ["11", "20", "40"] {
            assert!(field::parse(&action.spec, bogus).is_err(), "kunci {bogus} bukan Raw");
        }
        // Peta icons bersama 28 memuat ikon semua pilihan Raw
        // (termasuk 42 no track) — beda NAT/Mangle Batch 16.
        let icons = f.node.get("icons").and_then(|v| match v {
            Jg::Object(pairs) => Some(pairs),
            _ => None,
        }).expect("icons Raw");
        assert_eq!(icons.len(), 28);
        for (wire, _) in &action.spec.options {
            assert!(
                icons.iter().any(|(k, _)| k == wire),
                "ikon action Raw {wire} ada"
            );
        }
        // Deck selon Action 3 pane, termasuk pane Reject With
        // vals[11] yang tidak terjangkau dari pilihan Action Raw
        // (salinan descriptor bersama) — tidak dikarang pilihan.
        // Action tanpa pane (accept/drop/no track) jatuh ke pane
        // manual, pola deck Batch 15.
        let deck = find_node(&f.node, "deck").expect("deck Action Raw");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Action"));
        assert_eq!(deck.get("panes").and_then(|p| p.as_array()).map(|p| p.len()), Some(3));
        for (value, pane) in [("11", 0), ("1", 1), ("5", 2), ("6", 2)] {
            let nv: HashMap<String, String> =
                [("Action".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), pane,
                       "deck Raw {value}");
        }
        let nv: HashMap<String, String> =
            [("Action".to_string(), "42".to_string())].into_iter().collect();
        assert_eq!(
            cond::deck_active(deck, &nv, &HashMap::new(), 1),
            1,
            "no track tanpa pane: manual fallback"
        );
        // Log bool + Log Prefix string max 31 opt.
        assert_eq!(by_id(&f, "b80").ty, "bool");
        assert_eq!(by_id(&f, "b80").spec.default_canonical(), "no");
        let prefix = by_id(&f, "s2d");
        assert_eq!(prefix.ty, "string");
        assert_eq!(prefix.spec.max, Some(31));
        assert!(prefix.spec.optional, "Log Prefix opt:1");
        // Jump Target dinamis daftar chain Raw [20,86]; Address
        // List dinamis [20,34] (form[12] batch ini).
        assert!(by_id(&f, "s29").spec.options.is_empty(), "dinamis jump target");
        assert!(by_id(&f, "s5b").spec.options.is_empty(), "dinamis address list");
        // Timeout interval ber-specials none dynamic=0 / none
        // static=sentinel di atas max descriptor: label khusus
        // tetap parse/display utuh, durasi biasa berbatas max.
        let timeout = by_id(&f, "u5d");
        assert_eq!(timeout.ty, "interval");
        assert_eq!(timeout.spec.max, Some(21474836));
        assert_eq!(field::display(&timeout.spec, "0"), "none dynamic");
        assert_eq!(field::parse(&timeout.spec, "none dynamic").unwrap(), "0");
        assert_eq!(field::display(&timeout.spec, "4294967295"), "none static");
        assert_eq!(
            field::parse(&timeout.spec, "none static").unwrap(),
            "4294967295"
        );
        assert_eq!(field::parse(&timeout.spec, "1d").unwrap(), "86400");
        assert!(field::parse(&timeout.spec, "21474837").is_err(), "di atas max");
        // Statistics ro + graphbox + doit reset mock.
        assert!(by_name(&f, "Bytes").read_only);
        assert!(by_name(&f, "Packets").read_only);
        assert!(find_node(&f.node, "graphbox").is_some());
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
    }

    #[test]
    fn batch17_raw7_daftar_chain_lookup() {
        let Some(f) = form17(7) else { return };
        assert_form(&f, "Firewall [20,86]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 86]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Sumber dinamis Chain/Jump Target/filter Raw form[6];
        // empat daftar chain Firewall beda path per tabel rule.
        let Some(raw) = form17(6) else { return };
        assert_eq!(
            dynamic_paths(&raw).iter().filter(|p| **p == form_path(&f)).count(),
            3
        );
        for other in [vec![20, 2], vec![20, 4], vec![20, 6]] {
            assert_ne!(form_path(&f), other);
        }
        assert_ne!(f.title, raw.title);
    }

    #[test]
    fn batch17_service8_nonaddable_cond_sip() {
        let Some(f) = form17(8) else { return };
        // nonaddable tapi tidak ro: baris bawaan bisa diedit,
        // tambah tertutup, hapus mengikuti gerbang tambah.
        assert_form(&f, "Service Ports", "map", 4, false, true, false, false);
        assert_eq!(node_str(&f, "name"), "Firewalling Service");
        assert_eq!(form_path(&f), vec![20, 33]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_map_crud(&f);
        // Name ro (identitas layanan bawaan), Ports bisa diedit.
        let name = by_name(&f, "Name");
        assert_eq!(name.id, "s1");
        assert!(name.read_only, "Name Service Ports ro");
        // Ports multinumber max:8 = batas jumlah elemen; batas
        // nilai port 1..65535 ada di anak number-nya.
        let ports = by_id(&f, "U2");
        assert_eq!(ports.ty, "multinumber");
        assert_eq!(ports.spec.max, Some(8));
        assert_eq!(ports.spec.children.len(), 1);
        assert_eq!(ports.spec.children[0].ty, "number");
        assert_eq!(ports.spec.children[0].min, Some(1));
        assert_eq!(ports.spec.children[0].max, Some(65535));
        assert_eq!(field::parse(&ports.spec, "5060,5061").unwrap(), "5060,5061");
        assert_eq!(
            field::parse(&ports.spec, "1,2,3,4,5,6,7,8").unwrap(),
            "1,2,3,4,5,6,7,8"
        );
        assert!(
            field::parse(&ports.spec, "1,2,3,4,5,6,7,8,9").is_err(),
            "sembilan elemen melebihi max:8"
        );
        assert!(field::parse(&ports.spec, "0").is_err(), "di bawah min anak");
        assert!(field::parse(&ports.spec, "65536").is_err(), "di atas max anak");
        // Cond sip pred string atas Name (hidedynamicly): field
        // SIP hanya tampil untuk baris bernama sip.
        for (value, sip) in [("sip", true), ("ftp", false), ("", false)] {
            let c = conds(&f, &[("Name", value)]);
            assert_eq!(c.get("sip"), Some(&sip), "cond sip Name={value}");
        }
        for id in ["b3", "u4"] {
            assert_eq!(
                field_node(&f.node, id).unwrap().get("on").and_then(|v| v.as_str()),
                Some("sip"),
                "{id} on sip"
            );
        }
        assert_eq!(by_id(&f, "b3").ty, "bool");
        assert_eq!(by_id(&f, "u4").ty, "interval");
        assert_eq!(field::parse(&by_id(&f, "u4").spec, "1h").unwrap(), "3600");
        assert!(find_node(&f.node, "enable").is_some());
        assert!(find_node(&f.node, "invalid").is_some());
    }

    #[test]
    fn batch17_connections9_ro_removable_deck_statusbar() {
        let Some(f) = form17(9) else { return };
        // ro + removable: tambah/edit tertutup, hapus baris
        // koneksi tetap terbuka descriptor (pola LTE Batch 9).
        assert_form(&f, "Connections", "map", 37, false, false, true, true);
        assert_eq!(node_str(&f, "name"), "Connection");
        assert_eq!(form_path(&f), vec![20, 32]);
        assert_eq!(node_num(&f, "autorefresh"), Some(5000));
        assert_eq!(node_num(&f, "maxobjs"), Some(10000));
        assert_eq!(
            node_str(&f, "maxobjsmsg"),
            "There are too many records to show them all."
        );
        // Tab pertama descriptor langsung General: tidak ada tab
        // Umum implisit seperti tabel rule.
        assert_eq!(tabs(&f), vec!["General", "Statistics"]);
        assert_map_crud(&f);
        // nameval concat Src. Address -> Dst. Address.
        let nameval = f.node.get("nameval").expect("nameval Connections");
        assert_eq!(nameval.get("first").and_then(|t| t.as_str()), Some("Src. Address"));
        assert_eq!(nameval.get("sep").and_then(|t| t.as_str()), Some("->"));
        // Protocol number ber-specials label protokol.
        let proto = by_id(&f, "u1");
        assert_eq!(proto.ty, "number");
        assert_eq!(field::display(&proto.spec, "6"), "tcp");
        assert_eq!(field::parse(&proto.spec, "udp").unwrap(), "17");
        // Deck selon Protocol: pane TCP State (6) vs ICMP (1);
        // protokol lain tanpa pane jatuh ke manual.
        let deck = find_node(&f.node, "deck").expect("deck Connections");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Protocol"));
        assert_eq!(deck.get("panes").and_then(|p| p.as_array()).map(|p| p.len()), Some(2));
        for (value, pane) in [("6", 0), ("1", 1)] {
            let nv: HashMap<String, String> =
                [("Protocol".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), pane,
                       "deck Connections proto {value}");
        }
        let nv: HashMap<String, String> =
            [("Protocol".to_string(), "17".to_string())].into_iter().collect();
        assert_eq!(
            cond::deck_active(deck, &nv, &HashMap::new(), 1),
            1,
            "udp tanpa pane: manual fallback"
        );
        // TCP State enm opt label kosong tunggal di indeks 0:
        // tampil kosong dan round-trip-nya utuh (pola Batch 14).
        let tcp_state = by_id(&f, "uf");
        assert_eq!(tcp_state.spec.options.len(), 10);
        assert!(tcp_state.spec.optional, "TCP State opt:1");
        assert_eq!(tcp_state.spec.default_canonical(), "0");
        assert_eq!(field::display(&tcp_state.spec, "0"), "");
        assert_eq!(field::parse(&tcp_state.spec, "").unwrap(), "0");
        assert_eq!(field::display(&tcp_state.spec, "3"), "established");
        assert_eq!(field::parse(&tcp_state.spec, "time wait").unwrap(), "7");
        // ICMP Type enm lubang label kosong ganda: tampil nilai
        // wire, input kosong ditolak (pola Batch 14/15).
        let icmp_type = by_id(&f, "u10");
        assert_eq!(icmp_type.spec.options.len(), 19);
        assert_eq!(field::display(&icmp_type.spec, "8"), "echo request");
        assert_eq!(field::display(&icmp_type.spec, "1"), "1");
        assert!(field::parse(&icmp_type.spec, "").is_err(), "lubang bukan pilihan");
        // Statistik tuple big*: rate/bytes/packets orig+repl,
        // anak tuple tanpa nama tetap terkumpul per id.
        for (id, ty) in [
            ("q29", "bigbitrate"), ("q2a", "bigbitrate"),
            ("q20", "bigbytes"), ("q24", "bigbytes"),
            ("q1f", "bigdecimal"), ("q23", "bigdecimal"),
            ("q22", "bigbytes"), ("q26", "bigbytes"),
            ("q21", "bigdecimal"), ("q25", "bigdecimal"),
        ] {
            assert_eq!(by_id(&f, id).ty, ty, "{id}");
        }
        // Sepuluh flag ber-hint huruf kolom (E/S/A/C/D/F/s/d/H/h).
        let flags: Vec<&Field> = f.fields.iter().filter(|x| x.ty == "flag").collect();
        assert_eq!(flags.len(), 10);
        let hints: Vec<&str> = flags.iter().map(|x| x.spec.hint.as_str()).collect();
        assert_eq!(hints, vec!["E", "S", "A", "C", "D", "F", "s", "d", "H", "h"]);
        for x in &flags {
            assert_eq!(x.spec.default_canonical(), "no", "flag {}", x.name);
        }
        assert_eq!(field::parse(&by_id(&f, "b1e").spec, "yes").unwrap(), "yes");
        // Statusbar ber-path Tracking [20,17]: Max Entries id ue
        // bentrok dengan Reply Dst. Port — satu nilai wire,
        // default kemunculan pertama (port min 1) menang.
        let statusbar = find_node(&f.node, "statusbar").expect("statusbar Connections");
        assert_eq!(
            statusbar.get("path").and_then(|p| p.as_array()).map(|a| {
                a.iter()
                    .filter_map(|v| match v {
                        Jg::Num(n) => Some(*n as i64),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            }),
            Some(vec![20, 17])
        );
        assert_eq!(defaults_map(&f.fields)["ue"], "1");
        let mut values = HashMap::new();
        values.insert("Connections:ue".to_string(), "443".to_string());
        let nv = name_values_map(&f, &values);
        assert_eq!(nv.get("Reply Dst. Port").map(String::as_str), Some("443"));
        assert_eq!(nv.get("Max Entries").map(String::as_str), Some("443"));
    }

    #[test]
    fn batch17_tracking10_item_interval() {
        let Some(f) = form17(10) else { return };
        assert_form(&f, "Tracking", "item", 21, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Connection Tracking");
        assert_eq!(form_path(&f), vec![20, 17]);
        // Item singleton mock: apply Enabled berubah, undo kembali.
        assert_item(&f, "u11", "2");
        // Enabled enm auto/yes/no def auto.
        let enabled = by_id(&f, "u11");
        assert_eq!(enabled.spec.options.len(), 3);
        assert_eq!(enabled.spec.default_canonical(), "0");
        assert_eq!(field::display(&enabled.spec, "0"), "auto");
        assert_eq!(field::parse(&enabled.spec, "no").unwrap(), "2");
        assert!(field::parse(&enabled.spec, "3").is_err());
        assert_eq!(by_id(&f, "b5c").ty, "bool", "Loose TCP Tracking");
        assert_eq!(by_id(&f, "b190").ty, "bool", "Liberal TCP Tracking");
        // Empat belas timeout interval skala 100 (wire = centi-
        // detik): 1.50s <-> 150, detik polos dikalikan skala.
        let intervals: Vec<&Field> =
            f.fields.iter().filter(|x| x.ty == "interval").collect();
        assert_eq!(intervals.len(), 14);
        for x in &intervals {
            assert_eq!(x.spec.scale, 100, "{} skala", x.name);
        }
        let syn = by_id(&f, "u2");
        assert_eq!(field::parse(&syn.spec, "1.50s").unwrap(), "150");
        assert_eq!(field::display(&syn.spec, "150"), "1.50s");
        assert_eq!(field::parse(&syn.spec, "30").unwrap(), "3000");
        assert_eq!(field::display(&syn.spec, "3000"), "30s");
        // Empat counter entri ro; Max Entries id ue di sini
        // sumber asli statusbar Connections form[9].
        for id in ["ue", "uf", "uce", "ucf"] {
            assert!(by_id(&f, id).read_only, "{id} ro");
        }
        assert_eq!(by_id(&f, "ue").name, "Max Entries");
        let Some(conn) = form17(9) else { return };
        assert_eq!(form_path(&f), vec![20, 17]);
        assert!(conn.fields.iter().any(|x| x.id == "ue" && x.name == "Max Entries"));
    }

    #[test]
    fn batch17_addrlist11_map_union_dynamic() {
        let Some(f) = form17(11) else { return };
        assert_form(&f, "Address Lists", "map", 6, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Firewall Address List");
        assert_eq!(form_path(&f), vec![20, 35]);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_str(&f, "nameval"), "List");
        assert_eq!(node_str(&f, "treeon"), "Parent");
        assert_map_crud(&f);
        // List string dinamis daftar nama list [20,34]; filter
        // filteron List sumber yang sama.
        let list = by_id(&f, "sfe0010");
        assert_eq!(list.ty, "string");
        assert!(list.spec.options.is_empty(), "dinamis nama list");
        assert_eq!(
            dynamic_paths(&f).iter().filter(|p| **p == vec![20, 34]).count(),
            2,
            "List + filter"
        );
        let filter = find_node(&f.node, "filter").unwrap();
        assert_eq!(filter.get("filteron").and_then(|v| v.as_str()), Some("List"));
        // Parent number nonpublic def sentinel (akar pohon).
        let parent = by_id(&f, "u9");
        assert_eq!(parent.ty, "number");
        assert!(parent.nonpublic, "Parent nonpublic");
        assert_eq!(parent.spec.default_canonical(), "4294967295");
        // Address union single: network range/maskid atau string
        // hostname; kedua varian terkumpul, union bukan field.
        let union = find_node(&f.node, "union").expect("union Address");
        assert_eq!(union.get("name").and_then(|n| n.as_str()), Some("Address"));
        assert!(desc::node_flag(union, "single"));
        let network = by_id(&f, "u3");
        assert_eq!(network.ty, "network");
        assert!(network.spec.range_pair, "range:1 descriptor utuh");
        assert_eq!(
            field_node(&f.node, "u3").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u4")
        );
        assert_eq!(
            field::parse(&network.spec, "192.168.88.0/24").unwrap(),
            "192.168.88.0/24"
        );
        assert_eq!(
            field::parse(&network.spec, "192.168.88.10-192.168.88.20").unwrap(),
            "192.168.88.10-192.168.88.20"
        );
        assert_eq!(by_id(&f, "s8").ty, "string", "varian hostname union");
        // Timeout opt>interval max descriptor: kosong = tanpa
        // batas waktu, nilai durasi berbatas max.
        let timeout = by_id(&f, "u5");
        assert_eq!(timeout.ty, "opt>interval");
        assert_eq!(timeout.spec.default_canonical(), "");
        assert_eq!(field::parse(&timeout.spec, "").unwrap(), "");
        assert_eq!(field::parse(&timeout.spec, "1d").unwrap(), "86400");
        assert_eq!(field::display(&timeout.spec, "86400"), "1d");
        assert!(field::parse(&timeout.spec, "21474837").is_err(), "di atas max anak");
        // Creation Time dateandtime opt ro.
        let created = by_id(&f, "ua");
        assert_eq!(created.ty, "dateandtime");
        assert!(created.read_only, "Creation Time ro");
        assert!(created.spec.optional, "Creation Time opt:1");
        assert_eq!(field::display(&created.spec, "0"), "1970-01-01 00:00:00");
        assert!(find_node(&f.node, "enable").is_some());
        assert!(find_node(&f.node, "comment").is_some());
        assert!(find_node(&f.node, "dynamic").is_some());
    }

    #[test]
    fn batch17_addrlist12_daftar_nama_lookup() {
        let Some(f) = form17(12) else { return };
        assert_form(&f, "Firewall [20,34]", "map", 1, true, false, false, false);
        assert_eq!(node_str(&f, "name"), "");
        assert_eq!(form_path(&f), vec![20, 34]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(by_name(&f, "Name").id, "sfe0010");
        assert_map_crud(&f);
        // Sumber dinamis nama list: Address Lists form[11] (List
        // + filter) dan matcher/action tabel rule Batch 15-17.
        let Some(addr) = form17(11) else { return };
        assert_eq!(
            dynamic_paths(&addr).iter().filter(|p| **p == form_path(&f)).count(),
            2
        );
        let Some(raw) = form17(6) else { return };
        assert!(
            dynamic_paths(&raw).iter().filter(|p| **p == form_path(&f)).count() >= 3,
            "matcher src/dst + action Raw merujuk daftar ini"
        );
        assert_ne!(f.title, addr.title);
    }

    #[test]
    fn batch17_l7_13_map_script() {
        let Some(f) = form17(13) else { return };
        assert_form(&f, "Layer7 Protocols", "map", 2, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Firewall L7 Protocol");
        assert_eq!(form_path(&f), vec![20, 45]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_map_crud(&f);
        // Name string; Regexp script bebas (pola L7, bukan
        // dieksekusi mock): default kosong, isi apa adanya.
        assert_eq!(by_id(&f, "sfe0010").ty, "string");
        let regexp = by_id(&f, "s1");
        assert_eq!(regexp.ty, "script");
        assert_eq!(regexp.spec.default_canonical(), "");
        assert_eq!(
            field::parse(&regexp.spec, "^.*(video|stream).*$").unwrap(),
            "^.*(video|stream).*$"
        );
        assert_eq!(
            field::display(&regexp.spec, "^.*(video|stream).*$"),
            "^.*(video|stream).*$"
        );
        assert!(find_node(&f.node, "comment").is_some());
        // Sumber dinamis Layer7 matcher Filter/Mangle Batch 15-16
        // (Raw form[6] tidak merujuknya, dibuktikan di test Raw).
        let Some(menu) = batch17_menu() else { return };
        let filter = &menu.forms[0];
        assert!(dynamic_paths(filter).contains(&form_path(&f)));
    }
    // ================= Batch 18: Queues =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal. Belum
    // router nyata: tidak ada login/nilai perangkat di test ini.

    fn batch18_menu() -> Option<Menu> {
        // Menu top-level tanpa grup (group kosong), bukan grup IP.
        let menu = descriptor_menu_group("roteros.jg", "", "Queues")?;
        assert_eq!(menu.forms.len(), 4, "menu Queues 7.25.2 = 4 form");
        Some(menu)
    }

    fn form18(idx: usize) -> Option<Form> {
        batch18_menu().map(|m| m.forms[idx].clone())
    }

    #[test]
    fn batch18_agregat_4_form_141_field() {
        let Some(menu) = batch18_menu() else { return };
        assert_eq!(menu.group, "");
        assert_eq!(menu_key(&menu), ">Queues");
        assert!(!menu.nonpublic && menu.tree_visible(false));
        assert_eq!(menu.owner, "");
        let forms: Vec<&Form> = menu.forms.iter().collect();
        assert_eq!(forms.len(), 4);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 141);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec!["Simple Queues", "Interface Queues", "Queue Tree", "Queue Types"]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![65, 4, 22, 50]);
        // Empat map; nol hide/ro/nonpublic form, satu nonaddable
        // (Interface Queues), nol removable.
        assert_eq!(forms.iter().filter(|f| f.ty == "map").count(), 4);
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Field ro per form: statistik Simple 24, Interface 3,
        // statistik Tree 8, Types 0. Nonpublic: Load Simple+Tree.
        let ro: Vec<usize> = forms
            .iter()
            .map(|f| f.fields.iter().filter(|x| x.read_only).count())
            .collect();
        assert_eq!(ro, vec![24, 3, 8, 0]);
        let np: Vec<usize> = forms
            .iter()
            .map(|f| f.fields.iter().filter(|x| x.nonpublic).count())
            .collect();
        assert_eq!(np, vec![1, 0, 1, 0]);
        // Id duplikat di dalam form: statusbar u1/u2 bentrok
        // dengan field utama (Simple u1 tiga kali: Target
        // network + Parent + statusbar; Tree u1 dua kali).
        for (f, dup) in forms.iter().zip([2, 0, 1, 0]) {
            let uniq: std::collections::BTreeSet<&str> =
                f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
        }
        assert_eq!(
            forms[0].fields.iter().filter(|x| x.id == "u1").count(),
            3,
            "u1 Simple: network Target + Parent + statusbar"
        );
        // Id dipakai ulang antar form beda arti: identitas nilai
        // wajib judul form + id, bukan id saja.
        assert_eq!(by_id(forms[0], "s2").name, "Name");
        assert_eq!(by_id(forms[2], "s2").name, "Name");
        assert_eq!(by_id(forms[0], "Sc").name, "Packet Marks");
        assert_eq!(by_id(forms[2], "Sc").name, "Packet Marks");
        assert_eq!(by_id(forms[0], "u65").ty, "network");
        assert_eq!(by_id(forms[3], "u65").name, "BFIFO Queue Size");
        assert_eq!(by_id(forms[0], "uc9").name, "Total Uploaded Packets");
        assert_eq!(by_id(forms[3], "uc9").name, "PFIFO Queue Size");
        assert_eq!(by_id(forms[0], "ua").name, "Upload Queue Type");
        assert_eq!(by_id(forms[2], "ua").name, "Queue Type");
        let mut values = HashMap::new();
        values.insert("Simple Queues:ua".to_string(), "tipe-simple".to_string());
        values.insert("Queue Tree:ua".to_string(), "tipe-tree".to_string());
        assert_eq!(
            name_values_map(forms[0], &values).get("Upload Queue Type").map(String::as_str),
            Some("tipe-simple")
        );
        assert_eq!(
            name_values_map(forms[2], &values).get("Queue Type").map(String::as_str),
            Some("tipe-tree")
        );
        // Nama duplikat antar pane deck Queue Types (satu nama,
        // field wire berbeda per kind): kemunculan pertama
        // menang di name_values_map, pola Batch 15.
        for name in ["Limit", "Interval", "Target", "ECN", "CE Threshold", "Memory Limit"] {
            assert_eq!(
                forms[3].fields.iter().filter(|x| x.name == name).count(),
                2,
                "nama duplikat {name} Queue Types"
            );
        }
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch18_simple0_general_target_parent() {
        let Some(f) = form18(0) else { return };
        assert_form(&f, "Simple Queues", "map", 65, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Simple Queue");
        assert_eq!(form_path(&f), vec![20, 9]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "treeon"), "Parent");
        assert_eq!(node_str(&f, "prefix"), "queue");
        assert_eq!(node_str(&f, "iconon"), "Load");
        assert_eq!(node_num(&f, "ordered"), Some(1));
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(
            tabs(&f),
            vec!["General", "Advanced", "Statistics", "Traffic", "Total", "Total Statistics"]
        );
        // Ikon Load 0/1/2 descriptor utuh.
        let icons = f.node.get("icons").and_then(|v| match v {
            Jg::Object(pairs) => Some(pairs),
            _ => None,
        }).expect("icons Simple Queues");
        assert_eq!(icons.len(), 3);
        assert_map_crud(&f);
        // Tanpa definisi cond: tampil semua, tidak ada yang
        // disembunyikan cond di form ini.
        let nv = name_values_map(&f, &HashMap::new());
        assert!(cond::collect_conds(&f.node, &nv, &DeviceCaps::default()).is_empty());
        // Sumber dinamis: interface [20,0] Target+Dst, packet
        // marks [20,13], queue types [20,10] tiga kali, antrean
        // induk [20,9] (form ini sendiri). Node dynamic polos
        // (flag baris) tanpa path tidak ikut terhitung.
        for (path, n) in [
            (vec![20, 0], 2),
            (vec![20, 13], 1),
            (vec![20, 10], 3),
            (vec![20, 9], 1),
        ] {
            assert_eq!(
                dynamic_paths(&f).iter().filter(|p| **p == path).count(),
                n,
                "dinamis {path:?}"
            );
        }
        // Name tanpa min: default kosong sah.
        assert_eq!(by_id(&f, "s2").spec.default_canonical(), "");
        // Target multi min:1 max:128 beranak union single
        // (network/network6/interface dinamis), optid b75
        // descriptor utuh bukan field tersendiri.
        let target = by_id(&f, "M72");
        assert_eq!(target.ty, "multi");
        assert_eq!(target.spec.min, Some(1));
        assert_eq!(target.spec.max, Some(128));
        assert_eq!(
            field_node(&f.node, "M72").unwrap().get("optid").and_then(|v| v.as_str()),
            Some("b75")
        );
        assert_eq!(target.spec.children.len(), 1);
        let union = &target.spec.children[0];
        assert_eq!(union.ty, "union");
        let variants: Vec<&str> = union.children.iter().map(|c| c.ty.as_str()).collect();
        assert_eq!(variants, vec!["network", "network6", "enm"]);
        assert!(union.children[2].dynamic_values, "varian interface dinamis");
        // Contoh elemen default dari varian pertama union,
        // bukan "1" fallback min (perbaikan generik Batch 18).
        assert_eq!(target.spec.default_canonical(), "192.168.88.0/24");
        assert_eq!(
            field::parse(&target.spec, "192.168.88.0/24,2001:db8::/64,ether1").unwrap(),
            "192.168.88.0/24,2001:db8::/64,ether1"
        );
        assert!(field::parse(&target.spec, "").is_err(), "min:1 elemen Target");
        let too_many = (0..129).map(|_| "ether1").collect::<Vec<_>>().join(",");
        assert!(field::parse(&target.spec, &too_many).is_err(), "max:128 elemen Target");
        // Anak union tanpa nama: nama jatuh ke id, maskid utuh.
        assert_eq!(by_id(&f, "u1").name, "u1");
        assert_eq!(by_id(&f, "u1").ty, "network");
        assert_eq!(
            field_node(&f.node, "u1").unwrap().get("maskid").and_then(|v| v.as_str()),
            Some("u2")
        );
        assert_eq!(by_id(&f, "a3").ty, "network6");
        assert_eq!(by_id(&f, "u5").ty, "enm");
        assert!(by_id(&f, "u5").spec.dynamic_values);
        // Dst. opt ber-id: bool pengaktif + union yang sama.
        let dst = by_id(&f, "b73");
        assert_eq!(dst.ty, "opt-bool");
        assert_eq!(dst.spec.default_canonical(), "no");
        assert_eq!(by_id(&f, "u65").ty, "network");
        assert_eq!(by_id(&f, "a70").ty, "network6");
        assert_eq!(by_id(&f, "u74").ty, "enm");
        // Max Limit tuple bigunit upload/download.
        for id in ["qd8", "q13c"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "bigunit");
            assert_eq!(x.spec.default_canonical(), "0");
            assert_eq!(field::parse(&x.spec, "10M").unwrap(), "10000000");
            assert_eq!(field::display(&x.spec, "10000000"), "10M");
            assert_eq!(field::parse(&x.spec, "1.5M").unwrap(), "1500000");
        }
        // Group Burst tanpa id (keys descriptor) bukan field;
        // group Time ber-id adalah bool pengaktif.
        let burst = find_node(&f.node, "group").expect("group Burst");
        assert_eq!(burst.get("name").and_then(|v| v.as_str()), Some("Burst"));
        assert!(burst.get("id").is_none());
        let time = by_id(&f, "b6d");
        assert_eq!(time.ty, "group");
        assert_eq!(time.spec.ty, "bool");
        assert_eq!(time.spec.default_canonical(), "no");
        let from = by_id(&f, "u6b");
        assert_eq!(from.ty, "interval");
        assert_eq!(from.spec.max, Some(86399));
        assert_eq!(field::parse(&from.spec, "8h").unwrap(), "28800");
        let to = by_id(&f, "u6c");
        assert_eq!(to.spec.default_canonical(), "86400");
        assert_eq!(field::display(&to.spec, "86400"), "1d");
        assert!(field::parse(&to.spec, "86401").is_err(), "di atas max Time To");
        // Days set def 127 = semua hari; label koma <-> bitmask.
        let days = by_id(&f, "u6a");
        assert_eq!(days.ty, "set");
        assert_eq!(days.spec.default_canonical(), "127");
        assert_eq!(
            field::display(&days.spec, "127"),
            "sun, mon, tue, wed, thu, fri, sat"
        );
        assert_eq!(field::parse(&days.spec, "mon,wed,fri").unwrap(), "42");
        assert_eq!(field::display(&days.spec, "42"), "mon, wed, fri");
        assert_eq!(field::display(&days.spec, "0"), "(none)");
        // Packet Marks multistring dinamis daftar mark [20,13].
        let marks = by_id(&f, "Sc");
        assert_eq!(marks.ty, "multistring");
        assert_eq!(marks.spec.max, Some(256));
        // Contoh elemen dari anak string min:1 ("mock"), pola Batch 13.
        assert_eq!(marks.spec.default_canonical(), "mock");
        assert_eq!(
            field::parse(&marks.spec, "mark-a,mark-b").unwrap(),
            "mark-a,mark-b"
        );
        // Priority 1..8 def 8; Bucket Size fixedpoint skala
        // 1000 def wire 100 = 0.100, batas raw 0..10000.
        let prio = by_id(&f, "u36");
        assert_eq!(prio.spec.default_canonical(), "8");
        assert!(field::parse(&prio.spec, "0").is_err());
        assert!(field::parse(&prio.spec, "9").is_err());
        let bucket = by_id(&f, "u37");
        assert_eq!(bucket.ty, "fixedpoint");
        assert_eq!(bucket.spec.scale, 1000);
        assert_eq!(bucket.spec.default_canonical(), "100");
        assert_eq!(field::display(&bucket.spec, "100"), "0.100");
        assert_eq!(field::parse(&bucket.spec, "0.25").unwrap(), "250");
        assert_eq!(field::parse(&bucket.spec, "10").unwrap(), "10000");
        assert!(field::parse(&bucket.spec, "10.001").is_err(), "di atas high bucket");
        // Queue Type enm dinamis def sentinel 4294967294 tanpa
        // defname: dipertahankan mentah, nama dinamis sah.
        let qtype = by_id(&f, "ua");
        assert_eq!(qtype.spec.default_canonical(), "4294967294");
        assert_eq!(field::display(&qtype.spec, "4294967294"), "4294967294");
        assert!(qtype.spec.options.is_empty() && qtype.spec.dynamic_values);
        assert_eq!(field::parse(&qtype.spec, "default-small").unwrap(), "default-small");
        // Parent defenum none=0 + dinamis antrean sendiri [20,9].
        let parent = by_name(&f, "Parent");
        assert_eq!(parent.id, "u1");
        assert_eq!(
            parent.spec.def_option,
            Some(("0".to_string(), "none".to_string()))
        );
        assert!(parent.spec.dynamic_values);
        assert_eq!(parent.spec.default_canonical(), "0");
        assert_eq!(field::display(&parent.spec, "0"), "none");
        assert_eq!(field::parse(&parent.spec, "none").unwrap(), "0");
        assert_eq!(field::parse(&parent.spec, "12345").unwrap(), "12345");
    }

    #[test]
    fn batch18_simple0_statistics_total_statusbar_torch() {
        let Some(f) = form18(0) else { return };
        // Statistik ro: bitrate/decimal/bytes/bigbytes.
        let rate = by_id(&f, "ucc");
        assert_eq!(rate.ty, "bitrate");
        assert!(rate.read_only && rate.spec.optional);
        assert_eq!(field::display(&rate.spec, "0"), "0bps");
        assert_eq!(field::parse(&rate.spec, "10Mbps").unwrap(), "10000000");
        assert_eq!(field::display(&rate.spec, "10000000"), "10Mbps");
        let packets = by_id(&f, "ucd");
        assert_eq!(packets.ty, "decimal");
        assert_eq!(field::parse(&packets.spec, "1.234").unwrap(), "1234");
        assert_eq!(field::display(&packets.spec, "1234"), "1.234");
        let queued = by_id(&f, "ucf");
        assert_eq!(queued.ty, "bytes");
        assert_eq!(field::parse(&queued.spec, "1KiB").unwrap(), "1024");
        assert_eq!(field::display(&queued.spec, "1024"), "1KiB");
        let total_bytes = by_id(&f, "qc8");
        assert_eq!(total_bytes.ty, "bigbytes");
        assert_eq!(field::parse(&total_bytes.spec, "1GiB").unwrap(), "1073741824");
        // Tab Total: field opt (kosong = tidak diset) kecuali
        // Total Queue Type sentinel dinamis.
        for id in ["q19f", "q1a0", "q1a1", "q1a2"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "bigunit", "{id}");
            assert!(x.spec.optional, "{id} opt");
            assert_eq!(field::parse(&x.spec, "").unwrap(), "");
        }
        assert_eq!(by_id(&f, "u56").spec.default_canonical(), "8");
        assert!(by_id(&f, "u56").spec.optional);
        assert_eq!(by_id(&f, "u54").spec.postfix, "s");
        assert_eq!(by_id(&f, "u55").spec.default_canonical(), "4294967294");
        // Graphbox Traffic: Byte Graph + Packet Graph.
        let graphbox = find_node(&f.node, "graphbox").expect("graphbox Traffic");
        let graphs = graphbox.get("graphs").and_then(|g| g.as_array()).unwrap();
        assert_eq!(graphs.len(), 2);
        assert_eq!(graphs[0].get("name").and_then(|v| v.as_str()), Some("Byte Graph"));
        assert_eq!(graphs[1].get("name").and_then(|v| v.as_str()), Some("Packet Graph"));
        // Flag baris + doit reset mock berlabel belum router nyata.
        for ty in ["enable", "invalid", "dynamic", "comment", "about"] {
            assert!(find_node(&f.node, ty).is_some(), "node {ty}");
        }
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
        // Statusbar ber-path Queue Tree [20,12] cmd 3: bytes u2
        // + decimal u1 tanpa nama; id u1 bentrok Target/Parent
        // — satu nilai wire, default kemunculan pertama
        // (network Target) menang di defaults_map.
        let statusbar = find_node(&f.node, "statusbar").expect("statusbar Simple");
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(
            match statusbar.get("cmd") {
                Some(Jg::Num(n)) => Some(*n as i64),
                _ => None,
            },
            Some(3)
        );
        assert_eq!(defaults_map(&f.fields)["u1"], "192.168.88.0/24");
        let load = by_id(&f, "ube");
        assert_eq!(load.name, "Load");
        assert!(load.nonpublic, "Load nonpublic untuk iconon");
        // Contextmenu Torch (Tools, autostart): link konversi
        // Target multi_network + Dst any_network + put MAC
        // Protocol descriptor apa adanya.
        assert_eq!(contextmenus(&f), vec!["Torch"]);
        let torch = find_node(&f.node, "contextmenu").expect("contextmenu Torch");
        assert_eq!(torch.get("group").and_then(|v| v.as_str()), Some("Tools"));
        assert_eq!(torch.get("open").and_then(|v| v.as_str()), Some("Torch"));
        assert_eq!(torch.get("tab").and_then(|v| v.as_str()), Some("Torch"));
        assert!(desc::node_flag(torch, "autostart"));
        let link = torch.get("link").and_then(|l| l.as_array()).unwrap();
        assert_eq!(link.len(), 3);
        assert_eq!(link[0].get("conv").and_then(|v| v.as_str()), Some("multi_network"));
        assert_eq!(link[0].get("aid").and_then(|v| v.as_str()), Some("M72"));
        assert_eq!(link[0].get("dst").and_then(|v| v.as_str()), Some("Src. Address"));
        assert_eq!(link[1].get("conv").and_then(|v| v.as_str()), Some("any_network"));
        assert_eq!(link[1].get("dst").and_then(|v| v.as_str()), Some("Dst. Address"));
        assert_eq!(link[2].get("conv").and_then(|v| v.as_str()), Some("put"));
        assert_eq!(link[2].get("dst").and_then(|v| v.as_str()), Some("MAC Protocol "));
    }

    #[test]
    fn batch18_interface1_nonaddable_defenum_berantai() {
        let Some(f) = form18(1) else { return };
        // nonaddable tapi tidak ro: baris interface bawaan bisa
        // diedit Queue Type-nya, tambah/hapus tertutup.
        assert_form(&f, "Interface Queues", "map", 4, false, true, false, false);
        assert_eq!(node_str(&f, "name"), "Interface Queue");
        assert_eq!(form_path(&f), vec![20, 0]);
        assert_eq!(node_str(&f, "nameval"), "Interface");
        assert_eq!(node_num(&f, "canreset"), Some(1));
        assert_eq!(tabs(&f), vec!["Umum"], "tanpa tab descriptor: Umum implisit");
        assert_map_crud(&f);
        let nv = name_values_map(&f, &HashMap::new());
        assert!(cond::collect_conds(&f.node, &nv, &DeviceCaps::default()).is_empty());
        // Path form ini sendiri adalah sumber dinamis daftar
        // interface [20,0]; Queue Types [20,10] tiga kali.
        assert_eq!(dynamic_paths(&f).iter().filter(|p| **p == vec![20, 0]).count(), 1);
        assert_eq!(dynamic_paths(&f).iter().filter(|p| **p == vec![20, 10]).count(), 3);
        // Interface enm dinamis ro, belum dipilih = kosong.
        let iface = by_id(&f, "ufe0001");
        assert_eq!(iface.ty, "enm");
        assert!(iface.read_only);
        assert!(iface.spec.dynamic_values && iface.spec.options.is_empty());
        assert_eq!(iface.spec.default_canonical(), "");
        assert_eq!(field::parse(&iface.spec, "ether1").unwrap(), "ether1");
        // Queue Type defenum no-queue=0 + dinamis Queue Types.
        let qtype = by_id(&f, "u1000c");
        assert_eq!(
            qtype.spec.def_option,
            Some(("0".to_string(), "no-queue".to_string()))
        );
        assert!(qtype.spec.dynamic_values);
        assert_eq!(qtype.spec.default_canonical(), "0");
        assert_eq!(field::display(&qtype.spec, "0"), "no-queue");
        assert_eq!(field::parse(&qtype.spec, "no-queue").unwrap(), "0");
        assert_eq!(field::parse(&qtype.spec, "pcq").unwrap(), "pcq");
        // Active Queue Type ro defenum BERANTAI: queue-tree
        // (4294967289) di luar, no-queue (0) di dalam, lalu
        // dinamis — kedua label statis terbaca (Batch 18).
        let active = by_id(&f, "u1003a");
        assert!(active.read_only);
        assert_eq!(
            active.spec.def_option,
            Some(("4294967289".to_string(), "queue-tree".to_string()))
        );
        assert_eq!(
            active.spec.options,
            vec![("0".to_string(), "no-queue".to_string())]
        );
        assert!(active.spec.dynamic_values);
        assert_eq!(active.spec.default_canonical(), "4294967289");
        assert_eq!(field::display(&active.spec, "4294967289"), "queue-tree");
        assert_eq!(field::parse(&active.spec, "queue-tree").unwrap(), "4294967289");
        assert_eq!(field::parse(&active.spec, "no-queue").unwrap(), "0");
        assert_eq!(field::parse(&active.spec, "7").unwrap(), "7");
        // Default Queue Type ro defenum no-queue.
        let default_q = by_id(&f, "u1002f");
        assert!(default_q.read_only);
        assert_eq!(field::display(&default_q.spec, "0"), "no-queue");
    }

    #[test]
    fn batch18_tree2_parent_pair_bersarang() {
        let Some(f) = form18(2) else { return };
        assert_form(&f, "Queue Tree", "map", 22, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Queue");
        assert_eq!(form_path(&f), vec![20, 12]);
        assert_eq!(node_str(&f, "nameval"), "Name");
        assert_eq!(node_str(&f, "treeon"), "Parent");
        assert_eq!(node_str(&f, "prefix"), "queue");
        assert_eq!(node_str(&f, "iconon"), "Load");
        assert_eq!(node_num(&f, "autorefresh"), Some(2000));
        assert_eq!(node_num(&f, "refreshfilter"), Some(2));
        assert_eq!(node_num(&f, "refetchonchange"), Some(1));
        assert_eq!(tabs(&f), vec!["General", "Statistics"]);
        assert_map_crud(&f);
        let nv = name_values_map(&f, &HashMap::new());
        assert!(cond::collect_conds(&f.node, &nv, &DeviceCaps::default()).is_empty());
        for path in [vec![20, 0], vec![20, 12], vec![20, 13], vec![20, 10]] {
            assert_eq!(
                dynamic_paths(&f).iter().filter(|p| **p == path).count(),
                1,
                "dinamis {path:?}"
            );
        }
        // Name min:1: default contoh mock, kosong ditolak.
        let name = by_id(&f, "s2");
        assert_eq!(name.spec.min, Some(1));
        assert_eq!(name.spec.default_canonical(), "mock");
        assert!(field::parse(&name.spec, "").is_err());
        // Parent pair BERSARANG: pair[pair[static global,
        // dynamic interface], dynamic antrean ber-pred slot
        // dynamic bool 0] — global terbaca rekursif dan id
        // dinamis tetap sah (perbaikan generik Batch 18).
        let parent = by_id(&f, "u1");
        assert_eq!(parent.name, "Parent");
        assert_eq!(
            parent.spec.options,
            vec![("16777204".to_string(), "global".to_string())]
        );
        assert!(parent.spec.dynamic_values);
        assert_eq!(parent.spec.default_canonical(), "16777204");
        assert_eq!(field::display(&parent.spec, "16777204"), "global");
        assert_eq!(field::parse(&parent.spec, "global").unwrap(), "16777204");
        assert_eq!(field::parse(&parent.spec, "12345").unwrap(), "12345");
        assert_eq!(field::parse(&parent.spec, "ether1").unwrap(), "ether1");
        assert_eq!(field::parse(&parent.spec, "").unwrap(), "");
        let values = field_node(&f.node, "u1").unwrap().get("values").unwrap();
        assert_eq!(values.get("type").and_then(|v| v.as_str()), Some("pair"));
        let pair_c = values.get("c").and_then(|c| c.as_array()).unwrap();
        assert_eq!(pair_c.len(), 2);
        assert_eq!(pair_c[0].get("type").and_then(|v| v.as_str()), Some("pair"));
        assert_eq!(pair_c[1].get("type").and_then(|v| v.as_str()), Some("dynamic"));
        let pred = pair_c[1].get("pred").expect("pred antrean induk");
        assert_eq!(pred.get("type").and_then(|v| v.as_str()), Some("slot"));
        assert_eq!(pred.get("slot").and_then(|v| v.as_str()), Some("dynamic"));
        let inner = pred.get("pred").unwrap();
        assert_eq!(inner.get("type").and_then(|v| v.as_str()), Some("bool"));
        assert_eq!(
            match inner.get("value") {
                Some(Jg::Num(n)) => Some(*n as i64),
                _ => None,
            },
            Some(0),
            "induk hanya antrean non-dynamic"
        );
        // Pred slot adalah pred nilai dinamis, bukan visibilitas
        // menu: tampil pada caps belum diketahui.
        let mut w = Vec::new();
        assert!(desc::visible(&pair_c[1], &DeviceCaps::default(), &mut w));
        // Packet Marks + Queue Type sentinel + Priority/Bucket.
        assert_eq!(by_id(&f, "Sc").ty, "multistring");
        assert_eq!(by_id(&f, "ua").spec.default_canonical(), "4294967294");
        assert_eq!(by_id(&f, "u36").spec.default_canonical(), "8");
        assert_eq!(field::display(&by_id(&f, "u37").spec, "100"), "0.100");
        // Limit/Burst opt bigunit postfix bits/s, Burst Time
        // number opt postfix s.
        for id in ["qd7", "qd8", "qd9", "qda"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "bigunit", "{id}");
            assert!(x.spec.optional, "{id} opt");
            assert_eq!(x.spec.postfix, "bits/s");
            assert_eq!(field::parse(&x.spec, "").unwrap(), "");
            assert_eq!(field::parse(&x.spec, "10M").unwrap(), "10000000");
        }
        assert_eq!(by_id(&f, "u43").spec.postfix, "s");
        assert!(by_id(&f, "u43").spec.optional);
        // Statistik ro 8 + doit reset + flag baris.
        for ty in ["enable", "dynamic", "invalid", "comment", "about"] {
            assert!(find_node(&f.node, ty).is_some(), "node {ty}");
        }
        assert_doit_node(&f, "Reset Counters", 2);
        assert_doit_node(&f, "Reset All Counters", 1);
        // Statusbar path form ini sendiri [20,12] cmd 3; id u1
        // bentrok Parent — default kemunculan pertama (global)
        // menang, Load nonpublic untuk iconon.
        let statusbar = find_node(&f.node, "statusbar").expect("statusbar Tree");
        assert_eq!(
            match statusbar.get("cmd") {
                Some(Jg::Num(n)) => Some(*n as i64),
                _ => None,
            },
            Some(3)
        );
        assert_eq!(defaults_map(&f.fields)["u1"], "16777204");
        assert!(by_id(&f, "ube").nonpublic);
    }

    #[test]
    fn batch18_types3_deck_kind_pane_dasar() {
        let Some(f) = form18(3) else { return };
        assert_form(&f, "Queue Types", "map", 50, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Queue Type");
        assert_eq!(form_path(&f), vec![20, 10]);
        assert_eq!(node_str(&f, "nameval"), "Type Name");
        assert_eq!(node_str(&f, "prefix"), "queue");
        assert_eq!(node_str(&f, "canreseton"), "isdef");
        assert_eq!(node_num(&f, "autostart"), Some(1));
        assert_eq!(tabs(&f), vec!["Umum"], "tanpa tab descriptor: Umum implisit");
        assert_map_crud(&f);
        // Form ini sumber dinamis Queue Type form lain; dirinya
        // tidak merujuk daftar dinamis mana pun.
        assert!(dynamic_paths(&f).is_empty());
        // Type Name min:1.
        assert_eq!(by_id(&f, "s16").spec.default_canonical(), "mock");
        assert!(field::parse(&by_id(&f, "s16").spec, "").is_err());
        // Kind enm 11 pilihan, label kosong tunggal di 0, def
        // 2 pfifo; kind 7 none.
        let kind = by_id(&f, "u15");
        assert_eq!(kind.spec.options.len(), 11);
        assert_eq!(kind.spec.options[0], ("0".to_string(), String::new()));
        assert_eq!(kind.spec.default_canonical(), "2");
        assert_eq!(field::display(&kind.spec, "2"), "pfifo");
        assert_eq!(field::parse(&kind.spec, "cake").unwrap(), "10");
        assert_eq!(field::parse(&kind.spec, "").unwrap(), "0");
        assert_eq!(field::display(&kind.spec, "7"), "none");
        assert!(field::parse(&kind.spec, "11").is_err());
        // Deck selon Kind 9 pane urutan descriptor; kind 0 dan
        // 7 tanpa pane jatuh ke pilihan manual.
        let deck = find_node(&f.node, "deck").expect("deck Kind");
        assert_eq!(deck.get("selon").and_then(|v| v.as_str()), Some("Kind"));
        let panes = deck.get("panes").and_then(|p| p.as_array()).unwrap();
        assert_eq!(panes.len(), 9);
        for (value, pane) in [
            ("1", 0), ("2", 1), ("6", 2), ("3", 3), ("4", 4),
            ("5", 5), ("8", 6), ("9", 7), ("10", 8),
        ] {
            let nv: HashMap<String, String> =
                [("Kind".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(cond::deck_active(deck, &nv, &HashMap::new(), 0), pane,
                       "deck Kind {value}");
        }
        for value in ["0", "7"] {
            let nv: HashMap<String, String> =
                [("Kind".to_string(), value.to_string())].into_iter().collect();
            assert_eq!(
                cond::deck_active(deck, &nv, &HashMap::new(), 1),
                1,
                "Kind {value} tanpa pane: manual fallback"
            );
        }
        // Pane bfifo/pfifo/mq: Queue Size ber-title sama,
        // nama field beda per pane, def/postfix descriptor.
        for (id, def, postfix) in [
            ("u65", "15000", "bytes"),
            ("uc9", "10", "packets"),
            ("u259", "50", "packets"),
        ] {
            let x = by_id(&f, id);
            assert_eq!(x.spec.default_canonical(), def, "{id}");
            assert_eq!(x.spec.postfix, postfix, "{id}");
            assert_eq!(
                field_node(&f.node, id).unwrap().get("title").and_then(|v| v.as_str()),
                Some("Queue Size"),
                "{id} title pane"
            );
        }
        assert_eq!(by_id(&f, "u259").spec.min, Some(1));
        // Pane red + sfq.
        for (id, def) in [
            ("u12d", "60"), ("u12f", "10"), ("u12e", "50"),
            ("u130", "20"), ("u131", "1000"), ("u191", "5"),
            ("u192", "1514"),
        ] {
            assert_eq!(by_id(&f, id).spec.default_canonical(), def, "{id}");
        }
        assert_eq!(by_id(&f, "u192").spec.max, Some(32767));
        // Pane pcq: Rate unit bits/s, Queue Size unit KiB
        // def 50 min 1, Classifier set def 2 = bit Dst. Address.
        let rate = by_id(&f, "u1f5");
        assert_eq!(rate.ty, "unit");
        assert_eq!(field::parse(&rate.spec, "10M").unwrap(), "10000000");
        let qsize = by_id(&f, "u1f6");
        assert_eq!(qsize.spec.default_canonical(), "50");
        assert_eq!(qsize.spec.postfix, "KiB");
        assert!(field::parse(&qsize.spec, "0").is_err(), "di bawah min Queue Size pcq");
        assert_eq!(by_id(&f, "u1f8").spec.default_canonical(), "2000");
        assert!(by_id(&f, "u1f9").spec.optional);
        assert!(by_id(&f, "u1fa").spec.optional);
        let burst_time = by_id(&f, "u1fb");
        assert_eq!(burst_time.ty, "interval");
        assert_eq!(burst_time.spec.default_canonical(), "10");
        assert_eq!(field::display(&burst_time.spec, "10"), "10s");
        assert!(field::parse(&burst_time.spec, "0").is_err(), "di bawah min Burst Time pcq");
        let classifier = by_id(&f, "u1f7");
        assert_eq!(classifier.ty, "set");
        assert_eq!(classifier.spec.default_canonical(), "2");
        assert_eq!(field::display(&classifier.spec, "2"), "Dst. Address");
        assert_eq!(
            field::parse(&classifier.spec, "Src. Address,Src. Port").unwrap(),
            "5"
        );
        assert_eq!(
            field::display(&classifier.spec, "5"),
            "Src. Address, Src. Port"
        );
        // Mask pcq: netmask def sentinel = /32, mask6 64/128.
        for id in ["u1fc", "u1fd"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "netmask", "{id}");
            assert_eq!(x.spec.default_canonical(), "32", "{id}");
            assert_eq!(field::display(&x.spec, "32"), "255.255.255.255");
            assert_eq!(field::parse(&x.spec, "/24").unwrap(), "24");
        }
        for id in ["u1fe", "u1ff"] {
            assert_eq!(by_id(&f, id).spec.default_canonical(), "64", "{id}");
            assert!(field::parse(&by_id(&f, id).spec, "129").is_err(), "{id} di atas max");
        }
    }

    #[test]
    fn batch18_types3_codel_fq_cake_isdef() {
        let Some(f) = form18(3) else { return };
        // Pane codel: fixedpoint skala 1000 def wire mentah,
        // ECN tanpa def = no, CE Threshold def sentinel opt.
        assert_eq!(by_id(&f, "u2bd").spec.default_canonical(), "1000");
        let interval = by_id(&f, "u2be");
        assert_eq!(interval.ty, "fixedpoint");
        assert_eq!(interval.spec.scale, 1000);
        assert_eq!(interval.spec.postfix, "ms");
        assert_eq!(interval.spec.default_canonical(), "100000");
        assert_eq!(field::display(&interval.spec, "100000"), "100.000");
        assert_eq!(field::parse(&interval.spec, "5").unwrap(), "5000");
        assert_eq!(field::display(&by_id(&f, "u2bf").spec, "5000"), "5.000");
        assert_eq!(by_id(&f, "b2c0").spec.default_canonical(), "no");
        let ce = by_id(&f, "u2c1");
        assert!(ce.spec.optional);
        assert_eq!(ce.spec.default_canonical(), "4294967295");
        assert_eq!(field::parse(&ce.spec, "").unwrap(), "");
        // Pane fq codel: ECN def 1 = yes, Memory Limit bytes
        // precise def 32MiB.
        assert_eq!(by_id(&f, "u321").spec.default_canonical(), "10240");
        assert_eq!(by_id(&f, "b324").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "u326").spec.default_canonical(), "1024");
        let memory = by_id(&f, "u327");
        assert_eq!(memory.ty, "bytes");
        assert_eq!(memory.spec.default_canonical(), "33554432");
        assert_eq!(field::display(&memory.spec, "33554432"), "32MiB");
        assert_eq!(field::parse(&memory.spec, "32MiB").unwrap(), "33554432");
        assert_eq!(by_id(&f, "u328").spec.default_canonical(), "1514");
        // Pane cake: Overhead integer min terbungkus -64
        // (perbaikan generik Batch 18), MPU opt, ATM enm.
        assert!(by_id(&f, "q385").spec.optional);
        assert_eq!(by_id(&f, "b386").spec.default_canonical(), "no");
        let overhead = by_id(&f, "u387");
        assert_eq!(overhead.ty, "integer");
        assert_eq!(overhead.spec.min, Some(-64));
        assert_eq!(overhead.spec.max, Some(256));
        assert_eq!(overhead.spec.default_canonical(), "0");
        assert_eq!(field::parse(&overhead.spec, "-64").unwrap(), "-64");
        assert!(field::parse(&overhead.spec, "-65").is_err());
        assert_eq!(field::parse(&overhead.spec, "256").unwrap(), "256");
        assert!(field::parse(&overhead.spec, "257").is_err());
        assert!(by_id(&f, "u388").spec.optional);
        assert_eq!(by_id(&f, "u388").spec.max, Some(256));
        let atm = by_id(&f, "u389");
        assert_eq!(field::display(&atm.spec, "0"), "none");
        assert_eq!(field::parse(&atm.spec, "ptm").unwrap(), "2");
        // Overhead Scheme multinumber beranak enm def 1 raw
        // (label kosong di 0, ejaan convervative descriptor
        // apa adanya): default dari def anak.
        let scheme = by_id(&f, "U38a");
        assert_eq!(scheme.ty, "multinumber");
        assert_eq!(scheme.spec.children.len(), 1);
        assert_eq!(scheme.spec.children[0].options.len(), 17);
        assert_eq!(scheme.spec.default_canonical(), "1");
        assert_eq!(field::display(&scheme.spec, "1"), "raw");
        assert_eq!(field::parse(&scheme.spec, "raw,docsis").unwrap(), "1,16");
        assert_eq!(
            field::display(&scheme.spec.children[0], "2"),
            "convervative",
            "ejaan descriptor tidak dikarang ulang"
        );
        // RTT/RTT Scheme/Diffserv/Flow Mode/Ack Filter/NAT/Wash.
        assert_eq!(by_id(&f, "u38b").spec.default_canonical(), "100000");
        assert_eq!(by_id(&f, "u38c").spec.options.len(), 9);
        assert_eq!(field::parse(&by_id(&f, "u38c").spec, "lan").unwrap(), "2");
        assert_eq!(by_id(&f, "u38d").spec.options.len(), 5);
        let flow = by_id(&f, "u38e");
        assert_eq!(flow.spec.default_canonical(), "7");
        assert_eq!(field::display(&flow.spec, "7"), "triple isolate");
        assert_eq!(field::parse(&by_id(&f, "u392").spec, "aggressive").unwrap(), "2");
        assert_eq!(by_id(&f, "b38f").spec.default_canonical(), "no");
        assert_eq!(by_id(&f, "b390").spec.default_canonical(), "no");
        assert!(by_id(&f, "u393").spec.optional);
        assert_eq!(by_id(&f, "u393").spec.default_canonical(), "33554432");
        // Preset + cond isdef (slot default bool 1): reset
        // hanya untuk tipe bawaan; slot belum diketahui tampil.
        assert!(find_node(&f.node, "preset").is_some());
        let c = conds(&f, &[("default", "yes")]);
        assert_eq!(c.get("isdef"), Some(&true));
        let c = conds(&f, &[("default", "no")]);
        assert_eq!(c.get("isdef"), Some(&false));
        let c = conds(&f, &[]);
        assert_eq!(c.get("isdef"), Some(&true), "slot default belum diketahui tampil");
    }

    // ================= Batch 19: PPP I =================
    // Fixture descriptor nyata 7.25.2 (`ppp.jg` form[0:14]) +
    // engine mock lokal. Belum router nyata: tidak ada
    // login/nilai perangkat di test ini, OVPN/PPPoE/Secrets/
    // Profiles/Active dst adalah Batch 20.

    fn batch19_menu() -> Option<Menu> {
        // Menu top-level tanpa grup (group kosong) di ppp.jg.
        let menu = descriptor_menu_group("ppp.jg", "", "PPP")?;
        assert_eq!(menu.forms.len(), 29, "menu PPP 7.25.2 = 29 form");
        Some(menu)
    }

    /// PPP form[0:14] persis urutan inventaris/BATCH-PLAN.
    fn batch19_forms() -> Option<Vec<Form>> {
        batch19_menu().map(|m| m.forms[..14].to_vec())
    }

    /// Indeks absolut descriptor (0..=13).
    fn form19(idx: usize) -> Option<Form> {
        batch19_forms().map(|f| f[idx].clone())
    }

    #[test]
    fn batch19_agregat_14_form_187_field() {
        let Some(menu) = batch19_menu() else { return };
        assert_eq!(menu.group, "");
        assert_eq!(menu_key(&menu), ">PPP");
        assert!(!menu.nonpublic && menu.tree_visible(false));
        assert_eq!(menu.owner, "");
        let forms = batch19_forms().unwrap();
        assert_eq!(forms.len(), 14);
        assert_eq!(forms.iter().map(|f| f.fields.len()).sum::<usize>(), 187);
        let titles: Vec<&str> = forms.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Interface", "PPP Server", "PPP Client", "PPP Scanner", "PPP Info",
                "PPTP Server", "PPTP Server Binding", "PPTP Client", "SSTP Server",
                "SSTP Server Binding", "SSTP Client", "L2TP Server",
                "L2TP Server Binding", "L2TP Client",
            ]
        );
        let counts: Vec<usize> = forms.iter().map(|f| f.fields.len()).collect();
        assert_eq!(counts, vec![13, 12, 25, 8, 22, 7, 2, 15, 13, 2, 24, 19, 2, 23]);
        // 9 map + 1 query + 1 action + 3 item; 8 form turunan
        // hide+nonpublic + PPP Info hide saja = 9 hidden,
        // 1 nonaddable (Interface generik), nol ro/removable
        // level form.
        assert_eq!(forms.iter().filter(|f| f.ty == "map").count(), 9);
        assert_eq!(forms.iter().filter(|f| f.ty == "query").count(), 1);
        assert_eq!(forms.iter().filter(|f| f.ty == "action").count(), 1);
        assert_eq!(forms.iter().filter(|f| f.ty == "item").count(), 3);
        assert_eq!(forms.iter().filter(|f| f.hidden).count(), 9);
        assert_eq!(forms.iter().filter(|f| f.nonpublic).count(), 8);
        assert_eq!(forms.iter().filter(|f| f.nonaddable).count(), 1);
        assert_eq!(forms.iter().filter(|f| f.read_only).count(), 0);
        assert_eq!(forms.iter().filter(|f| f.removable).count(), 0);
        // Field ro/nonpublic per form persis descriptor.
        let ro: Vec<usize> = forms
            .iter()
            .map(|f| f.fields.iter().filter(|x| x.read_only).count())
            .collect();
        assert_eq!(ro, vec![11, 1, 1, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0]);
        let np: Vec<usize> = forms
            .iter()
            .map(|f| f.fields.iter().filter(|x| x.nonpublic).count())
            .collect();
        assert_eq!(np, vec![0, 1, 1, 0, 3, 0, 1, 1, 0, 1, 1, 0, 1, 1]);
        // Id duplikat hanya PPP Info (raw+numbar u1a/u1b/u1c).
        for (f, dup) in forms.iter().zip([0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> =
                f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
        }
        // Toggle umode id numerik 1001 terkumpul (perbaikan
        // generik Batch 19): tanpa itu total 186, bukan 187.
        let umode = by_id(&forms[2], "1001");
        assert_eq!(umode.ty, "toggle");
        assert_eq!(umode.name, "umode");
        // Id dipakai ulang antar form beda arti: identitas nilai
        // wajib judul form + id, bukan id saja (ucf Profile enm
        // PPP Server vs MRRU number PPTP Server; udf Allow set
        // PPP Client vs Protocol enm L2TP Server).
        assert_eq!(by_id(&forms[1], "ucf").name, "Profile");
        assert_eq!(by_id(&forms[5], "ucf").name, "MRRU");
        assert_eq!(by_id(&forms[2], "udf").ty, "set");
        assert_eq!(by_id(&forms[11], "udf").name, "Protocol");
        assert_eq!(by_id(&forms[0], "sb0005").name, "User");
        assert!(by_id(&forms[0], "sb0005").read_only);
        assert!(!by_id(&forms[6], "sb0005").read_only);
        let mut values = HashMap::new();
        values.insert("PPP Server:ucf".to_string(), "profil-mock".to_string());
        values.insert("PPTP Server:ucf".to_string(), "1500".to_string());
        assert_eq!(
            name_values_map(&forms[1], &values).get("Profile").map(String::as_str),
            Some("profil-mock")
        );
        assert_eq!(
            name_values_map(&forms[5], &values).get("MRRU").map(String::as_str),
            Some("1500")
        );
        // Semua field semua form: default valid + round-trip identik.
        for f in &forms {
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch19_interface0_generik_ppp_nonaddable() {
        let Some(f) = form19(0) else { return };
        assert_form(&f, "Interface", "map", 13, false, true, false, false);
        // Form generik PPP: dispatch baris per typevalue turunan.
        assert_eq!(f.generic, "ppp");
        assert_eq!(f.inherit, "iface");
        assert_eq!(node_str(&f, "typeon"), "type");
        assert_eq!(f.typevalue, Some(4294967295));
        assert_eq!(tabs(&f), vec!["Status"]);
        assert_map_crud(&f);
        let nv = name_values_map(&f, &HashMap::new());
        assert!(cond::collect_conds(&f.node, &nv, &DeviceCaps::default()).is_empty());
        assert!(dynamic_paths(&f).is_empty());
        // Statistik ro opt: age/ipaddr/ip6addr/number.
        let uptime = by_id(&f, "ub0002");
        assert_eq!(uptime.ty, "age");
        assert!(uptime.read_only && uptime.spec.optional);
        assert_eq!(field::parse(&uptime.spec, "1h1m1s").unwrap(), "3661");
        assert_eq!(field::display(&uptime.spec, "3661"), "1h1m1s");
        assert_eq!(by_id(&f, "sb0006").name, "Caller ID");
        assert_eq!(
            field_node(&f.node, "sb0006").unwrap().get("iplist"),
            Some(&Jg::Num(1.0)),
            "iplist descriptor utuh"
        );
        for id in ["ub000f", "u10064", "ub0007"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "number", "{id}");
            assert!(x.read_only && x.spec.optional, "{id}");
        }
        assert_eq!(by_id(&f, "ub0009").ty, "ipaddr");
        assert_eq!(by_id(&f, "ab000c").ty, "ip6addr");
        // Flag Hw. Crypto hint H, satu-satunya field tak-ro
        // selain Status statusbar.
        let hw = by_id(&f, "bb000b");
        assert_eq!(hw.ty, "flag");
        assert_eq!(hw.spec.hint, "H");
        assert!(!hw.read_only);
        assert_eq!(hw.spec.default_canonical(), "no");
        assert_eq!(field::parse(&hw.spec, "yes").unwrap(), "yes");
        let statusbar = find_node(&f.node, "statusbar").expect("statusbar Interface");
        assert!(statusbar.get("path").is_none(), "statusbar tanpa path sendiri");
        let status = by_id(&f, "sb0004");
        assert_eq!(status.name, "Status");
        assert!(!status.read_only);
    }

    #[test]
    fn batch19_ppp_server1_cond_null_set_auth() {
        let Some(f) = form19(1) else { return };
        assert_form(&f, "PPP Server", "map", 12, true, false, false, false);
        assert!(f.nonpublic && !f.tab_visible(false) && f.tab_visible(true));
        assert_eq!(node_str(&f, "name"), "Interface");
        assert_eq!(f.inherit, "ppp");
        assert_eq!(node_str(&f, "prefix"), "ppp-in");
        assert_eq!(f.typevalue, Some(19));
        assert_eq!(tabs(&f), vec!["General", "Dial in", "Status"]);
        assert_map_crud(&f);
        // Sumber dinamis: Port serial [52,1], Profile [27,102].
        assert_eq!(dynamic_paths(&f), vec![vec![52, 1], vec![27, 102]]);
        // Cond null: Modem Init + Ring Count tampil hanya bila
        // Null Modem mati (pred bool 0).
        let c = conds(&f, &[("Null Modem", "no")]);
        assert_eq!(c.get("null"), Some(&true));
        let c = conds(&f, &[("Null Modem", "yes")]);
        assert_eq!(c.get("null"), Some(&false));
        // L2 MTU nonpublic override def 1500.
        let l2 = by_id(&f, "u10065");
        assert!(l2.nonpublic);
        assert_eq!(l2.spec.default_canonical(), "1500");
        assert_eq!(
            field_node(&f.node, "u10065").unwrap().get("override"),
            Some(&Jg::Num(1.0))
        );
        for id in ["uca", "ucd"] {
            let x = by_id(&f, id);
            assert_eq!(x.spec.default_canonical(), "1500", "{id}");
            assert_eq!(x.spec.min, Some(512), "{id}");
            assert_eq!(x.spec.max, Some(1600), "{id}");
            assert!(field::parse(&x.spec, "511").is_err(), "{id} di bawah min");
            assert!(field::parse(&x.spec, "1601").is_err(), "{id} di atas max");
        }
        // MRRU def 0 di bawah min 1500 + opt = belum diset.
        let mrru = by_id(&f, "ud3");
        assert!(mrru.spec.optional);
        assert_eq!(mrru.spec.default_canonical(), "");
        assert_eq!(field::parse(&mrru.spec, "").unwrap(), "");
        assert_eq!(field::parse(&mrru.spec, "1500").unwrap(), "1500");
        assert!(field::parse(&mrru.spec, "1499").is_err());
        assert!(field::parse(&mrru.spec, "16385").is_err());
        // Port/Profile enm dinamis belum dipilih = kosong.
        for id in ["uc8", "ucf"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "enm", "{id}");
            assert!(x.spec.dynamic_values && x.spec.options.is_empty(), "{id}");
            assert_eq!(x.spec.default_canonical(), "", "{id}");
        }
        assert_eq!(field::parse(&by_id(&f, "uc8").spec, "serial0").unwrap(), "serial0");
        // Authentication set def 30 = bit 1|2|3|4.
        let auth = by_id(&f, "uce");
        assert_eq!(auth.ty, "set");
        assert_eq!(auth.spec.default_canonical(), "30");
        assert_eq!(field::display(&auth.spec, "30"), "mschap2, mschap1, chap, pap");
        assert_eq!(field::parse(&auth.spec, "chap,pap").unwrap(), "24");
        assert_eq!(field::parse(&auth.spec, "(none)").unwrap(), "0");
        assert!(field::parse(&auth.spec, "eap").is_err());
        // Connect Speed ro opt di tab Status.
        let speed = by_id(&f, "u131");
        assert!(speed.read_only && speed.spec.optional);
    }

    #[test]
    fn batch19_ppp_client2_toggle_adv_route_contextmenu() {
        let Some(f) = form19(2) else { return };
        assert_form(&f, "PPP Client", "map", 25, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(f.inherit, "ppp");
        assert_eq!(node_str(&f, "prefix"), "ppp-out");
        assert_eq!(f.typevalue, Some(20));
        assert_eq!(tabs(&f), vec!["General", "PPP", "Status"]);
        assert_map_crud(&f);
        assert_eq!(dynamic_paths(&f), vec![vec![52, 1], vec![27, 102]]);
        // Toggle umode id numerik: mode Simple/Advanced dari
        // descriptor, default Simple (0).
        let umode = by_id(&f, "1001");
        assert_eq!(umode.spec.modes, vec!["Simple Mode", "Advanced Mode"]);
        assert_eq!(umode.spec.default_canonical(), "0");
        assert_eq!(field::display(&umode.spec, "0"), "Simple Mode");
        assert_eq!(field::parse(&umode.spec, "Advanced Mode").unwrap(), "1");
        assert!(field::parse(&umode.spec, "2").is_err(), "mode di luar daftar");
        assert_eq!(
            field_node(&f.node, "1001").unwrap().get("type").and_then(|v| v.as_str()),
            Some("toggle")
        );
        // Cond adv hidedynamicly atas umode: field lanjutan
        // hanya tampil di Advanced Mode; default Simple jujur
        // menyembunyikannya lewat name_values_map model.
        let nv = name_values_map(&f, &HashMap::new());
        assert_eq!(nv.get("umode").map(String::as_str), Some("0"));
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("adv"), Some(&false));
        let c = conds(&f, &[("umode", "1")]);
        assert_eq!(c.get("adv"), Some(&true));
        // Cond route + null pola PPP Server.
        let c = conds(&f, &[("Add Default Route", "yes"), ("Null Modem", "no")]);
        assert_eq!(c.get("route"), Some(&true));
        assert_eq!(c.get("null"), Some(&true));
        let c = conds(&f, &[("Add Default Route", "no"), ("Null Modem", "yes")]);
        assert_eq!(c.get("route"), Some(&false));
        assert_eq!(c.get("null"), Some(&false));
        // Contextmenu Scan/Info membuka tab query/action PPP
        // yang sama, link Interface tanpa aid/conv.
        assert_eq!(contextmenus(&f), vec!["Scan...", "Info..."]);
        // Secret PIN/Password tersamar, tidak tampil polos.
        for id in ["se6", "scc"] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "secret", "{id}");
            assert!(x.spec.optional, "{id}");
            assert_eq!(x.spec.default_canonical(), "", "{id}");
            assert_eq!(field::display(&x.spec, "contoh-mock"), "••••••••", "{id}");
            field::validate(&x.spec, "contoh-mock").unwrap();
        }
        assert_eq!(by_id(&f, "se0").spec.default_canonical(), "ATDT");
        assert_eq!(by_id(&f, "ue7").ty, "ipaddr");
        assert!(by_id(&f, "ue7").spec.optional);
        // Keepalive def 30 opt; bool def 1 = yes.
        let keep = by_id(&f, "ue9");
        assert_eq!(keep.spec.default_canonical(), "30");
        assert_eq!(field::parse(&keep.spec, "").unwrap(), "");
        for id in ["bd5", "bde", "bd6"] {
            assert_eq!(by_id(&f, id).spec.default_canonical(), "yes", "{id}");
        }
        let dist = by_id(&f, "uea");
        assert_eq!(dist.spec.default_canonical(), "1");
        assert!(field::parse(&dist.spec, "0").is_err());
        assert!(field::parse(&dist.spec, "256").is_err());
        // Allow set def 30 pola Authentication PPP Server.
        let allow = by_id(&f, "udf");
        assert_eq!(allow.spec.default_canonical(), "30");
        assert_eq!(field::parse(&allow.spec, "mschap2").unwrap(), "2");
    }

    #[test]
    fn batch19_scanner3_query_request_pred_slot() {
        let Some(f) = form19(3) else { return };
        assert_form(&f, "PPP Scanner", "query", 8, false, false, false, false);
        assert_eq!(node_str(&f, "name"), "Cell Operator");
        assert_eq!(form_path(&f), vec![27, 2]);
        assert_eq!(node_str(&f, "nameval"), "Operator");
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "startcmd"), Some(16646159));
        assert_eq!(node_num(&f, "cancelcmd"), Some(16646161));
        assert_eq!(tabs(&f), vec!["Umum"], "tanpa tab descriptor: Umum implisit");
        assert_query(&f);
        // Request Interface enm dinamis [20,0] ber-pred slot
        // type=20 (PPP Client) terkumpul sebagai field.
        assert_eq!(dynamic_paths(&f), vec![vec![20, 0]]);
        let iface = by_id(&f, "ufe0001");
        assert_eq!(iface.name, "Interface");
        assert!(iface.spec.dynamic_values && iface.spec.options.is_empty());
        assert_eq!(iface.spec.default_canonical(), "");
        assert_eq!(field::parse(&iface.spec, "ppp-out1").unwrap(), "ppp-out1");
        // Kolom hasil: flag current/available/forbidden hint.
        for (id, hint) in [("bd", "C"), ("be", "A"), ("bf", "F")] {
            let x = by_id(&f, id);
            assert_eq!(x.ty, "flag", "{id}");
            assert_eq!(x.spec.hint, hint, "{id}");
            assert_eq!(x.spec.default_canonical(), "no", "{id}");
        }
        let signal = by_id(&f, "sa");
        assert_eq!(signal.ty, "string");
        assert_eq!(signal.spec.postfix, "dBm");
        assert!(signal.spec.optional);
    }

    #[test]
    fn batch19_info4_action_numbar_duplikat_cond_sentinel() {
        let Some(f) = form19(4) else { return };
        assert_form(&f, "PPP Info", "action", 22, true, false, false, false);
        assert_eq!(form_path(&f), vec![27, 2]);
        assert_eq!(node_num(&f, "autorefresh"), Some(1000));
        assert_eq!(node_num(&f, "startcmd"), Some(2));
        assert_eq!(node_num(&f, "pollcmd"), Some(1));
        assert_eq!(node_num(&f, "cancelcmd"), Some(3));
        assert_action(&f);
        assert_eq!(dynamic_paths(&f), vec![vec![20, 0]]);
        // Id duplikat raw nonpublic + numbar presentasi: satu
        // nilai wire, default kemunculan pertama menang.
        for id in ["u1a", "u1b", "u1c"] {
            assert_eq!(f.fields.iter().filter(|x| x.id == id).count(), 2, "{id} duplikat");
        }
        assert_eq!(defaults_map(&f.fields)["u1a"], "0");
        assert_eq!(defaults_map(&f.fields)["u1c"], "2147483648");
        let rsrp_raw = by_id(&f, "u1a");
        assert_eq!(rsrp_raw.ty, "integer");
        assert!(rsrp_raw.nonpublic && rsrp_raw.spec.optional);
        assert_eq!(field::parse(&rsrp_raw.spec, "-95").unwrap(), "-95");
        // Numbar RSRP offset 105 max 30 postfix dBm + warna.
        let rsrp_bar = f.fields.iter().find(|x| x.id == "u1a" && x.ty == "numbar").unwrap();
        assert_eq!(rsrp_bar.spec.offset, 105);
        assert_eq!(rsrp_bar.spec.max, Some(30));
        assert_eq!(rsrp_bar.spec.postfix, "dBm");
        assert_eq!(rsrp_bar.spec.colors.len(), 4);
        assert_eq!(rsrp_bar.spec.colors[0].1, "poor");
        assert_eq!(field::display(&rsrp_bar.spec, "10"), "-95dBm");
        assert_eq!(field::parse(&rsrp_bar.spec, "-95dBm").unwrap(), "10");
        let rsrq_bar = f.fields.iter().find(|x| x.id == "u1b" && x.ty == "numbar").unwrap();
        assert_eq!(rsrq_bar.spec.offset, 200);
        assert_eq!(field::display(&rsrq_bar.spec, "150"), "-50dB");
        // SINR: raw number ro nonpublic def sentinel 2147483648,
        // numbar scale 10 max 25, ejaan "excelent" apa adanya.
        let sinr_raw = by_id(&f, "u1c");
        assert_eq!(sinr_raw.name, "sinr");
        assert!(sinr_raw.read_only && sinr_raw.nonpublic);
        assert_eq!(sinr_raw.spec.default_canonical(), "2147483648");
        let sinr_bar = f.fields.iter().find(|x| x.id == "u1c" && x.ty == "numbar").unwrap();
        assert_eq!(sinr_bar.spec.scale, 10);
        assert_eq!(sinr_bar.spec.max, Some(25));
        assert_eq!(sinr_bar.spec.colors[3].1, "excelent");
        // Cond sentinel: SINR sembunyi pada default sentinel,
        // RSRP/RSRQ tampil; nilai sentinel menyembunyikan.
        let nv = name_values_map(&f, &HashMap::new());
        let c = cond::collect_conds(&f.node, &nv, &DeviceCaps::default());
        assert_eq!(c.get("sinr"), Some(&false));
        assert_eq!(c.get("rsrp"), Some(&true));
        assert_eq!(c.get("rsrq"), Some(&true));
        let c = conds(&f, &[("sinr", "100"), ("RSRP", "2147483648")]);
        assert_eq!(c.get("sinr"), Some(&true));
        assert_eq!(c.get("rsrp"), Some(&false));
    }

    #[test]
    fn batch19_pptp_server5_item() {
        let Some(f) = form19(5) else { return };
        assert_form(&f, "PPTP Server", "item", 7, false, false, false, false);
        assert_eq!(form_path(&f), vec![27, 21]);
        assert_eq!(tabs(&f), vec!["Umum"]);
        assert_item(&f, "bc8", "yes");
        assert_eq!(dynamic_paths(&f), vec![vec![27, 102]]);
        assert_eq!(by_id(&f, "bc8").spec.default_canonical(), "no");
        for id in ["uca", "ucb"] {
            let x = by_id(&f, id);
            assert_eq!(x.spec.min, Some(512), "{id}");
            assert_eq!(x.spec.max, Some(1500), "{id}");
            // Tanpa def: contoh netral jatuh ke min descriptor.
            assert_eq!(x.spec.default_canonical(), "512", "{id}");
        }
        // MRRU id ucf di form ini (beda arti dari Profile PPP
        // Server), def 0 opt = belum diset.
        let mrru = by_id(&f, "ucf");
        assert_eq!(mrru.name, "MRRU");
        assert_eq!(mrru.spec.default_canonical(), "");
        let keep = by_id(&f, "uce");
        assert!(keep.spec.optional);
        assert_eq!(field::parse(&keep.spec, "").unwrap(), "");
        let profile = by_id(&f, "ucc");
        assert!(profile.spec.dynamic_values);
        assert_eq!(profile.spec.default_canonical(), "");
        // Authentication set tanpa def: default (none).
        let auth = by_id(&f, "ucd");
        assert_eq!(auth.spec.default_canonical(), "0");
        assert_eq!(field::display(&auth.spec, "0"), "(none)");
        assert_eq!(field::parse(&auth.spec, "mschap2,chap").unwrap(), "10");
    }

    #[test]
    fn batch19_binding6_9_12_cond_nondyn_makero() {
        // Tiga binding identik pola: hide+nonpublic inherit ppp,
        // User cond nondyn makero atas slot dynamic.
        for (idx, title, prefix, typevalue) in [
            (6, "PPTP Server Binding", "pptp-in", 10),
            (9, "SSTP Server Binding", "sstp-in", 51),
            (12, "L2TP Server Binding", "l2tp-in", 33),
        ] {
            let Some(f) = form19(idx) else { return };
            assert_form(&f, title, "map", 2, true, false, false, false);
            assert!(f.nonpublic, "{title}");
            assert_eq!(node_str(&f, "name"), "Interface", "{title}");
            assert_eq!(f.inherit, "ppp", "{title}");
            assert_eq!(node_str(&f, "prefix"), prefix, "{title}");
            assert_eq!(f.typevalue, Some(typevalue), "{title}");
            assert_eq!(tabs(&f), vec!["General"], "{title}");
            assert_map_crud(&f);
            assert!(dynamic_paths(&f).is_empty(), "{title}");
            // L2 MTU ro nonpublic override tanpa def.
            let l2 = by_id(&f, "u10065");
            assert!(l2.read_only && l2.nonpublic, "{title}");
            assert_eq!(
                field_node(&f.node, "u10065").unwrap().get("override"),
                Some(&Jg::Num(1.0)),
                "{title}"
            );
            // User tampil selalu, read-only bila baris dinamis:
            // cond makero, bukan hide.
            let user = by_id(&f, "sb0005");
            assert_eq!(user.name, "User", "{title}");
            assert!(!user.read_only, "{title}");
            assert!(cond::collect_makero_conds(&f.node).contains("nondyn"), "{title}");
            let c = conds(&f, &[("dynamic", "no")]);
            assert_eq!(c.get("nondyn"), Some(&true), "{title} statis bisa edit");
            let c = conds(&f, &[("dynamic", "yes")]);
            assert_eq!(c.get("nondyn"), Some(&false), "{title} dinamis makero");
        }
    }

    #[test]
    fn batch19_pptp_client7_union_connect_to() {
        let Some(f) = form19(7) else { return };
        assert_form(&f, "PPTP Client", "map", 15, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_str(&f, "prefix"), "pptp-out");
        assert_eq!(f.typevalue, Some(11));
        assert_eq!(tabs(&f), vec!["General", "Dial Out"]);
        assert_map_crud(&f);
        assert_eq!(dynamic_paths(&f), vec![vec![27, 102]]);
        let c = conds(&f, &[("Add Default Route", "yes")]);
        assert_eq!(c.get("route"), Some(&true));
        let c = conds(&f, &[("Add Default Route", "no")]);
        assert_eq!(c.get("route"), Some(&false));
        for id in ["uca", "ucb"] {
            let x = by_id(&f, id);
            assert_eq!(x.spec.default_canonical(), "1450", "{id}");
            assert_eq!(x.spec.max, Some(1500), "{id}");
        }
        // Union single Connect To: anak tanpa nama jatuh ke id,
        // ipaddr zeroinvalid + string hostname min 1.
        let union = find_node(&f.node, "union").expect("union Connect To");
        assert_eq!(union.get("name").and_then(|v| v.as_str()), Some("Connect To"));
        assert_eq!(union.get("single"), Some(&Jg::Num(1.0)));
        let ip = by_id(&f, "ud8");
        assert_eq!(ip.name, "ud8");
        assert_eq!(ip.ty, "ipaddr");
        assert!(ip.spec.zero_invalid);
        assert!(field::parse(&ip.spec, "0.0.0.0").is_err());
        assert_eq!(field::parse(&ip.spec, "192.168.88.1").unwrap(), "192.168.88.1");
        let host = by_id(&f, "se0");
        assert_eq!(host.name, "se0");
        assert_eq!(host.spec.min, Some(1));
        assert_eq!(host.spec.default_canonical(), "mock");
        assert!(field::parse(&host.spec, "").is_err());
        // Password secret tersamar; Profile def sentinel dinamis.
        let pass = by_id(&f, "sd6");
        assert_eq!(pass.ty, "secret");
        assert_eq!(field::display(&pass.spec, "contoh-mock"), "••••••••");
        let profile = by_id(&f, "ud9");
        assert!(profile.spec.dynamic_values && profile.spec.options.is_empty());
        assert_eq!(profile.spec.default_canonical(), "4294967294");
        assert_eq!(field::display(&profile.spec, "4294967294"), "4294967294");
        assert_eq!(
            field::parse(&profile.spec, "default-encryption").unwrap(),
            "default-encryption"
        );
        assert_eq!(by_id(&f, "ude").spec.default_canonical(), "60");
        // Use Peer DNS enm statis tiga pilihan.
        let dns = by_id(&f, "ue1");
        assert_eq!(dns.spec.default_canonical(), "0");
        assert_eq!(field::display(&dns.spec, "0"), "no");
        assert_eq!(field::parse(&dns.spec, "exclusively").unwrap(), "2");
        assert!(field::parse(&dns.spec, "sometimes").is_err());
        assert_eq!(by_id(&f, "udb").spec.default_canonical(), "30");
    }

    #[test]
    fn batch19_sstp_server8_item_cert_tls_ciphers() {
        let Some(f) = form19(8) else { return };
        assert_form(&f, "SSTP Server", "item", 13, false, false, false, false);
        assert_eq!(form_path(&f), vec![27, 61]);
        assert_item(&f, "b3", "yes");
        assert_eq!(dynamic_paths(&f), vec![vec![27, 102], vec![19, 1]]);
        let port = by_id(&f, "u1");
        assert_eq!(port.spec.min, Some(1));
        assert_eq!(port.spec.max, Some(65535));
        assert_eq!(port.spec.default_canonical(), "1");
        assert!(field::parse(&port.spec, "0").is_err());
        assert!(field::parse(&port.spec, "65536").is_err());
        // Certificate defenum none=0 + dinamis sertifikat [19,1]
        // ber-pred slot type=1.
        let cert = by_id(&f, "u7");
        assert_eq!(
            cert.spec.def_option,
            Some(("0".to_string(), "none".to_string()))
        );
        assert!(cert.spec.dynamic_values);
        assert_eq!(cert.spec.default_canonical(), "0");
        assert_eq!(field::display(&cert.spec, "0"), "none");
        assert_eq!(field::parse(&cert.spec, "none").unwrap(), "0");
        assert_eq!(field::parse(&cert.spec, "sertifikat-mock").unwrap(), "sertifikat-mock");
        // TLS Version label kosong tunggal: nilai wire 1 tampil
        // kosong dan round-trip utuh, pola Batch 14.
        let tls = by_id(&f, "ud");
        assert_eq!(
            tls.spec.options,
            vec![
                ("0".to_string(), "any".to_string()),
                ("1".to_string(), "".to_string()),
                ("2".to_string(), "only-1.2".to_string()),
            ]
        );
        assert_eq!(tls.spec.default_canonical(), "0");
        assert_eq!(field::display(&tls.spec, "1"), "");
        assert_eq!(field::parse(&tls.spec, "").unwrap(), "1");
        assert_eq!(field::parse(&tls.spec, "only-1.2").unwrap(), "2");
        assert!(field::parse(&tls.spec, "only-1.3").is_err());
        // PFS enm + Ciphers set bit 0/1 tanpa def.
        let pfs = by_id(&f, "uf");
        assert_eq!(field::parse(&pfs.spec, "required").unwrap(), "2");
        let ciphers = by_id(&f, "ue");
        assert_eq!(ciphers.ty, "set");
        assert_eq!(ciphers.spec.default_canonical(), "0");
        assert_eq!(field::display(&ciphers.spec, "0"), "(none)");
        assert_eq!(field::parse(&ciphers.spec, "AES256-SHA").unwrap(), "1");
        assert_eq!(
            field::parse(&ciphers.spec, "AES256-SHA,AES256-GCM-SHA384").unwrap(),
            "3"
        );
        assert_eq!(field::display(&ciphers.spec, "3"), "AES256-SHA, AES256-GCM-SHA384");
        assert_eq!(by_id(&f, "b8").spec.default_canonical(), "no");
    }

    #[test]
    fn batch19_sstp_client10_addr_proxy_union() {
        let Some(f) = form19(10) else { return };
        assert_form(&f, "SSTP Client", "map", 24, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_str(&f, "prefix"), "sstp-out");
        assert_eq!(f.typevalue, Some(52));
        assert_eq!(tabs(&f), vec!["General", "Dial Out"]);
        assert_map_crud(&f);
        assert_eq!(dynamic_paths(&f), vec![vec![19, 1], vec![27, 102]]);
        let c = conds(&f, &[("Add Default Route", "yes")]);
        assert_eq!(c.get("route"), Some(&true));
        // Connect To addr allow 46Dv: IPv4/IPv6/hostname sah,
        // prefix dan MAC ditolak (kelasnya tidak di allow).
        let connect = by_id(&f, "m19");
        assert_eq!(connect.ty, "addr");
        assert_eq!(connect.spec.allow, "46Dv");
        assert_eq!(field::parse(&connect.spec, "192.168.88.1").unwrap(), "192.168.88.1");
        assert_eq!(field::parse(&connect.spec, "2001:db8::1").unwrap(), "2001:db8::1");
        assert_eq!(field::parse(&connect.spec, "vpn.contoh.id").unwrap(), "vpn.contoh.id");
        assert!(field::parse(&connect.spec, "192.168.88.0/24").is_err());
        assert!(field::parse(&connect.spec, "AA:BB:CC:DD:EE:FF").is_err());
        let port = by_id(&f, "u2");
        assert_eq!(port.spec.default_canonical(), "443");
        assert!(field::parse(&port.spec, "0").is_err());
        // Union Proxy opt single: ipaddr/ip6addr zeroinvalid +
        // string, anak tanpa nama jatuh ke id.
        let union = find_node(&f.node, "union").expect("union Proxy");
        assert_eq!(union.get("name").and_then(|v| v.as_str()), Some("Proxy"));
        assert_eq!(union.get("opt"), Some(&Jg::Num(1.0)));
        for (id, ty) in [("u4", "ipaddr"), ("a18", "ip6addr"), ("s16", "string")] {
            let x = by_id(&f, id);
            assert_eq!(x.name, id, "{id}");
            assert_eq!(x.ty, ty, "{id}");
        }
        assert!(by_id(&f, "u4").spec.zero_invalid && by_id(&f, "u4").spec.optional);
        assert!(field::parse(&by_id(&f, "u4").spec, "0.0.0.0").is_err());
        assert!(field::parse(&by_id(&f, "a18").spec, "::").is_err());
        assert_eq!(by_id(&f, "u5").spec.default_canonical(), "443");
        // Certificate/TLS/PFS/Ciphers pola SSTP Server.
        assert_eq!(
            by_id(&f, "uc").spec.def_option,
            Some(("0".to_string(), "none".to_string()))
        );
        assert_eq!(field::parse(&by_id(&f, "u15").spec, "").unwrap(), "1");
        assert_eq!(field::parse(&by_id(&f, "u1a").spec, "AES256-GCM-SHA384").unwrap(), "2");
        assert_eq!(by_id(&f, "b11").spec.default_canonical(), "yes");
        assert_eq!(by_id(&f, "b10").spec.default_canonical(), "no");
        assert_eq!(by_id(&f, "b1b").spec.default_canonical(), "no");
        let pass = by_id(&f, "s8");
        assert_eq!(pass.ty, "secret");
        assert_eq!(field::display(&pass.spec, "contoh-mock"), "••••••••");
        assert_eq!(by_id(&f, "u9").spec.default_canonical(), "4294967294");
        assert_eq!(by_id(&f, "u3").spec.default_canonical(), "60");
    }

    #[test]
    fn batch19_l2tp_server11_item_ipsec_opt_list() {
        let Some(f) = form19(11) else { return };
        assert_form(&f, "L2TP Server", "item", 19, false, false, false, false);
        assert_eq!(form_path(&f), vec![27, 31]);
        assert_eq!(tabs(&f), vec!["General", "L2TPv3"]);
        assert_item(&f, "bc8", "yes");
        assert_eq!(dynamic_paths(&f), vec![vec![27, 102], vec![20, 90]]);
        // Protocol enm berlubang {0,2,3}: lubang 1 bukan pilihan.
        let proto = by_id(&f, "udf");
        assert_eq!(
            proto.spec.options,
            vec![
                ("0".to_string(), "all".to_string()),
                ("2".to_string(), "l2tpv2".to_string()),
                ("3".to_string(), "l2tpv3".to_string()),
            ]
        );
        assert_eq!(proto.spec.default_canonical(), "0");
        assert_eq!(field::parse(&proto.spec, "l2tpv3").unwrap(), "3");
        assert!(field::parse(&proto.spec, "1").is_err(), "lubang Protocol");
        for id in ["uca", "ucb"] {
            assert_eq!(by_id(&f, id).spec.max, Some(65535), "{id}");
        }
        assert!(by_id(&f, "ud2").spec.optional);
        // Cond ipsec: Use IPsec enm bukan 0 menampilkan secret.
        let c = conds(&f, &[("Use IPsec", "0")]);
        assert_eq!(c.get("ipsec"), Some(&false));
        let c = conds(&f, &[("Use IPsec", "2")]);
        assert_eq!(c.get("ipsec"), Some(&true));
        let secret = by_id(&f, "sd1");
        assert_eq!(secret.ty, "secret");
        assert_eq!(field::display(&secret.spec, "contoh-mock"), "••••••••");
        assert_eq!(field::parse(&by_id(&f, "ud0").spec, "required").unwrap(), "2");
        assert_eq!(field::parse(&by_id(&f, "ud4").spec, "number").unwrap(), "1");
        // Cookie/Digest enm berkunci jarang descriptor apa adanya.
        let cookie = by_id(&f, "udb");
        assert_eq!(field::parse(&cookie.spec, "4 bytes").unwrap(), "4");
        assert_eq!(field::display(&cookie.spec, "0"), "0");
        assert!(field::parse(&cookie.spec, "1").is_err());
        let digest = by_id(&f, "ud8");
        assert_eq!(field::parse(&digest.spec, "none").unwrap(), "99");
        assert_eq!(field::display(&digest.spec, "99"), "none");
        // Opt ber-id L2TPv3 Ether Interface List: bool pengaktif
        // + anak enm dinamis daftar interface [20,90].
        let opt = by_id(&f, "bdc");
        assert_eq!(opt.ty, "opt-bool");
        assert_eq!(opt.spec.default_canonical(), "no");
        let list = by_id(&f, "udd");
        assert_eq!(list.name, "udd");
        assert!(list.spec.dynamic_values && list.spec.options.is_empty());
        assert_eq!(list.spec.default_canonical(), "");
        assert_eq!(field::parse(&list.spec, "list-mock").unwrap(), "list-mock");
    }

    #[test]
    fn batch19_l2tp_client13_cond_ipsec_route_l2tpv3() {
        let Some(f) = form19(13) else { return };
        assert_form(&f, "L2TP Client", "map", 23, true, false, false, false);
        assert!(f.nonpublic);
        assert_eq!(node_str(&f, "prefix"), "l2tp-out");
        assert_eq!(f.typevalue, Some(34));
        assert_eq!(tabs(&f), vec!["General", "Dial Out", "Advanced"]);
        assert_map_crud(&f);
        assert_eq!(dynamic_paths(&f), vec![vec![27, 102]]);
        // Tiga cond: ipsec bool, route bool, l2tpv3 enm bukan 0.
        let c = conds(
            &f,
            &[
                ("Use IPsec", "yes"),
                ("Add Default Route", "yes"),
                ("L2TP Protocol Version", "1"),
            ],
        );
        assert_eq!(c.get("ipsec"), Some(&true));
        assert_eq!(c.get("route"), Some(&true));
        assert_eq!(c.get("l2tpv3"), Some(&true));
        let c = conds(
            &f,
            &[
                ("Use IPsec", "no"),
                ("Add Default Route", "no"),
                ("L2TP Protocol Version", "0"),
            ],
        );
        assert_eq!(c.get("ipsec"), Some(&false));
        assert_eq!(c.get("route"), Some(&false));
        assert_eq!(c.get("l2tpv3"), Some(&false));
        // Connect To addr allow 46Dv pola SSTP Client.
        let connect = by_id(&f, "mfd");
        assert_eq!(connect.spec.allow, "46Dv");
        assert_eq!(field::parse(&connect.spec, "vpn.contoh.id").unwrap(), "vpn.contoh.id");
        assert!(field::parse(&connect.spec, "192.168.88.0/24").is_err());
        for id in ["uca", "ucb"] {
            assert_eq!(by_id(&f, id).spec.default_canonical(), "1450", "{id}");
            assert_eq!(by_id(&f, id).spec.max, Some(65535), "{id}");
        }
        // L2 MTU nonpublic di tengah form (urutan descriptor
        // beda dari client lain yang menaruhnya pertama).
        assert_eq!(f.fields[2].id, "u10065");
        assert!(f.fields[2].nonpublic);
        let pass = by_id(&f, "sd6");
        assert_eq!(pass.ty, "secret");
        assert_eq!(field::display(&pass.spec, "contoh-mock"), "••••••••");
        assert_eq!(by_id(&f, "ud9").spec.default_canonical(), "4294967294");
        assert!(by_id(&f, "ue4").spec.optional);
        assert_eq!(by_id(&f, "ue4").ty, "ipaddr");
        assert_eq!(by_id(&f, "bfe").spec.default_canonical(), "no");
        assert_eq!(field::parse(&by_id(&f, "ue5").spec, "yes").unwrap(), "1");
        assert_eq!(by_id(&f, "be1").ty, "bool");
        let secret = by_id(&f, "se2");
        assert_eq!(secret.ty, "secret");
        assert_eq!(field::display(&secret.spec, "contoh-mock"), "••••••••");
        // Versi protokol + field L2TPv3 cond-nya.
        let version = by_id(&f, "ue6");
        assert_eq!(version.spec.default_canonical(), "0");
        assert_eq!(field::display(&version.spec, "0"), "l2tpv2");
        assert_eq!(field::parse(&version.spec, "l2tpv3 udp").unwrap(), "2");
        let circuit = by_id(&f, "se9");
        assert_eq!(circuit.spec.min, Some(1));
        assert_eq!(circuit.spec.default_canonical(), "mock");
        assert_eq!(field::display(&by_id(&f, "ueb").spec, "0"), "0 bytes");
        assert_eq!(field::parse(&by_id(&f, "ue8").spec, "sha1").unwrap(), "1");
        assert_eq!(by_id(&f, "udb").spec.default_canonical(), "30");
    }


    // ================= Batch 20: PPP II OVPN PPPoE secrets profiles active =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch20_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("ppp.jg", "", "PPP")?;
          out.extend(m.forms[14..29].iter().cloned().map(|f| ("PPP".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch20_agregat_15_form_237_field() {
        let Some(all) = batch20_forms() else { return };
        assert_eq!(all.len(), 15);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 237);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Export .ovpn", "OVPN Server Binding", "OVPN Client", "Import .ovpn", "PPPoE Server Binding", "PPPoE Client", "PPPoE Scan", "PPPoE Servers", "OVPN Servers", "Secrets", "PPP Authentication & Accounting", "Profiles", "Active Connections", "L2TP Ethernet", "L2TP Secrets"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![9, 2, 21, 7, 6, 22, 4, 14, 23, 18, 5, 59, 11, 33, 3]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 1, 0, 1, 4, 4, 0, 0, 0, 3, 0, 0, 2, 10, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![3, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch20_0_export_ovpn() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "PPP");
        assert_form(f, "Export .ovpn", "action", 9, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch20_1_ovpn_server_binding() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "PPP");
        assert_form(f, "OVPN Server Binding", "map", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_2_ovpn_client() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "PPP");
        assert_form(f, "OVPN Client", "map", 21, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Dial Out"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_3_import_ovpn() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "PPP");
        assert_form(f, "Import .ovpn", "action", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch20_4_pppoe_server_binding() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "PPP");
        assert_form(f, "PPPoE Server Binding", "map", 6, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_5_pppoe_client() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "PPP");
        assert_form(f, "PPPoE Client", "map", 22, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Dial Out", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_6_pppoe_scan() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "PPP");
        assert_form(f, "PPPoE Scan", "query", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch20_7_pppoe_servers() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "PPP");
        assert_form(f, "PPPoE Servers", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_8_ovpn_servers() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "PPP");
        assert_form(f, "OVPN Servers", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_9_secrets() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "PPP");
        assert_form(f, "Secrets", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_10_ppp_authentication_accounting() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "PPP");
        assert_form(f, "PPP Authentication & Accounting", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch20_11_profiles() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "PPP");
        assert_form(f, "Profiles", "map", 59, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Protocols", "Limits", "Queue", "Up", "Down"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_12_active_connections() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "PPP");
        assert_form(f, "Active Connections", "map", 11, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_13_l2tp_ethernet() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "PPP");
        assert_form(f, "L2TP Ethernet", "map", 33, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Unmanaged", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch20_14_l2tp_secrets() {
        let Some(all) = batch20_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "PPP");
        assert_form(f, "L2TP Secrets", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 21: Hotspot =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch21_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("hotspot.jg", "IP", "Hotspot")?;
          out.extend(m.forms[0..12].iter().cloned().map(|f| ("Hotspot".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch21_agregat_12_form_201_field() {
        let Some(all) = batch21_forms() else { return };
        assert_eq!(all.len(), 12);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 201);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Servers", "Hotspot Setup", "Server Profiles", "Users", "User Profiles", "Active", "Hosts", "IP Bindings", "Service Ports", "Walled Garden", "Walled Garden IP List", "Cookies"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![11, 11, 30, 19, 32, 20, 19, 6, 2, 23, 23, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![2, 0, 0, 5, 0, 8, 8, 0, 1, 4, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 2, 0, 0, 0, 1, 1, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch21_0_servers() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Servers", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_1_hotspot_setup() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Hotspot Setup", "setup", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Select interface to run HotSpot on", "Set HotSpot address for interface", "Set pool for HotSpot addresses", "Select hotspot SSL certificate", "Import SSL certificate", "Select SMTP server", "Setup DNS configuration", "DNS name of local hotspot server", "Create local HotSpot user"]);
        assert_round_trip(f);
    }

    #[test]
    fn batch21_2_server_profiles() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Server Profiles", "map", 30, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Login", "RADIUS"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_3_users() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Users", "map", 19, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Limits", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_4_user_profiles() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "User Profiles", "map", 32, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Queue", "Advertise", "Scripts"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_5_active() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Active", "map", 20, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Statistics", "Traffic"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_6_hosts() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Hosts", "map", 19, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Statistics", "Traffic"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_7_ip_bindings() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "IP Bindings", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_8_service_ports() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Service Ports", "map", 2, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_9_walled_garden() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Walled Garden", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_10_walled_garden_ip_list() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Walled Garden IP List", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch21_11_cookies() {
        let Some(all) = batch21_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Hotspot");
        assert_form(f, "Cookies", "map", 5, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 22: System I identity clock resources license packages health =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch22_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "System", "Identity")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Identity".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Regulatory")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Regulatory".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Note")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Note".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Clock")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Clock".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Resources")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("Resources".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "License")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("License".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Packages")?;
          out.extend(m.forms[0..6].iter().cloned().map(|f| ("Packages".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Health")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Health".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "About")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("About".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch22_agregat_23_form_169_field() {
        let Some(all) = batch22_forms() else { return };
        assert_eq!(all.len(), 23);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 169);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Identity", "Regulatory", "System Note", "Clock", "Timezone", "Resources", "Hardware", "CPU", "IRQ", "RPS", "License", "License", "Renew License", "Packages", "Check Installation", "Check For Updates", "Local Update Packages", "Local Package Sources", "Mirror", "System Health", "Settings", "System Health", "About"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![2, 1, 3, 10, 1, 20, 20, 4, 8, 1, 8, 5, 4, 8, 1, 9, 8, 4, 9, 9, 17, 12, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 2, 0, 1, 0, 0, 4, 0, 7, 3, 1, 0, 0, 4, 1, 0, 1, 0, 2, 11, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![1, 0, 0, 0, 0, 3, 2, 0, 0, 0, 2, 0, 0, 1, 0, 1, 0, 0, 0, 0, 5, 1, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 4, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch22_0_identity() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Identity");
        assert_form(f, "Identity", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "sc", "mock");
    }

    #[test]
    fn batch22_1_regulatory() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Regulatory");
        assert_form(f, "Regulatory", "item", 1, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s1", "mock");
    }

    #[test]
    fn batch22_2_system_note() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Note");
        assert_form(f, "System Note", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1f6", "mock");
    }

    #[test]
    fn batch22_3_clock() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Clock");
        assert_form(f, "Clock", "item", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Time", "Manual Time Zone"]);
        assert_round_trip(f);
        assert_item(f, "u1e", "mock");
    }

    #[test]
    fn batch22_4_timezone() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Clock");
        assert_form(f, "Timezone", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_5_resources() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Resources");
        assert_form(f, "Resources", "item", 20, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u17", "mock");
    }

    #[test]
    fn batch22_6_hardware() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Resources");
        assert_form(f, "Hardware", "map", 20, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_7_cpu() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Resources");
        assert_form(f, "CPU", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_8_irq() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Resources");
        assert_form(f, "IRQ", "map", 8, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_9_rps() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Resources");
        assert_form(f, "RPS", "map", 1, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_10_license() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "License");
        assert_form(f, "License", "item", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s1", "mock");
    }

    #[test]
    fn batch22_11_license() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "License");
        assert_form(f, "License", "item", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "sd", "mock");
    }

    #[test]
    fn batch22_12_renew_license() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "License");
        assert_form(f, "Renew License", "action", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch22_13_packages() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Packages");
        assert_form(f, "Packages", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_14_check_installation() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Packages");
        assert_form(f, "Check Installation", "action", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch22_15_check_for_updates() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Packages");
        assert_form(f, "Check For Updates", "item", 9, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "ua", "mock");
    }

    #[test]
    fn batch22_16_local_update_packages() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Packages");
        assert_form(f, "Local Update Packages", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_17_local_package_sources() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Packages");
        assert_form(f, "Local Package Sources", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_18_mirror() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Packages");
        assert_form(f, "Mirror", "item", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bc8", "mock");
    }

    #[test]
    fn batch22_19_system_health() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Health");
        assert_form(f, "System Health", "map", 9, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch22_20_settings() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Health");
        assert_form(f, "Settings", "item", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b208", "mock");
    }

    #[test]
    fn batch22_21_system_health() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Health");
        assert_form(f, "System Health", "item", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "uf", "mock");
    }

    #[test]
    fn batch22_22_about() {
        let Some(all) = batch22_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "About");
        assert_form(f, "About", "item", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s1a", "mock");
    }

    // ================= Batch 23: System II users password certificates =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch23_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "System", "Users")?;
          out.extend(m.forms[0..10].iter().cloned().map(|f| ("Users".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Password")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Password".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Certificates")?;
          out.extend(m.forms[0..13].iter().cloned().map(|f| ("Certificates".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch23_agregat_25_form_239_field() {
        let Some(all) = batch23_forms() else { return };
        assert_eq!(all.len(), 25);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 239);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Users [13,3]", "Users", "Change Password", "Settings", "AAA", "Groups", "Skins", "SSH Keys", "SSH Private Keys", "Active Users", "Change", "Change Now", "Certificates", "Create Cert. Request", "Sign", "Sign via SCEP", "Add ACME Certificate", "Export", "Settings", "SCEP Servers", "SCEP RA", "Requests", "OTP", "CRL", "Built In CA"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![3, 13, 3, 2, 5, 4, 1, 13, 9, 11, 3, 3, 59, 5, 4, 3, 5, 4, 6, 5, 14, 14, 5, 9, 36]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 2, 0, 0, 0, 0, 0, 6, 2, 1, 0, 0, 20, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 7, 20]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 2, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 4, 3, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch23_0_users_13_3() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Users");
        assert_form(f, "Users [13,3]", "map", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_1_users() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Users");
        assert_form(f, "Users", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_2_change_password() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Users");
        assert_form(f, "Change Password", "item", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "ufe0001", "mock");
    }

    #[test]
    fn batch23_3_settings() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Users");
        assert_form(f, "Settings", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch23_4_aaa() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Users");
        assert_form(f, "AAA", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch23_5_groups() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Users");
        assert_form(f, "Groups", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_6_skins() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Users");
        assert_form(f, "Skins", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_7_ssh_keys() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Users");
        assert_form(f, "SSH Keys", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_8_ssh_private_keys() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Users");
        assert_form(f, "SSH Private Keys", "map", 9, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_9_active_users() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Users");
        assert_form(f, "Active Users", "map", 11, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_10_change() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Password");
        assert_form(f, "Change", "doit", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch23_11_change_now() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Password");
        assert_form(f, "Change Now", "doit", 3, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch23_12_certificates() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Certificates", "map", 59, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Key Usage", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_13_create_cert_request() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Create Cert. Request", "action", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch23_14_sign() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Sign", "action", 4, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch23_15_sign_via_scep() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Sign via SCEP", "doit", 3, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch23_16_add_acme_certificate() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Add ACME Certificate", "doit", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch23_17_export() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Export", "doit", 4, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch23_18_settings() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Settings", "item", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u8", "mock");
    }

    #[test]
    fn batch23_19_scep_servers() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Certificates");
        assert_form(f, "SCEP Servers", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_20_scep_ra() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Certificates");
        assert_form(f, "SCEP RA", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_21_requests() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Requests", "map", 14, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_22_otp() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Certificates");
        assert_form(f, "OTP", "map", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_23_crl() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Certificates");
        assert_form(f, "CRL", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch23_24_built_in_ca() {
        let Some(all) = batch23_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Certificates");
        assert_form(f, "Built In CA", "map", 36, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Key Usage", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 24: System III logging history console scripts scheduler watchdog ports =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch24_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "System", "Logging")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Logging".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "History")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("History".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Console")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Console".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Scripts")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Scripts".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Scheduler")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Scheduler".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Watchdog")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Watchdog".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Ports")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Ports".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Special Login")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Special Login".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "Log")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Log".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch24_agregat_17_form_121_field() {
        let Some(all) = batch24_forms() else { return };
        assert_eq!(all.len(), 17);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 121);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Rules", "Actions", "Logging [3,3]", "Logging [3,5]", "History", "Console", "Screen", "Console", "Scripts", "Jobs", "Environment", "Scheduler", "Watchdog", "Ports", "Remote Access", "Special Login", "Log"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![4, 28, 1, 1, 8, 6, 2, 5, 7, 6, 3, 11, 11, 9, 13, 2, 4]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 0, 2, 1, 0, 0, 3, 0, 2, 3, 0, 2, 2, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch24_0_rules() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Logging");
        assert_form(f, "Rules", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_1_actions() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Logging");
        assert_form(f, "Actions", "map", 28, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_2_logging_3_3() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Logging");
        assert_form(f, "Logging [3,3]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_3_logging_3_5() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Logging");
        assert_form(f, "Logging [3,5]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_4_history() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "History");
        assert_form(f, "History", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_5_console() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Console");
        assert_form(f, "Console", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_6_screen() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Console");
        assert_form(f, "Screen", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch24_7_console() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Console");
        assert_form(f, "Console", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_8_scripts() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Scripts");
        assert_form(f, "Scripts", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_9_jobs() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Scripts");
        assert_form(f, "Jobs", "map", 6, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_10_environment() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Scripts");
        assert_form(f, "Environment", "map", 3, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_11_scheduler() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Scheduler");
        assert_form(f, "Scheduler", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_12_watchdog() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Watchdog");
        assert_form(f, "Watchdog", "item", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Watchdog", "Ping Watchdog", "Supout Settings"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch24_13_ports() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Ports");
        assert_form(f, "Ports", "map", 9, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_14_remote_access() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Ports");
        assert_form(f, "Remote Access", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_15_special_login() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Special Login");
        assert_form(f, "Special Login", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch24_16_log() {
        let Some(all) = batch24_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Log");
        assert_form(f, "Log", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 25: System IV routerboard LED disks partition BTRFS supout reboot =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch25_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "System", "RouterBOARD")?;
          out.extend(m.forms[0..12].iter().cloned().map(|f| ("RouterBOARD".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "LEDs")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("LEDs".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Disks")?;
          out.extend(m.forms[0..9].iter().cloned().map(|f| ("Disks".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "LCD")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("LCD".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "Partition")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("Partition".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "BTRFS")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("BTRFS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "Make Supout.rif")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Make Supout.rif".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Reboot")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Reboot".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Shutdown")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Shutdown".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Reset Configuration")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Reset Configuration".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch25_agregat_46_form_360_field() {
        let Some(all) = batch25_forms() else { return };
        assert_eq!(all.len(), 46);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 360);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["RouterBOARD", "Settings", "PoE Settings", "USB", "USB Power Reset", "Mode Button", "Reset Button", "CPU Frequency", "Mem Data Rate", "Boot Devices", "SIM Slots", "SIM Links", "Triggers", "Settings", "LEDs", "Disks", "Settings", "Format Drive", "Check File System", "Repair File System", "Smart Info", "Copy", "NVMe Discover", "Test Disks", "LCD", "Pin", "LCD Screen List", "LCD Interface List", "LCD Page List", "Partitions", "Repartition", "Copy To", "Save Config To", "Restore Config From", "BTRFS", "Add Device", "Remove Device", "Replace Device", "Balance Start", "Subvolume", "Transfer", "Make it!", "Reboot", "Shutdown", "Reset Configuration", "Default Configuration"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![9, 23, 2, 3, 2, 4, 4, 1, 1, 1, 1, 1, 7, 1, 1, 146, 5, 5, 2, 2, 2, 6, 4, 21, 9, 2, 2, 4, 1, 6, 1, 2, 2, 2, 17, 2, 2, 3, 4, 26, 11, 2, 0, 0, 7, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![9, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 2, 0, 0, 0, 0, 11, 0, 0, 0, 0, 15, 2, 0, 0, 0, 0, 1]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![1, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 1, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch25_0_routerboard() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "RouterBOARD", "item", 9, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b10", "mock");
    }

    #[test]
    fn batch25_1_settings() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "Settings", "item", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1a", "mock");
    }

    #[test]
    fn batch25_2_poe_settings() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "PoE Settings", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s3", "mock");
    }

    #[test]
    fn batch25_3_usb() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "USB", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch25_4_usb_power_reset() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "USB Power Reset", "doit", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_5_mode_button() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "Mode Button", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch25_6_reset_button() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "Reset Button", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch25_7_cpu_frequency() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "CPU Frequency", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_8_mem_data_rate() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "Mem Data Rate", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_9_boot_devices() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "Boot Devices", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_10_sim_slots() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "SIM Slots", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_11_sim_links() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "RouterBOARD");
        assert_form(f, "SIM Links", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_12_triggers() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "LEDs");
        assert_form(f, "Triggers", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_13_settings() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "LEDs");
        assert_form(f, "Settings", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch25_14_leds() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "LEDs");
        assert_form(f, "LEDs", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_15_disks() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Disks");
        assert_form(f, "Disks", "map", 146, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_16_settings() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Disks");
        assert_form(f, "Settings", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "sc", "mock");
    }

    #[test]
    fn batch25_17_format_drive() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Disks");
        assert_form(f, "Format Drive", "query", 5, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_18_check_file_system() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Disks");
        assert_form(f, "Check File System", "query", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_19_repair_file_system() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Disks");
        assert_form(f, "Repair File System", "query", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_20_smart_info() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Disks");
        assert_form(f, "Smart Info", "query", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_21_copy() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Disks");
        assert_form(f, "Copy", "query", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_22_nvme_discover() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Disks");
        assert_form(f, "NVMe Discover", "query", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_23_test_disks() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Disks");
        assert_form(f, "Test Disks", "query", 21, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch25_24_lcd() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "LCD");
        assert_form(f, "LCD", "item", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bfe000a", "mock");
    }

    #[test]
    fn batch25_25_pin() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "LCD");
        assert_form(f, "Pin", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s6a", "mock");
    }

    #[test]
    fn batch25_26_lcd_screen_list() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "LCD");
        assert_form(f, "LCD Screen List", "map", 2, true, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_27_lcd_interface_list() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "LCD");
        assert_form(f, "LCD Interface List", "map", 4, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_28_lcd_page_list() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "LCD");
        assert_form(f, "LCD Page List", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_29_partitions() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "Partition");
        assert_form(f, "Partitions", "map", 6, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_30_repartition() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[30];
        assert_eq!(menu, "Partition");
        assert_form(f, "Repartition", "doit", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_31_copy_to() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[31];
        assert_eq!(menu, "Partition");
        assert_form(f, "Copy To", "action", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch25_32_save_config_to() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[32];
        assert_eq!(menu, "Partition");
        assert_form(f, "Save Config To", "action", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch25_33_restore_config_from() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[33];
        assert_eq!(menu, "Partition");
        assert_form(f, "Restore Config From", "action", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch25_34_btrfs() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[34];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "BTRFS", "map", 17, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_35_add_device() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[35];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Add Device", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_36_remove_device() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[36];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Remove Device", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_37_replace_device() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[37];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Replace Device", "doit", 3, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_38_balance_start() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[38];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Balance Start", "doit", 4, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_39_subvolume() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[39];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Subvolume", "map", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_40_transfer() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[40];
        assert_eq!(menu, "BTRFS");
        assert_form(f, "Transfer", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch25_41_make_it() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[41];
        assert_eq!(menu, "Make Supout.rif");
        assert_form(f, "Make it!", "action", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch25_42_reboot() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[42];
        assert_eq!(menu, "Reboot");
        assert_form(f, "Reboot", "doit", 0, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_43_shutdown() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[43];
        assert_eq!(menu, "Shutdown");
        assert_form(f, "Shutdown", "doit", 0, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_44_reset_configuration() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[44];
        assert_eq!(menu, "Reset Configuration");
        assert_form(f, "Reset Configuration", "doit", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch25_45_default_configuration() {
        let Some(all) = batch25_forms() else { return };
        let (menu, f) = &all[45];
        assert_eq!(menu, "Reset Configuration");
        assert_form(f, "Default Configuration", "item", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s2", "mock");
    }

    // ================= Batch 26: Files Log Terminal descriptor =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch26_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "", "Files")?;
          out.extend(m.forms[0..19].iter().cloned().map(|f| ("Files".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "", "New Terminal")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("New Terminal".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch26_agregat_20_form_62_field() {
        let Some(all) = batch26_forms() else { return };
        assert_eq!(all.len(), 20);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 62);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["File", "Text File", "Directory", "Store", "Package", "Backup", "Script", "Support Info", "SSH Key", "Backup Config", "Restore", "Share", "Unshare", "Cloud Backup", "Upload Backup", "Download Backup", "Remove Backup", "Sync", "Rsync Daemon", "Terminal"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![16, 0, 0, 0, 3, 0, 0, 0, 0, 4, 3, 5, 2, 6, 7, 5, 2, 8, 1, 0]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 1, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch26_0_file() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Files");
        assert_form(f, "File", "map", 16, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_1_text_file() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Files");
        assert_form(f, "Text File", "map", 0, true, false, false, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_2_directory() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Files");
        assert_form(f, "Directory", "map", 0, true, false, false, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_3_store() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Files");
        assert_form(f, "Store", "map", 0, true, false, true, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_4_package() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Files");
        assert_form(f, "Package", "map", 3, true, true, true, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_5_backup() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Files");
        assert_form(f, "Backup", "map", 0, true, true, true, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_6_script() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Files");
        assert_form(f, "Script", "map", 0, true, true, false, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_7_support_info() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Files");
        assert_form(f, "Support Info", "map", 0, true, true, false, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_8_ssh_key() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Files");
        assert_form(f, "SSH Key", "map", 0, true, true, false, true);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_9_backup_config() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Files");
        assert_form(f, "Backup Config", "doit", 4, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch26_10_restore() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Files");
        assert_form(f, "Restore", "doit", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch26_11_share() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Files");
        assert_form(f, "Share", "action", 5, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch26_12_unshare() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Files");
        assert_form(f, "Unshare", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch26_13_cloud_backup() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Files");
        assert_form(f, "Cloud Backup", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_14_upload_backup() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Files");
        assert_form(f, "Upload Backup", "action", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch26_15_download_backup() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Files");
        assert_form(f, "Download Backup", "action", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch26_16_remove_backup() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Files");
        assert_form(f, "Remove Backup", "action", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch26_17_sync() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Files");
        assert_form(f, "Sync", "map", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch26_18_rsync_daemon() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Files");
        assert_form(f, "Rsync Daemon", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "ba", "mock");
    }

    #[test]
    fn batch26_19_terminal() {
        let Some(all) = batch26_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "New Terminal");
        assert_form(f, "Terminal", "alias", 0, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
    }

    #[test]
    fn batch26_files_varian_pred_supportmsgid() {
        // Inventaris: Files 28 form/81 field termasuk set duplikat
        // File/Text File/Directory/Store/Package/Backup/Script/
        // Support Info/SSH Key x2. Satu set ber-pred supportmsgid,
        // set lain negasinya: tepat satu set tampil per capability,
        // bukan dobel. Caps default (support diketahui) = 19 form
        // Files; support tidak diketahui = set satunya, juga 19.
        let dir = ["inventaris/jg/7.25.2", "../inventaris/jg/7.25.2"]
            .iter().map(std::path::PathBuf::from).find(|p| p.is_dir());
        let Some(dir) = dir else { return };
        let text = std::fs::read_to_string(dir.join("roteros.jg")).unwrap();
        let root = parse_jg(&text).unwrap();
        for known in [true, false] {
            let caps = DeviceCaps { support_msgs_known: known, ..Default::default() };
            let mut w = Vec::new();
            let menus = menus_from_descriptor(&root, &caps, &mut w);
            let files = menus.iter().find(|m| m.group.is_empty() && m.name == "Files").unwrap();
            assert_eq!(files.forms.len(), 19, "support={known}");
            assert_eq!(files.forms.iter().map(|f| f.fields.len()).sum::<usize>(), 62);
            let file_forms = files.forms.iter().filter(|f| f.title == "File").count();
            assert_eq!(file_forms, 1, "set duplikat tidak dobel tampil support={known}");
        }
    }

    // ================= Batch 27: Tools I ping traceroute profile scan netwatch wol =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch27_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Ping")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Ping".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Traceroute")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Traceroute".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Profile")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Profile".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "IP Scan")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("IP Scan".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "Netwatch")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Netwatch".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "WoL")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("WoL".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "Flood Ping")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Flood Ping".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "Ping Speed")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Ping Speed".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch27_agregat_8_form_139_field() {
        let Some(all) = batch27_forms() else { return };
        assert_eq!(all.len(), 8);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 139);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Ping", "Traceroute", "Profile", "IP Scan", "Netwatch", "Wake on LAN", "Flood Ping", "Ping Speed"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![24, 29, 4, 10, 54, 2, 10, 6]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 1, 0, 0, 20, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 1, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![2, 6, 0, 1, 0, 0, 0, 2]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch27_0_ping() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Ping");
        assert_form(f, "Ping", "query", 24, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch27_1_traceroute() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Traceroute");
        assert_form(f, "Traceroute", "query", 29, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch27_2_profile() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Profile");
        assert_form(f, "Profile", "query", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch27_3_ip_scan() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "IP Scan");
        assert_form(f, "IP Scan", "query", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch27_4_netwatch() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Netwatch");
        assert_form(f, "Netwatch", "map", 54, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Host", "Status", "Up", "Down", "Test"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch27_5_wake_on_lan() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "WoL");
        assert_form(f, "Wake on LAN", "doit", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch27_6_flood_ping() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Flood Ping");
        assert_form(f, "Flood Ping", "action", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch27_7_ping_speed() {
        let Some(all) = batch27_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Ping Speed");
        assert_form(f, "Ping Speed", "action", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    // ================= Batch 28: Tools II bandwidth speed traffic monitor torch =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch28_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Bandwidth Test")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Bandwidth Test".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "BTest Server")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("BTest Server".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Speed Test")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Speed Test".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Traffic Monitor")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Traffic Monitor".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Torch")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Torch".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch28_agregat_6_form_101_field() {
        let Some(all) = batch28_forms() else { return };
        assert_eq!(all.len(), 6);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 101);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Bandwidth Test", "BTest Server Settings", "Sessions", "Speed Test", "Traffic Monitor", "Torch"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![26, 8, 5, 14, 6, 42]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![5, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![2, 0, 0, 0, 0, 9]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch28_0_bandwidth_test() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Bandwidth Test");
        assert_form(f, "Bandwidth Test", "action", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch28_1_btest_server_settings() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "BTest Server");
        assert_form(f, "BTest Server Settings", "item", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch28_2_sessions() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "BTest Server");
        assert_form(f, "Sessions", "map", 5, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch28_3_speed_test() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Speed Test");
        assert_form(f, "Speed Test", "action", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch28_4_traffic_monitor() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Traffic Monitor");
        assert_form(f, "Traffic Monitor", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch28_5_torch() {
        let Some(all) = batch28_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Torch");
        assert_form(f, "Torch", "query", 42, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    // ================= Batch 29: Tools III sniffer traffic generator apptraffic =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch29_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Packet Sniffer")?;
          out.extend(m.forms[0..6].iter().cloned().map(|f| ("Packet Sniffer".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Traffic Generator")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("Traffic Generator".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Traffic Generator Stats")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Traffic Generator Stats".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Apptraffic")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Apptraffic".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch29_agregat_20_form_458_field() {
        let Some(all) = batch29_forms() else { return };
        assert_eq!(all.len(), 20);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 458);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Packet Sniffer Settings", "Packets", "Connections", "Hosts", "Protocols", "Quick", "Traffic Generator", "Inject Pcap", "Quick Start", "Ports", "Packet Templates", "Raw Packet Templates", "Streams", "Streams", "Latency Distribution", "Ports", "Raw", "Applications", "Configuration", "Categories"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![62, 27, 9, 7, 6, 84, 14, 8, 22, 3, 73, 17, 10, 17, 7, 21, 19, 26, 1, 25]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 0, 0, 0, 0, 0, 3, 0, 0, 1, 31, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![28, 2, 0, 0, 0, 32, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch29_0_packet_sniffer_settings() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Packet Sniffer Settings", "item", 62, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Streaming", "Filter"]);
        assert_round_trip(f);
        assert_item(f, "u3", "mock");
    }

    #[test]
    fn batch29_1_packets() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Packets", "map", 27, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "IP", "Packet"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_2_connections() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Connections", "map", 9, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_3_hosts() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Hosts", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_4_protocols() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Protocols", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_5_quick() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Packet Sniffer");
        assert_form(f, "Quick", "query", 84, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch29_6_traffic_generator() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Traffic Generator", "item", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u5", "mock");
    }

    #[test]
    fn batch29_7_inject_pcap() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Inject Pcap", "action", 8, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch29_8_quick_start() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Quick Start", "query", 22, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch29_9_ports() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Ports", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_10_packet_templates() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Packet Templates", "map", 73, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "MAC", "VLAN", "IP", "UDP", "TCP", "Raw", "IPv6"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_11_raw_packet_templates() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Raw Packet Templates", "map", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_12_streams() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Traffic Generator");
        assert_form(f, "Streams", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_13_streams() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Traffic Generator Stats");
        assert_form(f, "Streams", "map", 17, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_14_latency_distribution() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Traffic Generator Stats");
        assert_form(f, "Latency Distribution", "query", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch29_15_ports() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Traffic Generator Stats");
        assert_form(f, "Ports", "map", 21, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_16_raw() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Traffic Generator Stats");
        assert_form(f, "Raw", "map", 19, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_17_applications() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Apptraffic");
        assert_form(f, "Applications", "map", 26, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Last Minute", "Last 10 Minutes", "Last Hour", "Last Day", "Last Week", "Total"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch29_18_configuration() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Apptraffic");
        assert_form(f, "Configuration", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bb", "mock");
    }

    #[test]
    fn batch29_19_categories() {
        let Some(all) = batch29_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Apptraffic");
        assert_form(f, "Categories", "map", 25, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Last Minute", "Last 10 Minutes", "Last Hour", "Last Day", "Last Week", "Total"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 30: Tools IV graphing email SMS telnet MAC server RoMON netinstall =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch30_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Graphing")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("Graphing".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Email")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Email".to_string(), f))); }
        { let m = descriptor_menu_group("advtool.jg", "Tools", "SMS")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("SMS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "Telnet")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Telnet".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "MAC Server")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("MAC Server".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Tools", "RoMON")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("RoMON".to_string(), f))); }
        { let m = descriptor_menu_group("netinstaller.jg", "Tools", "Netinstall")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("Netinstall".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch30_agregat_26_form_177_field() {
        let Some(all) = batch30_forms() else { return };
        assert_eq!(all.len(), 26);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 177);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Interface Rules", "Graphing Settings", "Queue Rules", "Resource Rules", "Interface Graphs", "Queue Graphs", "Resource Graphs", "Email Settings", "Send Email", "SMS", "Inbox", "Send SMS", "Telnet", "Active Sessions", "MAC Telnet Server", "MAC WinBox Server", "MAC Ping Server", "RoMON", "Ports", "Discovery", "Ping", "Netinstall", "Settings", "Cache", "Devices", "Install"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![4, 2, 5, 3, 5, 5, 14, 13, 15, 8, 3, 9, 10, 3, 1, 1, 1, 4, 4, 10, 13, 20, 1, 6, 13, 4]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 5, 5, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 8, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch30_0_interface_rules() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Interface Rules", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_1_graphing_settings() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Graphing Settings", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch30_2_queue_rules() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Queue Rules", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_3_resource_rules() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Resource Rules", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_4_interface_graphs() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Interface Graphs", "map", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Daily", "Weekly", "Monthly", "Yearly"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_5_queue_graphs() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Queue Graphs", "map", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Daily", "Weekly", "Monthly", "Yearly"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_6_resource_graphs() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Graphing");
        assert_form(f, "Resource Graphs", "map", 14, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Daily", "Weekly", "Monthly", "Yearly"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_7_email_settings() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Email");
        assert_form(f, "Email Settings", "item", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch30_8_send_email() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Email");
        assert_form(f, "Send Email", "doit", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch30_9_sms() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "SMS");
        assert_form(f, "SMS", "item", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b7", "mock");
    }

    #[test]
    fn batch30_10_inbox() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "SMS");
        assert_form(f, "Inbox", "map", 3, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_11_send_sms() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "SMS");
        assert_form(f, "Send SMS", "doit", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch30_12_telnet() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Telnet");
        assert_form(f, "Telnet", "termopen", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
    }

    #[test]
    fn batch30_13_active_sessions() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "MAC Server");
        assert_form(f, "Active Sessions", "map", 3, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_14_mac_telnet_server() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "MAC Server");
        assert_form(f, "MAC Telnet Server", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u4", "mock");
    }

    #[test]
    fn batch30_15_mac_winbox_server() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "MAC Server");
        assert_form(f, "MAC WinBox Server", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u2", "mock");
    }

    #[test]
    fn batch30_16_mac_ping_server() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "MAC Server");
        assert_form(f, "MAC Ping Server", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch30_17_romon() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "RoMON");
        assert_form(f, "RoMON", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch30_18_ports() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "RoMON");
        assert_form(f, "Ports", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_19_discovery() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "RoMON");
        assert_form(f, "Discovery", "query", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch30_20_ping() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "RoMON");
        assert_form(f, "Ping", "query", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch30_21_netinstall() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Netinstall");
        assert_form(f, "Netinstall", "map", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_22_settings() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Netinstall");
        assert_form(f, "Settings", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s19", "mock");
    }

    #[test]
    fn batch30_23_cache() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Netinstall");
        assert_form(f, "Cache", "map", 6, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_24_devices() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Netinstall");
        assert_form(f, "Devices", "map", 13, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch30_25_install() {
        let Some(all) = batch30_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "Netinstall");
        assert_form(f, "Install", "doit", 4, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    // ================= Batch 31: WiFi wave2 I interface CAP scan config =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch31_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("wave2.jg", "", "WiFi")?;
          out.extend(m.forms[0..13].iter().cloned().map(|f| ("WiFi".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch31_agregat_13_form_481_field() {
        let Some(all) = batch31_forms() else { return };
        assert_eq!(all.len(), 13);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 481);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["WiFi", "CAP", "CAPsMAN", "WPS Client", "Scan", "Freq. Usage", "Spectral Scan", "Sniffer", "Flat Snoop", "Network", "Network Radios", "Labels", "Configuration"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![159, 15, 9, 11, 9, 10, 5, 13, 34, 54, 24, 1, 137]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![8, 4, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![9, 0, 0, 2, 0, 0, 0, 1, 1, 0, 0, 0, 8]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch31_0_wifi() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "WiFi");
        assert_form(f, "WiFi", "map", 159, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Configuration", "Channel", "Security", "FT", "AAA", "Datapath", "Interworking", "Steering", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch31_1_cap() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "WiFi");
        assert_form(f, "CAP", "item", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bfe000a", "mock");
    }

    #[test]
    fn batch31_2_capsman() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "WiFi");
        assert_form(f, "CAPsMAN", "item", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bfe000a", "mock");
    }

    #[test]
    fn batch31_3_wps_client() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "WiFi");
        assert_form(f, "WPS Client", "action", 11, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch31_4_scan() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Scan", "query", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch31_5_freq_usage() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Freq. Usage", "query", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch31_6_spectral_scan() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Spectral Scan", "query", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch31_7_sniffer() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Sniffer", "query", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch31_8_flat_snoop() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Flat Snoop", "query", 34, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch31_9_network() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Network", "map", 54, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Configuration", "Security", "FT", "Datapath"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch31_10_network_radios() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Network Radios", "map", 24, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Configuration", "Channel", "Security"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch31_11_labels() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Labels", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch31_12_configuration() {
        let Some(all) = batch31_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Configuration", "map", 137, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Configuration", "Channel", "Security", "FT", "AAA", "Datapath", "Interworking", "Steering"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 32: WiFi wave2 II channel security datapath registration ACL =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch32_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("wave2.jg", "", "WiFi")?;
          out.extend(m.forms[13..33].iter().cloned().map(|f| ("WiFi".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch32_agregat_20_form_230_field() {
        let Some(all) = batch32_forms() else { return };
        assert_eq!(all.len(), 20);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 230);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Channel", "Security", "Multi Passphrase Group", "WiFi [138,32]", "AAA", "Datapath", "Interworking", "Steering", "Neighbor Group", "Registration", "Access List", "Provisioning", "Radios", "Regulatory Info", "Radios Settings", "Remote CAP", "Set Identity", "Connect", "Countries", "All Countries"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![14, 34, 6, 1, 8, 9, 43, 10, 2, 21, 19, 14, 28, 3, 2, 10, 2, 2, 1, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch32_0_channel() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Channel", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_1_security() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Security", "map", 34, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Security", "FT"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_2_multi_passphrase_group() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Multi Passphrase Group", "map", 6, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_3_wifi_138_32() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "WiFi");
        assert_form(f, "WiFi [138,32]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_4_aaa() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "WiFi");
        assert_form(f, "AAA", "map", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_5_datapath() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Datapath", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_6_interworking() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Interworking", "map", 43, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_7_steering() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Steering", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_8_neighbor_group() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Neighbor Group", "map", 2, true, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_9_registration() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Registration", "map", 21, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_10_access_list() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Access List", "map", 19, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_11_provisioning() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Provisioning", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_12_radios() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Radios", "map", 28, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_13_regulatory_info() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Regulatory Info", "action", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch32_14_radios_settings() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Radios Settings", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bdb01", "mock");
    }

    #[test]
    fn batch32_15_remote_cap() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Remote CAP", "map", 10, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_16_set_identity() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Set Identity", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch32_17_connect() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Connect", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch32_18_countries() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "WiFi");
        assert_form(f, "Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch32_19_all_countries() {
        let Some(all) = batch32_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "WiFi");
        assert_form(f, "All Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 33: Wireless legacy I interface hardware virtual WDS scan =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch33_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("wlan6.jg", "Wireless", "Wireless")?;
          out.extend(m.forms[0..33].iter().cloned().map(|f| ("Wireless".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch33_agregat_33_form_402_field() {
        let Some(all) = batch33_forms() else { return };
        assert_eq!(all.len(), 33);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 402);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["WiFi Interfaces", "CAP", "Wireless", "Wireless (Hardware)", "Wireless (Atheros AR5212)", "Wireless (Atheros AR5211)", "Wireless (Prism)", "Wireless (Atheros AR5213)", "Wireless (Atheros AR5413)", "Wireless (Atheros 11N)", "Wireless (Atheros AR9271)", "Wireless (Atheros AR9300)", "Wireless (Atheros AR92xx)", "Wireless (Atheros AR9888)", "Wireless (IPQ4019)", "Wireless (QCA9984)", "Wireless (QCA9888)", "Virtual", "WDS", "WPS Client", "Setup Repeater", "Scanner", "Freq. Usage", "Spectral Scan", "Alignment", "Wireless Alignment Settings", "Wireless Sniffer", "Wireless Sniffer Settings", "Wireless Sniffed Packets", "Wireless Snooper", "Wireless Frequency", "Wireless Network", "Wireless Station"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![16, 12, 4, 149, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 56, 4, 10, 6, 18, 4, 6, 11, 9, 13, 10, 9, 12, 0, 24, 29]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 2, 0, 56, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 31, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![4, 0, 4, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 2, 2]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 1]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch33_0_wifi_interfaces() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Wireless");
        assert_form(f, "WiFi Interfaces", "map", 16, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Wireless"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_1_cap() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Wireless");
        assert_form(f, "CAP", "item", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b3", "mock");
    }

    #[test]
    fn batch33_2_wireless() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless", "map", 4, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_3_wireless_hardware() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Hardware)", "map", 149, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Wireless", "HT", "WDS", "Nstreme", "NV2", "Status", "Compression Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_4_wireless_atheros_ar5212() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR5212)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_5_wireless_atheros_ar5211() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR5211)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_6_wireless_prism() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Prism)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_7_wireless_atheros_ar5213() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR5213)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_8_wireless_atheros_ar5413() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR5413)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_9_wireless_atheros_11n() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros 11N)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_10_wireless_atheros_ar9271() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR9271)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_11_wireless_atheros_ar9300() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR9300)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_12_wireless_atheros_ar92xx() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR92xx)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_13_wireless_atheros_ar9888() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (Atheros AR9888)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_14_wireless_ipq4019() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (IPQ4019)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_15_wireless_qca9984() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (QCA9984)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_16_wireless_qca9888() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless (QCA9888)", "map", 0, true, true, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_17_virtual() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Virtual", "map", 56, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Wireless", "WDS", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_18_wds() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Wireless");
        assert_form(f, "WDS", "map", 4, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "WDS"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_19_wps_client() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Wireless");
        assert_form(f, "WPS Client", "action", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch33_20_setup_repeater() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Setup Repeater", "action", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch33_21_scanner() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Scanner", "query", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch33_22_freq_usage() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Freq. Usage", "query", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch33_23_spectral_scan() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Spectral Scan", "query", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch33_24_alignment() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Alignment", "query", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch33_25_wireless_alignment_settings() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Alignment Settings", "item", 9, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch33_26_wireless_sniffer() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Sniffer", "action", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch33_27_wireless_sniffer_settings() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Sniffer Settings", "item", 10, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch33_28_wireless_sniffed_packets() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Sniffed Packets", "map", 9, true, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_29_wireless_snooper() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Snooper", "query", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch33_30_wireless_frequency() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[30];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Frequency", "map", 0, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_31_wireless_network() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[31];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Network", "map", 24, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Beacon", "Mikrotik"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch33_32_wireless_station() {
        let Some(all) = batch33_forms() else { return };
        let (menu, f) = &all[32];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Station", "map", 29, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Mikrotik"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 34: Wireless legacy II station W60G access security CAPsMAN =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch34_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("wlan6.jg", "Wireless", "Wireless")?;
          out.extend(m.forms[33..50].iter().cloned().map(|f| ("Wireless".to_string(), f))); }
        { let m = descriptor_menu_group("wlan6.jg", "Wireless", "CAPsMAN")?;
          out.extend(m.forms[0..17].iter().cloned().map(|f| ("CAPsMAN".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch34_agregat_34_form_544_field() {
        let Some(all) = batch34_forms() else { return };
        assert_eq!(all.len(), 34);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 544);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Wireless Snooper Settings", "W60G", "Align", "W60G Scanner", "W60G Station", "Nstreme Dual", "Access List", "Registration", "Connect List", "Security Profiles", "Channels", "Interworking Profiles", "Channel Lists", "Countries", "All Countries", "Freq. Modes", "Connect", "CAP Interface", "Manager", "AAA", "Provisioning", "Configurations", "Channels", "Datapaths", "Security Cfg.", "Access List", "Rates", "Remote CAP", "Set Identity", "Radio", "Registration Table", "Load Balancing Group", "CAPs Manager Interfaces", "CAPs Scanner"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![3, 24, 13, 7, 9, 40, 18, 58, 9, 36, 6, 44, 1, 1, 1, 1, 2, 75, 8, 5, 10, 61, 11, 13, 11, 17, 7, 11, 2, 6, 15, 1, 2, 16]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 11, 0, 0, 4, 10, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch34_0_wireless_snooper_settings() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Wireless Snooper Settings", "item", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch34_1_w60g() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Wireless");
        assert_form(f, "W60G", "map", 24, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Wireless", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_2_align() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Align", "action", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch34_3_w60g_scanner() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Wireless");
        assert_form(f, "W60G Scanner", "query", 7, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch34_4_w60g_station() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Wireless");
        assert_form(f, "W60G Station", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_5_nstreme_dual() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Nstreme Dual", "map", 40, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Nstreme Dual", "Data Rates", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_6_access_list() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Access List", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_7_registration() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Registration", "map", 58, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "802.1x", "Signal", "Nstreme", "NV2", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_8_connect_list() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Connect List", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_9_security_profiles() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Security Profiles", "map", 36, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "RADIUS", "EAP", "Static Keys"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_10_channels() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Channels", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_11_interworking_profiles() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Interworking Profiles", "map", 44, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "ANQP", "Hotspot 2.0"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_12_channel_lists() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Channel Lists", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_13_countries() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_14_all_countries() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Wireless");
        assert_form(f, "All Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_15_freq_modes() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Freq. Modes", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_16_connect() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Wireless");
        assert_form(f, "Connect", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch34_17_cap_interface() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "CAP Interface", "map", 75, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Wireless", "Channel", "Rates", "Datapath", "Security", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_18_manager() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Manager", "item", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch34_19_aaa() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "AAA", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s3", "mock");
    }

    #[test]
    fn batch34_20_provisioning() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Provisioning", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_21_configurations() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Configurations", "map", 61, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Wireless", "Channel", "Rates", "Datapath", "Security"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_22_channels() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Channels", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_23_datapaths() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Datapaths", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_24_security_cfg() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Security Cfg.", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_25_access_list() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Access List", "map", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_26_rates() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Rates", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_27_remote_cap() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Remote CAP", "map", 11, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_28_set_identity() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Set Identity", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch34_29_radio() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Radio", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_30_registration_table() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[30];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Registration Table", "map", 15, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_31_load_balancing_group() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[31];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "Load Balancing Group", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_32_caps_manager_interfaces() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[32];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "CAPs Manager Interfaces", "map", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch34_33_caps_scanner() {
        let Some(all) = batch34_forms() else { return };
        let (menu, f) = &all[33];
        assert_eq!(menu, "CAPsMAN");
        assert_form(f, "CAPs Scanner", "query", 16, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    // ================= Batch 35: IPv6 dasar addresses routes ND neighbors pool DHCPv6 =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch35_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Addresses")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Addresses".to_string(), f))); }
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Routes")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Routes".to_string(), f))); }
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "ND")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("ND".to_string(), f))); }
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Neighbors")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Neighbors".to_string(), f))); }
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Pool")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Pool".to_string(), f))); }
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Settings")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        { let m = descriptor_menu_group("dhcp.jg", "IPv6", "DHCPv6 Client")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("DHCPv6 Client".to_string(), f))); }
        { let m = descriptor_menu_group("dhcp.jg", "IPv6", "DHCPv6 Server")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("DHCPv6 Server".to_string(), f))); }
        { let m = descriptor_menu_group("dhcp.jg", "IPv6", "DHCPv6 Relay")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("DHCPv6 Relay".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch35_agregat_20_form_222_field() {
        let Some(all) = batch35_forms() else { return };
        assert_eq!(all.len(), 20);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 222);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Address", "Routes6", "Interfaces", "Settings", "Prefixes", "Default", "Proxy", "Neighbor List", "Pools", "Used Prefixes", "IPv6 Settings", "DHCP Client", "Client Options", "DHCP", "Bindings", "Options", "Option Sets", "DHCP Relay", "Relayed Bindings", "Options"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![15, 18, 18, 2, 11, 4, 2, 6, 7, 4, 19, 36, 4, 20, 29, 4, 2, 11, 5, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![4, 7, 0, 0, 2, 0, 0, 2, 3, 0, 6, 8, 1, 0, 9, 1, 0, 2, 0, 1]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch35_0_address() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Addresses");
        assert_form(f, "Address", "map", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_1_routes6() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Routes");
        assert_form(f, "Routes6", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "RIP", "OSPF"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_2_interfaces() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "ND");
        assert_form(f, "Interfaces", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_3_settings() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "ND");
        assert_form(f, "Settings", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch35_4_prefixes() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "ND");
        assert_form(f, "Prefixes", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_5_default() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "ND");
        assert_form(f, "Default", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b5", "mock");
    }

    #[test]
    fn batch35_6_proxy() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "ND");
        assert_form(f, "Proxy", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_7_neighbor_list() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Neighbors");
        assert_form(f, "Neighbor List", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_8_pools() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Pool");
        assert_form(f, "Pools", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_9_used_prefixes() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Pool");
        assert_form(f, "Used Prefixes", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_10_ipv6_settings() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Settings");
        assert_form(f, "IPv6 Settings", "item", 19, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b2a", "mock");
    }

    #[test]
    fn batch35_11_dhcp_client() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "DHCPv6 Client");
        assert_form(f, "DHCP Client", "map", 36, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["DHCP", "Advanced", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_12_client_options() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "DHCPv6 Client");
        assert_form(f, "Client Options", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_13_dhcp() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "DHCPv6 Server");
        assert_form(f, "DHCP", "map", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Queues", "Script"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_14_bindings() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "DHCPv6 Server");
        assert_form(f, "Bindings", "map", 29, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_15_options() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "DHCPv6 Server");
        assert_form(f, "Options", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_16_option_sets() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "DHCPv6 Server");
        assert_form(f, "Option Sets", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_17_dhcp_relay() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "DHCPv6 Relay");
        assert_form(f, "DHCP Relay", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_18_relayed_bindings() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "DHCPv6 Relay");
        assert_form(f, "Relayed Bindings", "map", 5, false, true, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch35_19_options() {
        let Some(all) = batch35_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "DHCPv6 Relay");
        assert_form(f, "Options", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 36: IPv6 Firewall I filter NAT =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch36_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Firewall")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Firewall".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch36_agregat_4_form_319_field() {
        let Some(all) = batch36_forms() else { return };
        assert_eq!(all.len(), 4);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 319);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Filter Rules", "Firewall [20,41]", "NAT", "Firewall [20,112]"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![163, 1, 154, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![2, 0, 2, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch36_0_filter_rules() {
        let Some(all) = batch36_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Filter Rules", "map", 163, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch36_1_firewall_20_41() {
        let Some(all) = batch36_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Firewall [20,41]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch36_2_nat() {
        let Some(all) = batch36_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Firewall");
        assert_form(f, "NAT", "map", 154, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch36_3_firewall_20_112() {
        let Some(all) = batch36_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Firewall [20,112]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 37: IPv6 Firewall II mangle raw connections address lists =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch37_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("ipv6.jg", "IPv6", "Firewall")?;
          out.extend(m.forms[4..11].iter().cloned().map(|f| ("Firewall".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch37_agregat_7_form_346_field() {
        let Some(all) = batch37_forms() else { return };
        assert_eq!(all.len(), 7);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 346);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Mangle", "Raw", "Firewall [20,88]", "Connections", "Address Lists", "Firewall [20,47]", "Firewall [20,43]"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![176, 124, 1, 37, 6, 1, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![2, 2, 0, 0, 1, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 1, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 1, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch37_0_mangle() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Mangle", "map", 176, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_1_raw() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Raw", "map", 124, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Advanced", "Extra", "Action", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_2_firewall_20_88() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Firewall [20,88]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_3_connections() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Connections", "map", 37, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_4_address_lists() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Address Lists", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_5_firewall_20_47() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Firewall [20,47]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch37_6_firewall_20_43() {
        let Some(all) = batch37_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Firewall");
        assert_form(f, "Firewall [20,43]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 38: Routing I RIP OSPF BFD tables nexthops rules =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch38_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Routing", "RIP")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("RIP".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "OSPF")?;
          out.extend(m.forms[0..9].iter().cloned().map(|f| ("OSPF".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "BFD")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("BFD".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Router ID")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Router ID".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Tables")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Tables".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Nexthops")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Nexthops".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Rules")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Rules".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Settings")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch38_agregat_24_form_212_field() {
        let Some(all) = batch38_forms() else { return };
        assert_eq!(all.len(), 24);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 212);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Instance", "Interface Templates", "Interface", "Neighbors", "Static Neighbors", "Keys", "RIP Key Chain", "Instances", "Areas", "Area Ranges", "Interface Templates", "Interfaces", "Static Neighbors", "Neighbors", "LSA", "OSPF [44,86]", "Configuration", "Session", "Router IDs", "Tables", "Nexthops", "Rules", "Routing Settings", "Chains"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![12, 13, 3, 7, 2, 5, 1, 15, 9, 4, 19, 18, 4, 13, 14, 1, 12, 16, 5, 4, 19, 9, 6, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 2, 0, 5, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 4, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch38_0_instance() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "RIP");
        assert_form(f, "Instance", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_1_interface_templates() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "RIP");
        assert_form(f, "Interface Templates", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_2_interface() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "RIP");
        assert_form(f, "Interface", "map", 3, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_3_neighbors() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "RIP");
        assert_form(f, "Neighbors", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_4_static_neighbors() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "RIP");
        assert_form(f, "Static Neighbors", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_5_keys() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "RIP");
        assert_form(f, "Keys", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_6_rip_key_chain() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "RIP");
        assert_form(f, "RIP Key Chain", "map", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_7_instances() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Instances", "map", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_8_areas() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Areas", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_9_area_ranges() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Area Ranges", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_10_interface_templates() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Interface Templates", "map", 19, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_11_interfaces() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Interfaces", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_12_static_neighbors() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Static Neighbors", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_13_neighbors() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "OSPF");
        assert_form(f, "Neighbors", "map", 13, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_14_lsa() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "OSPF");
        assert_form(f, "LSA", "map", 14, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_15_ospf_44_86() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "OSPF");
        assert_form(f, "OSPF [44,86]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_16_configuration() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "BFD");
        assert_form(f, "Configuration", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_17_session() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "BFD");
        assert_form(f, "Session", "map", 16, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_18_router_ids() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Router ID");
        assert_form(f, "Router IDs", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_19_tables() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Tables");
        assert_form(f, "Tables", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_20_nexthops() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Nexthops");
        assert_form(f, "Nexthops", "map", 19, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Immediate Gateway"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_21_rules() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Rules");
        assert_form(f, "Rules", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch38_22_routing_settings() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Settings");
        assert_form(f, "Routing Settings", "item", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b2c2f01", "mock");
    }

    #[test]
    fn batch38_23_chains() {
        let Some(all) = batch38_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Settings");
        assert_form(f, "Chains", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 39: Routing II BGP ISIS filters RPKI =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch39_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Routing", "BGP")?;
          out.extend(m.forms[0..9].iter().cloned().map(|f| ("BGP".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "ISIS")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("ISIS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "Filters")?;
          out.extend(m.forms[0..13].iter().cloned().map(|f| ("Filters".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "RPKI")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("RPKI".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch39_agregat_30_form_470_field() {
        let Some(all) = batch39_forms() else { return };
        assert_eq!(all.len(), 30);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 470);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Instances", "Templates", "Connections", "Sessions", "Resend", "Refresh", "Clear", "Dump Adv.", "VPN", "Instances", "Interface Templates", "Interfaces", "Neighbor", "LSP", "Rule", "Filter Wizard", "Select Rule", "Num Set", "Community Set", "Community Ext Set", "Community Large Set", "Chain", "Select Chain", "Filters [44,90]", "Filters [44,92]", "Filters [44,91]", "Filters [44,84]", "RPKI", "Sessions", "RPKI [44,93]"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![10, 39, 53, 57, 3, 2, 2, 2, 12, 24, 29, 22, 6, 7, 2, 129, 24, 2, 7, 7, 7, 1, 1, 1, 1, 1, 1, 9, 8, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 9, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch39_0_instances() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "BGP");
        assert_form(f, "Instances", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_1_templates() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "BGP");
        assert_form(f, "Templates", "map", 39, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Extra", "Attributes", "Filter"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_2_connections() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "BGP");
        assert_form(f, "Connections", "map", 53, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Extra", "Attributes", "Filter"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_3_sessions() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "BGP");
        assert_form(f, "Sessions", "map", 57, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Remote", "Local", "Attributes", "Filter", "Stats"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_4_resend() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "BGP");
        assert_form(f, "Resend", "doit", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch39_5_refresh() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "BGP");
        assert_form(f, "Refresh", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch39_6_clear() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "BGP");
        assert_form(f, "Clear", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch39_7_dump_adv() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "BGP");
        assert_form(f, "Dump Adv.", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch39_8_vpn() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "BGP");
        assert_form(f, "VPN", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_9_instances() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "ISIS");
        assert_form(f, "Instances", "map", 24, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "L1", "L2"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_10_interface_templates() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "ISIS");
        assert_form(f, "Interface Templates", "map", 29, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "PTP", "Broadcast"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_11_interfaces() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "ISIS");
        assert_form(f, "Interfaces", "map", 22, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_12_neighbor() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "ISIS");
        assert_form(f, "Neighbor", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_13_lsp() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "ISIS");
        assert_form(f, "LSP", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_14_rule() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Filters");
        assert_form(f, "Rule", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_15_filter_wizard() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Filters");
        assert_form(f, "Filter Wizard", "doit", 129, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Generic", "OSPF", "BGP"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch39_16_select_rule() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Filters");
        assert_form(f, "Select Rule", "map", 24, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_17_num_set() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Filters");
        assert_form(f, "Num Set", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_18_community_set() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Filters");
        assert_form(f, "Community Set", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_19_community_ext_set() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Filters");
        assert_form(f, "Community Ext Set", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_20_community_large_set() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Filters");
        assert_form(f, "Community Large Set", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_21_chain() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Filters");
        assert_form(f, "Chain", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_22_select_chain() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Filters");
        assert_form(f, "Select Chain", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_23_filters_44_90() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Filters");
        assert_form(f, "Filters [44,90]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_24_filters_44_92() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Filters");
        assert_form(f, "Filters [44,92]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_25_filters_44_91() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "Filters");
        assert_form(f, "Filters [44,91]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_26_filters_44_84() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "Filters");
        assert_form(f, "Filters [44,84]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_27_rpki() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "RPKI");
        assert_form(f, "RPKI", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_28_sessions() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "RPKI");
        assert_form(f, "Sessions", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch39_29_rpki_44_93() {
        let Some(all) = batch39_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "RPKI");
        assert_form(f, "RPKI [44,93]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 40: Routing III IGMP PIM GMP MPLS VPLS TE =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch40_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Routing", "IGMP Proxy")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("IGMP Proxy".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "PIM SM")?;
          out.extend(m.forms[0..12].iter().cloned().map(|f| ("PIM SM".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Routing", "GMP")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("GMP".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "MPLS", "MPLS")?;
          out.extend(m.forms[0..10].iter().cloned().map(|f| ("MPLS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "MPLS", "VPLS")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("VPLS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "MPLS", "Traffic Eng")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Traffic Eng".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "MPLS", "Settings")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch40_agregat_33_form_335_field() {
        let Some(all) = batch40_forms() else { return };
        assert_eq!(all.len(), 33);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 335);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Interface", "Settings", "MFC", "Instance", "Interface Template", "IGMP Interface Template", "Interface", "Neighbor", "Static RP", "UIB G", "UIB SG", "BSR", "RP Set", "Candidate", "RP Candidate", "GMP", "LDP Instance", "LDP Interface", "LDP Neighbor", "Accept Filter", "Advertise Filter", "Local Mapping", "Remote Mapping", "MPLS Interface", "MPLS Mangle", "Forwarding Table", "VPLS", "BGP VPLS", "Interface", "Tunnel Path", "Tunnel", "Flow", "MPLS Settings"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![17, 4, 9, 11, 12, 7, 17, 8, 3, 5, 7, 7, 8, 6, 5, 7, 10, 6, 18, 4, 4, 11, 9, 4, 6, 15, 23, 16, 16, 11, 28, 16, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![8, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 2, 2, 0, 1, 0, 7, 0, 5, 0, 5, 0, 2]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch40_0_interface() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "IGMP Proxy");
        assert_form(f, "Interface", "map", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_1_settings() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "IGMP Proxy");
        assert_form(f, "Settings", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u2", "mock");
    }

    #[test]
    fn batch40_2_mfc() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "IGMP Proxy");
        assert_form(f, "MFC", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_3_instance() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Instance", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_4_interface_template() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Interface Template", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_5_igmp_interface_template() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "IGMP Interface Template", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_6_interface() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Interface", "map", 17, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_7_neighbor() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Neighbor", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_8_static_rp() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Static RP", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_9_uib_g() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "UIB G", "map", 5, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_10_uib_sg() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "UIB SG", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_11_bsr() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "BSR", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_12_rp_set() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "RP Set", "map", 8, true, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_13_candidate() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "Candidate", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_14_rp_candidate() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "PIM SM");
        assert_form(f, "RP Candidate", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_15_gmp() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "GMP");
        assert_form(f, "GMP", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_16_ldp_instance() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "MPLS");
        assert_form(f, "LDP Instance", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_17_ldp_interface() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "MPLS");
        assert_form(f, "LDP Interface", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_18_ldp_neighbor() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "MPLS");
        assert_form(f, "LDP Neighbor", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_19_accept_filter() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "MPLS");
        assert_form(f, "Accept Filter", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_20_advertise_filter() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "MPLS");
        assert_form(f, "Advertise Filter", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_21_local_mapping() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "MPLS");
        assert_form(f, "Local Mapping", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_22_remote_mapping() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "MPLS");
        assert_form(f, "Remote Mapping", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_23_mpls_interface() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "MPLS");
        assert_form(f, "MPLS Interface", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_24_mpls_mangle() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "MPLS");
        assert_form(f, "MPLS Mangle", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_25_forwarding_table() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "MPLS");
        assert_form(f, "Forwarding Table", "map", 15, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_26_vpls() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "VPLS");
        assert_form(f, "VPLS", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "VPLS", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_27_bgp_vpls() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "VPLS");
        assert_form(f, "BGP VPLS", "map", 16, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_28_interface() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "Traffic Eng");
        assert_form(f, "Interface", "map", 16, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_29_tunnel_path() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "Traffic Eng");
        assert_form(f, "Tunnel Path", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_30_tunnel() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[30];
        assert_eq!(menu, "Traffic Eng");
        assert_form(f, "Tunnel", "map", 28, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "TE", "Bandwidth", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_31_flow() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[31];
        assert_eq!(menu, "Traffic Eng");
        assert_form(f, "Flow", "map", 16, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch40_32_mpls_settings() {
        let Some(all) = batch40_forms() else { return };
        let (menu, f) = &all[32];
        assert_eq!(menu, "Settings");
        assert_form(f, "MPLS Settings", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u2ca101", "mock");
    }

    // ================= Batch 41: Switch I settings ports VLAN rule host isolation L3HW =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch41_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Switch", "Settings")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "Ports")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Ports".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "VLAN")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("VLAN".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "Rule")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Rule".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "Host")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Host".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "Port Isolation")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Port Isolation".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "L3HW")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("L3HW".to_string(), f))); }
        { let menus = descriptor_menus("roteros.jg")?; let m = menus.iter().filter(|m| m.group == "Switch" && m.name == "Settings").nth(1)?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        { let menus = descriptor_menus("roteros.jg")?; let m = menus.iter().filter(|m| m.group == "Switch" && m.name == "Ports").nth(1)?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Ports".to_string(), f))); }
        { let menus = descriptor_menus("roteros.jg")?; let m = menus.iter().filter(|m| m.group == "Switch" && m.name == "VLAN").nth(1)?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("VLAN".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch41_agregat_19_form_358_field() {
        let Some(all) = batch41_forms() else { return };
        assert_eq!(all.len(), 19);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 358);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Switch", "Port", "VLAN", "Rule", "Host", "Port Isolation", "L3 Hw Settings", "Switch Settings", "Ports", "Trunk", "Port Isolation", "Port Leakage", "VLAN", "Eg. VLAN Tag", "In. VLAN Tran.", "Eg. VLAN Tran.", "1:1 VLAN Switching", "MAC Based VLAN", "Protocol Based VLAN"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![13, 19, 4, 63, 10, 4, 49, 30, 73, 2, 12, 12, 7, 2, 23, 20, 3, 3, 9]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 2, 0, 2, 1, 2, 34, 1, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 2, 0, 2, 0, 0, 1, 1, 11, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch41_0_switch() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Settings");
        assert_form(f, "Switch", "map", 13, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_1_port() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Ports");
        assert_form(f, "Port", "map", 19, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_2_vlan() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "VLAN");
        assert_form(f, "VLAN", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_3_rule() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Rule");
        assert_form(f, "Rule", "map", 63, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Match", "Action", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_4_host() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Host");
        assert_form(f, "Host", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_5_port_isolation() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Port Isolation");
        assert_form(f, "Port Isolation", "map", 4, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_6_l3_hw_settings() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "L3HW");
        assert_form(f, "L3 Hw Settings", "item", 49, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Advanced", "Monitor"]);
        assert_round_trip(f);
        assert_item(f, "b72", "mock");
    }

    #[test]
    fn batch41_7_switch_settings() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Settings");
        assert_form(f, "Switch Settings", "item", 30, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "VLAN", "Exceptions", "Mirror"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch41_8_ports() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Ports");
        assert_form(f, "Ports", "map", 73, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Ingress VLAN", "Egress VLAN", "Mirroring", "QoS", "Queues", "TPIDs", "Counters"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_9_trunk() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Ports");
        assert_form(f, "Trunk", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_10_port_isolation() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Ports");
        assert_form(f, "Port Isolation", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_11_port_leakage() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Ports");
        assert_form(f, "Port Leakage", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_12_vlan() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "VLAN");
        assert_form(f, "VLAN", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_13_eg_vlan_tag() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "VLAN");
        assert_form(f, "Eg. VLAN Tag", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_14_in_vlan_tran() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "VLAN");
        assert_form(f, "In. VLAN Tran.", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_15_eg_vlan_tran() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "VLAN");
        assert_form(f, "Eg. VLAN Tran.", "map", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_16_1_1_vlan_switching() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "VLAN");
        assert_form(f, "1:1 VLAN Switching", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_17_mac_based_vlan() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "VLAN");
        assert_form(f, "MAC Based VLAN", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch41_18_protocol_based_vlan() {
        let Some(all) = batch41_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "VLAN");
        assert_form(f, "Protocol Based VLAN", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 42: Switch II QoS FDB ACL =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch42_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "Switch", "QoS")?;
          out.extend(m.forms[0..10].iter().cloned().map(|f| ("QoS".to_string(), f))); }
        { let menus = descriptor_menus("roteros.jg")?; let m = menus.iter().filter(|m| m.group == "Switch" && m.name == "QoS").nth(1)?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("QoS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "FDBs")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("FDBs".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "Switch", "ACL")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("ACL".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch42_agregat_20_form_525_field() {
        let Some(all) = batch42_forms() else { return };
        assert_eq!(all.len(), 20);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 525);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Port", "Settings", "QoS Monitor", "Profile", "VLAN PCP Mapping", "IP DSCP Mapping", "Maps", "Priority Flow Control", "Tx Queue", "Tx Manager", "Shaper", "Ingress Port Policer", "QoS Groups", "QoS DSCP Map", "Policer QoS Map", "Unicast FDB", "Multicast FDB", "Reserved FDB", "ACL", "Policer"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![240, 7, 31, 7, 6, 5, 3, 10, 13, 5, 5, 13, 9, 6, 7, 9, 7, 5, 111, 26]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![216, 0, 31, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 3]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![88, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch42_0_port() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "QoS");
        assert_form(f, "Port", "map", 240, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Stats", "Usage", "PFC"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_1_settings() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "QoS");
        assert_form(f, "Settings", "item", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u121", "mock");
    }

    #[test]
    fn batch42_2_qos_monitor() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "QoS");
        assert_form(f, "QoS Monitor", "item", 31, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "uce4", "mock");
    }

    #[test]
    fn batch42_3_profile() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "QoS");
        assert_form(f, "Profile", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_4_vlan_pcp_mapping() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "QoS");
        assert_form(f, "VLAN PCP Mapping", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_5_ip_dscp_mapping() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "QoS");
        assert_form(f, "IP DSCP Mapping", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_6_maps() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "QoS");
        assert_form(f, "Maps", "map", 3, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_7_priority_flow_control() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "QoS");
        assert_form(f, "Priority Flow Control", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_8_tx_queue() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "QoS");
        assert_form(f, "Tx Queue", "map", 13, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_9_tx_manager() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "QoS");
        assert_form(f, "Tx Manager", "map", 5, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_10_shaper() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "QoS");
        assert_form(f, "Shaper", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_11_ingress_port_policer() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "QoS");
        assert_form(f, "Ingress Port Policer", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_12_qos_groups() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "QoS");
        assert_form(f, "QoS Groups", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_13_qos_dscp_map() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "QoS");
        assert_form(f, "QoS DSCP Map", "map", 6, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_14_policer_qos_map() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "QoS");
        assert_form(f, "Policer QoS Map", "map", 7, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_15_unicast_fdb() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "FDBs");
        assert_form(f, "Unicast FDB", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_16_multicast_fdb() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "FDBs");
        assert_form(f, "Multicast FDB", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_17_reserved_fdb() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "FDBs");
        assert_form(f, "Reserved FDB", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_18_acl() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "ACL");
        assert_form(f, "ACL", "map", 111, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["MAC", "VLAN", "IP", "Action", "Bypass"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch42_19_policer() {
        let Some(all) = batch42_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "ACL");
        assert_form(f, "Policer", "map", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 43: IP lanjutan I IPsec SSH cloud =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch43_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("secure.jg", "IP", "IPsec")?;
          out.extend(m.forms[0..12].iter().cloned().map(|f| ("IPsec".to_string(), f))); }
        { let m = descriptor_menu_group("secure.jg", "IP", "SSH")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("SSH".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Cloud")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Cloud".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch43_agregat_16_form_239_field() {
        let Some(all) = batch43_forms() else { return };
        assert_eq!(all.len(), 16);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 239);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Policies", "Statistics", "Proposals", "Groups", "Peers", "Identities", "Settings", "Profiles", "Active Peers", "Mode Configs", "Installed SAs", "Keys", "SSH", "Cloud", "Back To Home Users", "Back To Home Files"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![23, 25, 5, 1, 12, 23, 3, 12, 20, 14, 22, 12, 13, 27, 17, 10]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![6, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 1, 1, 21, 5, 5]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1]);
        for ((_, f), dup) in all.iter().zip(vec![1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 5, 2, 0, 1, 1]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch43_0_policies() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Policies", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Action", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_1_statistics() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Statistics", "item", 25, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["In", "Out"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch43_2_proposals() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Proposals", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_3_groups() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Groups", "map", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_4_peers() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Peers", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_5_identities() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Identities", "map", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_6_settings() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Settings", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch43_7_profiles() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Profiles", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_8_active_peers() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Active Peers", "map", 20, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_9_mode_configs() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Mode Configs", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_10_installed_sas() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Installed SAs", "map", 22, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Encryption", "Expires"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_11_keys() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "IPsec");
        assert_form(f, "Keys", "map", 12, false, true, false, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_12_ssh() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "SSH");
        assert_form(f, "SSH", "item", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u8", "mock");
    }

    #[test]
    fn batch43_13_cloud() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Cloud");
        assert_form(f, "Cloud", "item", 27, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Cloud", "BTH VPN", "BTH VPN WireGuard"]);
        assert_round_trip(f);
        assert_item(f, "b64", "mock");
    }

    #[test]
    fn batch43_14_back_to_home_users() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Cloud");
        assert_form(f, "Back To Home Users", "map", 17, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "User", "File Access", "Config"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch43_15_back_to_home_files() {
        let Some(all) = batch43_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Cloud");
        assert_form(f, "Back To Home Files", "map", 10, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 44: IP lanjutan II web proxy kid control traffic flow UPnP SMB socks =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch44_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "IP", "Web Proxy")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("Web Proxy".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Kid Control")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Kid Control".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Traffic Flow")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Traffic Flow".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "UPnP")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("UPnP".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "SMB")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("SMB".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Socks")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Socks".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Socksify")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Socksify".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Packing")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Packing".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Media")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Media".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "NAT PMP")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("NAT PMP".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "IP", "Reverse Proxy")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Reverse Proxy".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch44_agregat_27_form_325_field() {
        let Some(all) = batch44_forms() else { return };
        assert_eq!(all.len(), 27);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 325);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Web Proxy Settings", "Access", "Cache", "Direct", "Connections", "Cache Contents", "Web Proxy [96,7]", "Kids", "Devices", "Traffic Flow Settings", "Targets", "UPnP Settings", "Interfaces", "Settings", "Shares", "Users", "Settings", "Access", "Connections", "Users", "Socksify", "IP Packing", "Media", "Settings", "NAT PMP Settings", "Interfaces", "Rules"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![50, 26, 26, 26, 10, 4, 1, 21, 13, 48, 8, 3, 4, 5, 9, 4, 7, 16, 11, 4, 7, 4, 6, 1, 1, 4, 6]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![28, 1, 1, 1, 0, 0, 0, 2, 6, 4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch44_0_web_proxy_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Web Proxy Settings", "item", 50, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status", "Lookups", "Inserts", "Refreshes"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch44_1_access() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Access", "map", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_2_cache() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Cache", "map", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_3_direct() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Direct", "map", 26, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_4_connections() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Connections", "map", 10, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_5_cache_contents() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Cache Contents", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_6_web_proxy_96_7() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Web Proxy");
        assert_form(f, "Web Proxy [96,7]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_7_kids() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Kid Control");
        assert_form(f, "Kids", "map", 21, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_8_devices() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Kid Control");
        assert_form(f, "Devices", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_9_traffic_flow_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Traffic Flow");
        assert_form(f, "Traffic Flow Settings", "item", 48, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "IPFIX", "Status"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch44_10_targets() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Traffic Flow");
        assert_form(f, "Targets", "map", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_11_upnp_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "UPnP");
        assert_form(f, "UPnP Settings", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch44_12_interfaces() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "UPnP");
        assert_form(f, "Interfaces", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_13_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "SMB");
        assert_form(f, "Settings", "item", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u6", "mock");
    }

    #[test]
    fn batch44_14_shares() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "SMB");
        assert_form(f, "Shares", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_15_users() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "SMB");
        assert_form(f, "Users", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_16_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Socks");
        assert_form(f, "Settings", "item", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch44_17_access() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Socks");
        assert_form(f, "Access", "map", 16, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_18_connections() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Socks");
        assert_form(f, "Connections", "map", 11, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_19_users() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Socks");
        assert_form(f, "Users", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_20_socksify() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Socksify");
        assert_form(f, "Socksify", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_21_ip_packing() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Packing");
        assert_form(f, "IP Packing", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_22_media() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Media");
        assert_form(f, "Media", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_23_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Media");
        assert_form(f, "Settings", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s1", "mock");
    }

    #[test]
    fn batch44_24_nat_pmp_settings() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "NAT PMP");
        assert_form(f, "NAT PMP Settings", "item", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b65", "mock");
    }

    #[test]
    fn batch44_25_interfaces() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "NAT PMP");
        assert_form(f, "Interfaces", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch44_26_rules() {
        let Some(all) = batch44_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "Reverse Proxy");
        assert_form(f, "Rules", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 45: RADIUS UserMan TR069 ZeroTier OpenFlow =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch45_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "", "RADIUS")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("RADIUS".to_string(), f))); }
        { let m = descriptor_menu_group("userman5.jg", "", "User Manager")?;
          out.extend(m.forms[0..17].iter().cloned().map(|f| ("User Manager".to_string(), f))); }
        { let m = descriptor_menu_group("tr069.jg", "", "TR069")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("TR069".to_string(), f))); }
        { let m = descriptor_menu_group("zerotier.jg", "", "ZeroTier")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("ZeroTier".to_string(), f))); }
        { let m = descriptor_menu_group("oflow.jg", "", "OpenFlow")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("OpenFlow".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch45_agregat_28_form_277_field() {
        let Some(all) = batch45_forms() else { return };
        assert_eq!(all.len(), 28);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 277);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["RADIUS", "Incoming", "Routers", "Settings", "Advanced", "Database", "Generate Report", "Users", "Generate Voucher", "Add Batch Users", "User Groups", "Sessions", "Profiles", "User Profiles", "Limitations", "Profile Limitations", "Attributes", "Payment", "Reports", "TR069 Client", "ZeroTier", "Instance", "Peer", "Switches", "Flows", "Ports", "Groups", "Meters"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![25, 7, 16, 8, 8, 12, 2, 20, 2, 12, 7, 19, 6, 4, 18, 5, 6, 9, 2, 13, 13, 10, 6, 14, 9, 7, 10, 7]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![8, 4, 11, 1, 0, 3, 0, 7, 0, 0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 2, 6, 3, 0, 3, 0, 5, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 6, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch45_0_radius() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "RADIUS");
        assert_form(f, "RADIUS", "map", 25, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_1_incoming() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "RADIUS");
        assert_form(f, "Incoming", "item", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch45_2_routers() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Routers", "map", 16, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_3_settings() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Settings", "item", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch45_4_advanced() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Advanced", "item", 8, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Web", "Paypal"]);
        assert_round_trip(f);
        assert_item(f, "s1", "mock");
    }

    #[test]
    fn batch45_5_database() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Database", "item", 12, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s1", "mock");
    }

    #[test]
    fn batch45_6_generate_report() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Generate Report", "doit", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch45_7_users() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Users", "map", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_8_generate_voucher() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Generate Voucher", "doit", 2, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch45_9_add_batch_users() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Add Batch Users", "doit", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch45_10_user_groups() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "User Manager");
        assert_form(f, "User Groups", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_11_sessions() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Sessions", "map", 19, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_12_profiles() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Profiles", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_13_user_profiles() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "User Manager");
        assert_form(f, "User Profiles", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_14_limitations() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Limitations", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_15_profile_limitations() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Profile Limitations", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_16_attributes() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Attributes", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_17_payment() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Payment", "map", 9, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_18_reports() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "User Manager");
        assert_form(f, "Reports", "map", 2, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_19_tr069_client() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "TR069");
        assert_form(f, "TR069 Client", "item", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "bfe000a", "mock");
    }

    #[test]
    fn batch45_20_zerotier() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "ZeroTier");
        assert_form(f, "ZeroTier", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_21_instance() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "ZeroTier");
        assert_form(f, "Instance", "map", 10, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_22_peer() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "ZeroTier");
        assert_form(f, "Peer", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_23_switches() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "OpenFlow");
        assert_form(f, "Switches", "map", 14, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_24_flows() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "OpenFlow");
        assert_form(f, "Flows", "map", 9, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_25_ports() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "OpenFlow");
        assert_form(f, "Ports", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_26_groups() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "OpenFlow");
        assert_form(f, "Groups", "map", 10, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch45_27_meters() {
        let Some(all) = batch45_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "OpenFlow");
        assert_form(f, "Meters", "map", 7, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 46: Container App =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch46_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("container.jg", "", "Container")?;
          out.extend(m.forms[0..10].iter().cloned().map(|f| ("Container".to_string(), f))); }
        { let m = descriptor_menu_group("container.jg", "", "App")?;
          out.extend(m.forms[0..6].iter().cloned().map(|f| ("App".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch46_agregat_16_form_273_field() {
        let Some(all) = batch46_forms() else { return };
        assert_eq!(all.len(), 16);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 273);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Container", "Repull", "Save", "Config", "Mounts", "Container [146,8]", "Envs", "Container [146,7]", "Log", "Layers", "App", "Setup", "Settings", "Network", "App [159,5]", "App [159,6]"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![108, 4, 5, 13, 5, 1, 3, 1, 3, 6, 82, 4, 25, 11, 1, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![26, 0, 0, 2, 0, 0, 0, 0, 0, 0, 32, 0, 6, 5, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![11, 1, 1, 2, 1, 0, 0, 0, 0, 0, 33, 0, 4, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch46_0_container() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Container");
        assert_form(f, "Container", "map", 108, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "General", "Healthcheck", "Env Current", "JSON", "Stats"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_1_repull() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Container");
        assert_form(f, "Repull", "doit", 4, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch46_2_save() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Container");
        assert_form(f, "Save", "doit", 5, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch46_3_config() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Container");
        assert_form(f, "Config", "item", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b133", "mock");
    }

    #[test]
    fn batch46_4_mounts() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Container");
        assert_form(f, "Mounts", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_5_container_146_8() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Container");
        assert_form(f, "Container [146,8]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_6_envs() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Container");
        assert_form(f, "Envs", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_7_container_146_7() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Container");
        assert_form(f, "Container [146,7]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_8_log() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Container");
        assert_form(f, "Log", "map", 3, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_9_layers() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Container");
        assert_form(f, "Layers", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_10_app() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "App");
        assert_form(f, "App", "map", 82, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "YAML", "Cmds", "Stats"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_11_setup() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "App");
        assert_form(f, "Setup", "setup", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Choose disk to install apps to.", "Choose bridge interface that is your LAN.", "Choose IP address this device is reachable on your network with."]);
        assert_round_trip(f);
    }

    #[test]
    fn batch46_12_settings() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "App");
        assert_form(f, "Settings", "item", 25, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u81", "mock");
    }

    #[test]
    fn batch46_13_network() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "App");
        assert_form(f, "Network", "map", 11, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_14_app_159_5() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "App");
        assert_form(f, "App [159,5]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch46_15_app_159_6() {
        let Some(all) = batch46_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "App");
        assert_form(f, "App [159,6]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 47: Quick Set I CPE PTP WISP Home AP =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch47_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "", "Quick Set")?;
          out.extend(m.forms[0..9].iter().cloned().map(|f| ("Quick Set".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch47_agregat_9_form_617_field() {
        let Some(all) = batch47_forms() else { return };
        assert_eq!(all.len(), 9);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 617);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["CPE", "PTP Bridge AP", "PTP Bridge CPE", "WISP AP", "Home AP", "Home AP", "Home AP Dual", "Home AP Dual", "Home Mesh"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![77, 52, 50, 91, 76, 62, 82, 63, 64]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![31, 16, 22, 31, 28, 21, 28, 21, 23]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![14, 11, 13, 18, 18, 13, 19, 13, 15]);
        for ((_, f), dup) in all.iter().zip(vec![19, 7, 12, 18, 13, 13, 13, 13, 13]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch47_0_cpe() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "CPE", "item", 77, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Info", "Configuration", "Wireless Network", "Local Network", "Bridge", "System"]);
        assert_round_trip(f);
        assert_item(f, "r14", "mock");
    }

    #[test]
    fn batch47_1_ptp_bridge_ap() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "PTP Bridge AP", "item", 52, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Local Clients", "Configuration", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch47_2_ptp_bridge_cpe() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "PTP Bridge CPE", "item", 50, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Configuration", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch47_3_wisp_ap() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "WISP AP", "item", 91, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Local Clients", "Configuration", "Internet", "Bridge", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch47_4_home_ap() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Home AP", "item", 76, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch47_5_home_ap() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Home AP", "item", 62, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "s25c", "mock");
    }

    #[test]
    fn batch47_6_home_ap_dual() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Home AP Dual", "item", 82, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch47_7_home_ap_dual() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Home AP Dual", "item", 63, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "s25c", "mock");
    }

    #[test]
    fn batch47_8_home_mesh() {
        let Some(all) = batch47_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Home Mesh", "item", 64, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Local Clients", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "b325", "mock");
    }

    // ================= Batch 48: Quick Set II LTE W60G ethernet CAP =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch48_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "", "Quick Set")?;
          out.extend(m.forms[9..26].iter().cloned().map(|f| ("Quick Set".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch48_agregat_17_form_547_field() {
        let Some(all) = batch48_forms() else { return };
        assert_eq!(all.len(), 17);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 547);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["LTE", "LTE AP", "LTE AP", "LTE AP Dual", "LTE AP Dual", "LTE Mesh", "W60G", "Ethernet", "CAP", "CPE Connect", "PTP Connect", "Copy To ACL", "Remove From ACL", "Upgrade", "Countries", "Countries", "Quick Set [120,104]"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![51, 87, 73, 93, 74, 75, 20, 42, 15, 6, 6, 1, 1, 0, 1, 1, 1]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![23, 36, 29, 36, 29, 31, 6, 14, 6, 0, 0, 0, 0, 0, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![18, 29, 24, 30, 24, 26, 0, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![14, 21, 21, 21, 21, 21, 0, 6, 1, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch48_0_lte() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE", "item", 51, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "s384", "mock");
    }

    #[test]
    fn batch48_1_lte_ap() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE AP", "item", 87, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch48_2_lte_ap() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE AP", "item", 73, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "s25c", "mock");
    }

    #[test]
    fn batch48_3_lte_ap_dual() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE AP Dual", "item", 93, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1f6", "mock");
    }

    #[test]
    fn batch48_4_lte_ap_dual() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE AP Dual", "item", 74, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Guest Wireless Network", "Local Clients", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "s25c", "mock");
    }

    #[test]
    fn batch48_5_lte_mesh() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "LTE Mesh", "item", 75, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Local Clients", "LTE", "Status", "Internet", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "b325", "mock");
    }

    #[test]
    fn batch48_6_w60g() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "W60G", "item", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Wireless", "Configuration", "System"]);
        assert_round_trip(f);
        assert_item(f, "u258", "mock");
    }

    #[test]
    fn batch48_7_ethernet() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Ethernet", "item", 42, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Configuration", "Internet", "Bridge", "Local Network", "VPN", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1d", "mock");
    }

    #[test]
    fn batch48_8_cap() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "CAP", "item", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Bridge", "System"]);
        assert_round_trip(f);
        assert_item(f, "u1d", "mock");
    }

    #[test]
    fn batch48_9_cpe_connect() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "CPE Connect", "doit", 6, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch48_10_ptp_connect() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "PTP Connect", "doit", 6, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch48_11_copy_to_acl() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Copy To ACL", "doit", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch48_12_remove_from_acl() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Remove From ACL", "doit", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch48_13_upgrade() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Upgrade", "doit", 0, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch48_14_countries() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch48_15_countries() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Countries", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch48_16_quick_set_120_104() {
        let Some(all) = batch48_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Quick Set");
        assert_form(f, "Quick Set [120,104]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 49: System lanjutan NTP PTP GPS UPS SwOS CMR Figman device mode =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch49_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("roteros.jg", "System", "NTP Client")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("NTP Client".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "NTP Server")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("NTP Server".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "PTP")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("PTP".to_string(), f))); }
        { let m = descriptor_menu_group("gps.jg", "System", "GPS")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("GPS".to_string(), f))); }
        { let m = descriptor_menu_group("ups.jg", "System", "UPS")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("UPS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "SwOS")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("SwOS".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "CMR Client")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("CMR Client".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Figman")?;
          out.extend(m.forms[0..8].iter().cloned().map(|f| ("Figman".to_string(), f))); }
        { let m = descriptor_menu_group("roteros.jg", "System", "Device Mode")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Device Mode".to_string(), f))); }
        { let m = descriptor_menu_group("secure.jg", "System", "Keymat Provider")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Keymat Provider".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch49_agregat_30_form_317_field() {
        let Some(all) = batch49_forms() else { return };
        assert_eq!(all.len(), 30);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 317);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["NTP Client", "Servers", "Peers", "NTP Server", "Keys", "PTP", "Port", "Status", "GPS", "UPS", "USB Port", "SwOS", "Upgrade", "CMR Client", "Push Button", "Connect", "Generate ID", "Peer", "Stats", "Store", "Local", "Remote", "Accept", "Device Mode", "Update", "Device Mode [24,36]", "Keymat Provider", "Get Status", "Get Key", "Get Key With IDs"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![9, 6, 12, 9, 2, 20, 13, 6, 23, 27, 1, 11, 2, 11, 5, 9, 1, 13, 5, 3, 17, 18, 9, 24, 24, 1, 12, 13, 6, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![5, 1, 0, 0, 0, 12, 0, 0, 14, 22, 0, 0, 1, 4, 0, 2, 0, 8, 0, 0, 11, 9, 1, 0, 0, 0, 2, 0, 0, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 3, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch49_0_ntp_client() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "NTP Client");
        assert_form(f, "NTP Client", "item", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b4", "mock");
    }

    #[test]
    fn batch49_1_servers() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "NTP Client");
        assert_form(f, "Servers", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_2_peers() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "NTP Client");
        assert_form(f, "Peers", "query", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_query(f);
    }

    #[test]
    fn batch49_3_ntp_server() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "NTP Server");
        assert_form(f, "NTP Server", "item", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b6", "mock");
    }

    #[test]
    fn batch49_4_keys() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "NTP Server");
        assert_form(f, "Keys", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_5_ptp() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "PTP");
        assert_form(f, "PTP", "map", 20, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_6_port() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "PTP");
        assert_form(f, "Port", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_7_status() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "PTP");
        assert_form(f, "Status", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_8_gps() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "GPS");
        assert_form(f, "GPS", "item", 23, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u14", "mock");
    }

    #[test]
    fn batch49_9_ups() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "UPS");
        assert_form(f, "UPS", "map", 27, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Model", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_10_usb_port() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "UPS");
        assert_form(f, "USB Port", "map", 1, true, false, true, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_11_swos() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "SwOS");
        assert_form(f, "SwOS", "item", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u6", "mock");
    }

    #[test]
    fn batch49_12_upgrade() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "SwOS");
        assert_form(f, "Upgrade", "action", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch49_13_cmr_client() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "CMR Client");
        assert_form(f, "CMR Client", "item", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "s2243", "mock");
    }

    #[test]
    fn batch49_14_push_button() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "CMR Client");
        assert_form(f, "Push Button", "action", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch49_15_connect() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "Figman");
        assert_form(f, "Connect", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_16_generate_id() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "Figman");
        assert_form(f, "Generate ID", "item", 1, true, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "r1108", "mock");
    }

    #[test]
    fn batch49_17_peer() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "Figman");
        assert_form(f, "Peer", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_18_stats() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "Figman");
        assert_form(f, "Stats", "action", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch49_19_store() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "Figman");
        assert_form(f, "Store", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_20_local() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "Figman");
        assert_form(f, "Local", "map", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_21_remote() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "Figman");
        assert_form(f, "Remote", "map", 18, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_22_accept() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Figman");
        assert_form(f, "Accept", "map", 9, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_23_device_mode() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Device Mode");
        assert_form(f, "Device Mode", "item", 24, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "ua", "mock");
    }

    #[test]
    fn batch49_24_update() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Device Mode");
        assert_form(f, "Update", "action", 24, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch49_25_device_mode_24_36() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "Device Mode");
        assert_form(f, "Device Mode [24,36]", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_26_keymat_provider() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "Keymat Provider");
        assert_form(f, "Keymat Provider", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch49_27_get_status() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "Keymat Provider");
        assert_form(f, "Get Status", "action", 13, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_action(f);
    }

    #[test]
    fn batch49_28_get_key() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "Keymat Provider");
        assert_form(f, "Get Key", "doit", 6, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch49_29_get_key_with_ids() {
        let Some(all) = batch49_forms() else { return };
        let (menu, f) = &all[29];
        assert_eq!(menu, "Keymat Provider");
        assert_form(f, "Get Key With IDs", "doit", 5, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    // ================= Batch 50: IoT Bluetooth MQTT Modbus LoRa Wiliot GPIO =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch50_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("iot.jg", "IoT", "Bluetooth")?;
          out.extend(m.forms[0..7].iter().cloned().map(|f| ("Bluetooth".to_string(), f))); }
        { let m = descriptor_menu_group("iot.jg", "IoT", "MQTT")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("MQTT".to_string(), f))); }
        { let m = descriptor_menu_group("iot.jg", "IoT", "Modbus")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Modbus".to_string(), f))); }
        { let m = descriptor_menu_group("iot.jg", "IoT", "LoRa")?;
          out.extend(m.forms[0..9].iter().cloned().map(|f| ("LoRa".to_string(), f))); }
        { let m = descriptor_menu_group("iot.jg", "IoT", "Wiliot")?;
          out.extend(m.forms[0..5].iter().cloned().map(|f| ("Wiliot".to_string(), f))); }
        { let m = descriptor_menu_group("iot.jg", "IoT", "GPIO")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("GPIO".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch50_agregat_29_form_251_field() {
        let Some(all) = batch50_forms() else { return };
        assert_eq!(all.len(), 29);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 251);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Devices", "Peripheral Devices", "Advertisers", "AD structures", "Scanners", "Advertising reports", "Whitelist", "Brokers", "Publish", "Subscriptions", "Subscription data", "Modbus", "Security rules", "Devices", "Channels", "Radios", "Traffic", "Traffic Options", "LoRa", "Servers", "JoinEUI", "NetID", "Wiliot", "Bluetooth traffic", "MQTT traffic", "Options", "Servers", "Analog Pins", "Digital Pins"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![13, 28, 7, 3, 7, 10, 3, 17, 5, 4, 4, 4, 2, 29, 9, 6, 37, 2, 1, 12, 6, 6, 12, 5, 3, 3, 5, 3, 5]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![9, 26, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 12, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 2, 2]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch50_0_devices() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Devices", "map", 13, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Stats"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_1_peripheral_devices() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Peripheral Devices", "map", 28, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Mikrotik beacon", "IBeacon beacon", "Eddystone-uid beacon", "Eddystone-tlm beacon"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_2_advertisers() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Advertisers", "map", 7, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_3_ad_structures() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "AD structures", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_4_scanners() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Scanners", "map", 7, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_5_advertising_reports() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Advertising reports", "map", 10, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_6_whitelist() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Bluetooth");
        assert_form(f, "Whitelist", "map", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_7_brokers() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "MQTT");
        assert_form(f, "Brokers", "map", 17, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum", "Will message"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_8_publish() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "MQTT");
        assert_form(f, "Publish", "doit", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_doit(f);
    }

    #[test]
    fn batch50_9_subscriptions() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "MQTT");
        assert_form(f, "Subscriptions", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_10_subscription_data() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "MQTT");
        assert_form(f, "Subscription data", "map", 4, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_11_modbus() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Modbus");
        assert_form(f, "Modbus", "item", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch50_12_security_rules() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Modbus");
        assert_form(f, "Security rules", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_13_devices() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Devices", "map", 29, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Stats"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_14_channels() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Channels", "map", 9, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_15_radios() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Radios", "map", 6, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_16_traffic() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[16];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Traffic", "map", 37, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Meta"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_17_traffic_options() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[17];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Traffic Options", "item", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b191", "mock");
    }

    #[test]
    fn batch50_18_lora() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[18];
        assert_eq!(menu, "LoRa");
        assert_form(f, "LoRa", "map", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_19_servers() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[19];
        assert_eq!(menu, "LoRa");
        assert_form(f, "Servers", "map", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_20_joineui() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[20];
        assert_eq!(menu, "LoRa");
        assert_form(f, "JoinEUI", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_21_netid() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[21];
        assert_eq!(menu, "LoRa");
        assert_form(f, "NetID", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_22_wiliot() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[22];
        assert_eq!(menu, "Wiliot");
        assert_form(f, "Wiliot", "item", 12, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_item(f, "s4", "mock");
    }

    #[test]
    fn batch50_23_bluetooth_traffic() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[23];
        assert_eq!(menu, "Wiliot");
        assert_form(f, "Bluetooth traffic", "map", 5, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_24_mqtt_traffic() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[24];
        assert_eq!(menu, "Wiliot");
        assert_form(f, "MQTT traffic", "map", 3, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_25_options() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[25];
        assert_eq!(menu, "Wiliot");
        assert_form(f, "Options", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "u1", "mock");
    }

    #[test]
    fn batch50_26_servers() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[26];
        assert_eq!(menu, "Wiliot");
        assert_form(f, "Servers", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_27_analog_pins() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[27];
        assert_eq!(menu, "GPIO");
        assert_form(f, "Analog Pins", "map", 3, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch50_28_digital_pins() {
        let Some(all) = batch50_forms() else { return };
        let (menu, f) = &all[28];
        assert_eq!(menu, "GPIO");
        assert_form(f, "Digital Pins", "map", 5, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 51: Dude I settings profiles probes tools mibs notifications =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch51_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("dude.jg", "Dude", "Settings")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Settings".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "SNMP Profiles")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("SNMP Profiles".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Syslog Rules")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Syslog Rules".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Probes")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Probes".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Tools")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Tools".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Mibs")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Mibs".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Files")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Files".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Versions")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Versions".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Notifications")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Notifications".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Links")?;
          out.extend(m.forms[0..2].iter().cloned().map(|f| ("Links".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Networks")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Networks".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Functions")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Functions".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch51_agregat_14_form_149_field() {
        let Some(all) = batch51_forms() else { return };
        assert_eq!(all.len(), 14);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 149);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Dude Settings", "SNMP Profile", "Syslog Rule", "Probe", "Tool", "Mib Node", "Mib Module", "File", "Version", "Notification", "Link", "Link Type", "Network", "Function"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![3, 11, 8, 54, 6, 16, 3, 9, 1, 22, 4, 5, 3, 4]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 0, 0, 0, 1, 16, 2, 0, 0, 0, 0, 0, 1, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 22, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch51_0_dude_settings() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Settings");
        assert_form(f, "Dude Settings", "item", 3, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_item(f, "b1", "mock");
    }

    #[test]
    fn batch51_1_snmp_profile() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "SNMP Profiles");
        assert_form(f, "SNMP Profile", "map", 11, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_2_syslog_rule() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Syslog Rules");
        assert_form(f, "Syslog Rule", "map", 8, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_3_probe() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Probes");
        assert_form(f, "Probe", "map", 54, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_4_tool() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Tools");
        assert_form(f, "Tool", "map", 6, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_5_mib_node() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Mibs");
        assert_form(f, "Mib Node", "map", 16, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Advanced"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_6_mib_module() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Mibs");
        assert_form(f, "Mib Module", "map", 3, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_7_file() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Files");
        assert_form(f, "File", "map", 9, false, true, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_8_version() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Versions");
        assert_form(f, "Version", "map", 1, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_9_notification() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Notifications");
        assert_form(f, "Notification", "map", 22, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_10_link() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Links");
        assert_form(f, "Link", "map", 4, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_11_link_type() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Links");
        assert_form(f, "Link Type", "map", 5, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_12_network() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "Networks");
        assert_form(f, "Network", "map", 3, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch51_13_function() {
        let Some(all) = batch51_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "Functions");
        assert_form(f, "Function", "map", 4, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 52: Dude II network maps charts devices services server config =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch52_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("dude.jg", "Dude", "Network Maps")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Network Maps".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Charts")?;
          out.extend(m.forms[0..3].iter().cloned().map(|f| ("Charts".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Devices")?;
          out.extend(m.forms[0..4].iter().cloned().map(|f| ("Devices".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Services")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Services".to_string(), f))); }
        { let m = descriptor_menu_group("dude.jg", "Dude", "Server Config")?;
          out.extend(m.forms[0..1].iter().cloned().map(|f| ("Server Config".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch52_agregat_12_form_265_field() {
        let Some(all) = batch52_forms() else { return };
        assert_eq!(all.len(), 12);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 265);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Network Map", "Network Map Elements", "Discoveries", "Chart", "Chart Line", "Data Source", "Device", "Device Type", "Device Group", "Mac Mapping", "Service", "Server Configuration"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![63, 45, 15, 1, 7, 13, 32, 7, 2, 4, 15, 61]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![1, 4, 0, 0, 0, 2, 8, 0, 0, 0, 5, 0]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch52_0_network_map() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "Network Maps");
        assert_form(f, "Network Map", "map", 63, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Polling", "Appearance"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_1_network_map_elements() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "Network Maps");
        assert_form(f, "Network Map Elements", "map", 45, false, true, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Appearance"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_2_discoveries() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "Network Maps");
        assert_form(f, "Discoveries", "map", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Advanced"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_3_chart() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "Charts");
        assert_form(f, "Chart", "map", 1, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_4_chart_line() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "Charts");
        assert_form(f, "Chart Line", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_5_data_source() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "Charts");
        assert_form(f, "Data Source", "map", 13, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_6_device() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "Devices");
        assert_form(f, "Device", "map", 32, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Polling", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_7_device_type() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "Devices");
        assert_form(f, "Device Type", "map", 7, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_8_device_group() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "Devices");
        assert_form(f, "Device Group", "map", 2, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_9_mac_mapping() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "Devices");
        assert_form(f, "Mac Mapping", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_10_service() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "Services");
        assert_form(f, "Service", "map", 15, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Status"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch52_11_server_configuration() {
        let Some(all) = batch52_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "Server Config");
        assert_form(f, "Server Configuration", "item", 61, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Polling", "Syslog", "Map", "Chart", "Discover", "RouterOS", "Misc"]);
        assert_round_trip(f);
        assert_item(f, "u100fa9", "mock");
    }

    // ================= Batch 53: Dude III RouterOS Info =================
    // Fixture descriptor nyata 7.25.2 + engine mock lokal.
    // Belum router nyata: tidak ada login/nilai perangkat.
    fn batch53_forms() -> Option<Vec<(String, Form)>> {
        let mut out = Vec::new();
        { let m = descriptor_menu_group("dude.jg", "Dude", "RouterOS Info")?;
          out.extend(m.forms[0..16].iter().cloned().map(|f| ("RouterOS Info".to_string(), f))); }
        Some(out)
    }

    #[test]
    fn batch53_agregat_16_form_272_field() {
        let Some(all) = batch53_forms() else { return };
        assert_eq!(all.len(), 16);
        assert_eq!(all.iter().map(|(_, f)| f.fields.len()).sum::<usize>(), 272);
        let titles: Vec<&str> = all.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(titles, vec!["Resources", "Routerboard", "Health", "Interfaces", "Addresses", "ARPs", "Neighbors", "Queue Type", "Simple Queues", "Routes", "Wireless Registrations", "IP Pools", "DHCP Servers", "DHCP Options", "DHCP Option Sets", "DHCP Leases"]);
        let counts: Vec<usize> = all.iter().map(|(_, f)| f.fields.len()).collect();
        assert_eq!(counts, vec![17, 8, 21, 2, 4, 6, 15, 1, 64, 47, 56, 1, 1, 1, 1, 27]);
        let ro: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.read_only).count()).collect();
        assert_eq!(ro, vec![0, 0, 18, 0, 0, 0, 0, 0, 24, 6, 29, 0, 0, 0, 0, 9]);
        let np: Vec<usize> = all.iter().map(|(_, f)| f.fields.iter().filter(|x| x.nonpublic).count()).collect();
        assert_eq!(np, vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        for ((_, f), dup) in all.iter().zip(vec![0, 0, 0, 0, 0, 1, 0, 0, 1, 6, 1, 0, 0, 0, 0, 1]) {
            let uniq: std::collections::BTreeSet<&str> = f.fields.iter().map(|x| x.id.as_str()).collect();
            assert_eq!(uniq.len() + dup, f.fields.len(), "{} id unik", f.title);
            assert_eq!(defaults_map(&f.fields).len(), uniq.len(), "{}", f.title);
            assert_round_trip(f);
        }
    }

    #[test]
    fn batch53_0_resources() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[0];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Resources", "map", 17, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_1_routerboard() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[1];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Routerboard", "map", 8, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_2_health() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[2];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Health", "map", 21, false, false, false, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_3_interfaces() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[3];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Interfaces", "map", 2, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_4_addresses() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[4];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Addresses", "map", 4, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_5_arps() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[5];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "ARPs", "map", 6, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_6_neighbors() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[6];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Neighbors", "map", 15, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_7_queue_type() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[7];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Queue Type", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_8_simple_queues() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[8];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Simple Queues", "map", 64, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Advanced", "Statistics", "Traffic", "Total", "Total Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_9_routes() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[9];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Routes", "map", 47, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Attributes"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_10_wireless_registrations() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[10];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "Wireless Registrations", "map", 56, false, false, true, true);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "802.1x", "Signal", "Nstreme", "NV2", "Statistics"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_11_ip_pools() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[11];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "IP Pools", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_12_dhcp_servers() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[12];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "DHCP Servers", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_13_dhcp_options() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[13];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "DHCP Options", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_14_dhcp_option_sets() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[14];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "DHCP Option Sets", "map", 1, true, false, false, false);
        assert_eq!(f.nonpublic, true, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["Umum"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    #[test]
    fn batch53_15_dhcp_leases() {
        let Some(all) = batch53_forms() else { return };
        let (menu, f) = &all[15];
        assert_eq!(menu, "RouterOS Info");
        assert_form(f, "DHCP Leases", "map", 27, false, false, true, false);
        assert_eq!(f.nonpublic, false, "{} nonpublic", f.title);
        assert_eq!(tabs(f), vec!["General", "Active"]);
        assert_round_trip(f);
        assert_map_crud(f);
    }

    // ================= Batch 54: Files transfer (offline) =================
    #[test]
    fn batch54_transfer_chunk_cancel_hash() {
        let data: Vec<u8> = (0..10_000u32).map(|i| (i % 251) as u8).collect();
        let hash = engine::sha256_hex(&data);
        let mut t = engine::TransferEngine::default();
        t.start("backup.backup", data.len(), &hash);
        for chunk in data.chunks(1024) {
            assert!(t.push_chunk(chunk));
        }
        assert_eq!(t.progress_pct(), 100);
        assert_eq!(t.take_result().unwrap(), data);
        // Batal di tengah: hasil tidak tersedia, tujuan utuh.
        let mut t = engine::TransferEngine::default();
        t.start("supout.rif", data.len(), &hash);
        assert!(t.push_chunk(&data[..500]));
        assert!(t.progress_pct() < 100);
        t.cancel();
        assert_eq!(t.state, engine::TransferState::Cancelled);
        assert!(t.take_result().is_none());
        // Hash salah: gagal, bukan Done palsu.
        let mut t = engine::TransferEngine::default();
        t.start("rusak.bin", 4, &hash);
        assert!(!t.push_chunk(b"xxxx"));
        assert!(matches!(t.state, engine::TransferState::Failed(_)));
        assert!(t.take_result().is_none());
    }

    // ================= Batch 55: grafik live + Torch (offline) =================
    #[test]
    fn batch55_graph_retention_downsample_pause() {
        let mut g = engine::GraphSeries::new(60);
        for t in 0..=120u64 {
            g.push(t, t as f64, (120 - t) as f64);
        }
        // Retensi 60 detik: titik lama dibuang.
        assert_eq!(g.points.first().unwrap().0, 60);
        assert_eq!(g.points.len(), 61);
        assert_eq!(g.peak(), (120.0, 60.0));
        let ds = g.downsample(10);
        assert!(ds.len() < g.points.len());
        assert_eq!(ds.first().unwrap().0, 60);
        g.paused = true;
        let before = g.points.len();
        g.push(999, 1.0, 1.0);
        assert_eq!(g.points.len(), before, "pause Torch tidak menambah titik");
    }

    // ================= Batch 56: RoMON connect-through (offline) =================
    #[test]
    fn batch56_romon_topology_path() {
        let mut topo = engine::RomonTopology::default();
        for (id, mac) in [("A", "AA"), ("B", "BB"), ("C", "CC"), ("D", "DD")] {
            topo.add_node(engine::RomonNode {
                identity: id.into(),
                mac: mac.into(),
                version: "7.25.2".into(),
            });
        }
        topo.add_node(engine::RomonNode {
            identity: "A2".into(),
            mac: "AA".into(),
            version: "7.25.2".into(),
        });
        assert_eq!(topo.nodes.len(), 4, "MAC sama tidak dobel");
        topo.add_link("AA", "BB");
        topo.add_link("BB", "CC");
        topo.add_link("AA", "DD");
        topo.add_link("DD", "CC");
        let path = topo.path("AA", "CC").unwrap();
        assert_eq!(path.len(), 3);
        assert_eq!(path.first().unwrap(), "AA");
        assert_eq!(path.last().unwrap(), "CC");
        assert!(topo.path("AA", "ZZ").is_none());
    }

    // ================= Batch 57: terminal + lintas versi =================
    #[test]
    fn batch57_terminal_multi_sesi() {
        let mut a = engine::TerminalEngine::default();
        let mut b = engine::TerminalEngine::default();
        a.open();
        b.open();
        a.input("version");
        assert!(a.lines.iter().any(|l| l.contains("mock terminal")));
        assert!(!b.lines.iter().any(|l| l.contains("> version")), "sesi terpisah");
        a.input("quit");
        assert!(!a.open && b.open);
    }

    #[test]
    fn batch57_regresi_descriptor_lintas_versi() {
        // Menu/form mengikuti descriptor versi router, bukan
        // hardcode 7.25.2: hitungan inventaris per versi persis.
        for (version, menus, forms, fields) in [
            ("7.25.2", 187, 838, 13256),
            ("7.19.6", 144, 592, 9583),
            ("6.49.23", 116, 541, 7526),
        ] {
            let dir = ["inventaris/jg", "../inventaris/jg"]
                .iter()
                .map(|d| std::path::PathBuf::from(d).join(version))
                .find(|p| p.is_dir());
            let Some(dir) = dir else { return };
            let mut total = desc::DescCounts::default();
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                if e.path().extension().map(|x| x == "jg").unwrap_or(false) {
                    let text = std::fs::read_to_string(e.path()).unwrap();
                    let root = parse_jg(&text).unwrap();
                    total.add(desc::count_descriptor(&root));
                    // Render model semua menu versi ini tidak panic.
                    let mut w = Vec::new();
                    let ms = menus_from_descriptor(&root, &DeviceCaps::default(), &mut w);
                    for m in &ms {
                        for f in &m.forms {
                            let _ = defaults_map(&f.fields);
                        }
                    }
                }
            }
            assert_eq!(
                (total.menus, total.forms, total.fields),
                (menus, forms, fields),
                "versi {version}"
            );
        }
    }

    // ================= Batch 58: sapu paritas (offline) =================
    // Checklist inventaris: hitungan mentah 187/838/13.256 persis,
    // dan setiap form yang tampil pada caps default diuji
    // round-trip semua field + engine sesuai tipe form-nya.
    // Belum QC berdampingan router nyata (menunggu login).
    #[test]
    fn batch58_sapu_semua_form_descriptor() {
        let dir = ["inventaris/jg/7.25.2", "../inventaris/jg/7.25.2"]
            .iter().map(std::path::PathBuf::from).find(|p| p.is_dir());
        let Some(dir) = dir else { return };
        let mut total = desc::DescCounts::default();
        let mut visible_forms = 0usize;
        let mut visible_fields = 0usize;
        let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map(|x| x == "jg").unwrap_or(false))
            .collect();
        files.sort();
        assert_eq!(files.len(), 20);
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let root = parse_jg(&text).unwrap();
            total.add(desc::count_descriptor(&root));
            let mut w = Vec::new();
            let menus = menus_from_descriptor(&root, &DeviceCaps::default(), &mut w);
            for menu in &menus {
                for f in &menu.forms {
                    visible_forms += 1;
                    visible_fields += f.fields.len();
                    assert_round_trip(f);
                    match f.ty.as_str() {
                        "map" => assert_map_crud(f),
                        "doit" => assert_doit(f),
                        "action" => assert_action(f),
                        "query" => assert_query(f),
                        "item" => {
                            if let Some(first) = f.fields.first() {
                                assert_item(f, &first.id.clone(), "mock");
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        assert_eq!((total.menus, total.forms, total.fields), (187, 838, 13256));
        // Form varian pred (Files duplikat dll) hanya satu set
        // tampil per capability: terlihat < mentah, wajar.
        assert!(visible_forms < 838 && visible_forms > 700, "{visible_forms}");
        assert!(visible_fields < 13256 && visible_fields > 11000, "{visible_fields}");
        println!("batch58 visible {visible_forms} form {visible_fields} field");
    }

    // ================= Batch 59: stabilisasi soak (offline) =================
    #[test]
    fn batch59_soak_list_besar_grafik_transfer() {
        // List besar ala Connections/Registration/Hosts.
        let mut defaults = std::collections::BTreeMap::new();
        defaults.insert("s1".to_string(), "mock".to_string());
        let mut store = engine::MapStore::seeded(&defaults, 5000);
        assert_eq!(store.rows.len(), 5000);
        let first = store.rows[0].id;
        assert!(store.move_down(first));
        assert!(store.set_disabled(first, true));
        assert!(store.undo());
        // Grafik 24 jam 1 detik: retensi + downsample tetap ringan.
        let mut g = engine::GraphSeries::new(86_400);
        for t in 0..86_400u64 {
            g.push(t, (t % 1000) as f64, (t % 500) as f64);
        }
        assert_eq!(g.points.len(), 86_400);
        assert_eq!(g.downsample(60).len(), 1440);
        // Transfer 5 MB chunked + hash.
        let data = vec![0xA5u8; 5_000_000];
        let hash = engine::sha256_hex(&data);
        let mut t = engine::TransferEngine::default();
        t.start("besar.bin", data.len(), &hash);
        for chunk in data.chunks(65_536) {
            assert!(t.push_chunk(chunk));
        }
        assert_eq!(t.take_result().unwrap().len(), data.len());
    }
}
