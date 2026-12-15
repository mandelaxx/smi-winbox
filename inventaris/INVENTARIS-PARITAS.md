# Inventaris Paritas SMI WinBox — dari descriptor .jg nyata

[TEROBSERVASI] Dihasilkan `ekstrak_inventaris.py` (parser tokenizer + recursive descent, tanpa eval/exec) dari file .jg apa adanya di `jg/<versi>/`. File .jg hanya dibaca.

**Definisi hitungan:** menu = elemen dict tingkat atas array .jg; form = dict langsung di `c[]` menu; field = node turunan form (kontainer c/panes/request/views/status/model/graphs) yang punya `id` DAN `type` — node ber-id tanpa type adalah referensi (values.filters/params, link, bools), tidak dihitung field; node struktural tab/separator/group/status tanpa id tercatat sebagai c-node. Jumlah field = kemunculan node field (views dapat mengulang field sama; hitungan unik per form ada di JSON). Tipe node unik = semua nilai `type` di seluruh pohon; tipe field unik = `type` node field. Group kosong ditampilkan sebagai `(top-level, tanpa group)`.

## Ringkasan per versi

| Versi | File (ok/error) | Menu | Group | Form | Field (id+type) | Field bernama | C-node di form | Tipe node unik | Tipe field unik | Tipe form unik |
|---|---|---|---|---|---|---|---|---|---|---|
| 7.25.2 | 20 (20/0) | 187 | 11 | 838 | 13256 | 9944 | 20226 | 141 | 75 | 8 |
| 7.19.6 | 9 (9/0) | 144 | 8 | 592 | 9583 | 7200 | 14825 | 126 | 65 | 8 |
| 6.49.23 | 9 (9/0) | 116 | 8 | 541 | 7526 | 5837 | 11298 | 130 | 68 | 8 |

- 7.25.2: node ber-id 13845 = field ber-id+type 13256 + referensi ber-id tanpa type 589; field di luar form 0; field per kontainer {'c': 12124, 'graphs.model': 4, 'model': 35, 'panes': 649, 'panes.panes': 53, 'request': 297, 'request.panes': 2, 'status': 14, 'views': 64, 'views.graphs.model': 14}; unik per form (jumlah) 12900; node form-like bersarang di bawah form 0; menu duplikat (group>name sama, varian pred syscap): {'Switch > Ports': 2, 'Switch > QoS': 2, 'Switch > Settings': 2, 'Switch > VLAN': 2}.
- 7.19.6: node ber-id 9995 = field ber-id+type 9583 + referensi ber-id tanpa type 412; field di luar form 0; field per kontainer {'c': 8914, 'graphs.model': 4, 'model': 35, 'panes': 353, 'request': 185, 'status': 14, 'views': 64, 'views.graphs.model': 14}; unik per form (jumlah) 9367; node form-like bersarang di bawah form 0; menu duplikat (group>name sama, varian pred syscap): {'Switch > Ports': 2, 'Switch > QoS': 2, 'Switch > Settings': 2, 'Switch > VLAN': 2}.
- 6.49.23: node ber-id 7890 = field ber-id+type 7526 + referensi ber-id tanpa type 364; field di luar form 0; field per kontainer {'c': 7007, 'graphs.model': 10, 'model': 30, 'panes': 259, 'panes.panes': 6, 'request': 157, 'status': 13, 'views': 35, 'views.graphs.model': 9}; unik per form (jumlah) 7394; node form-like bersarang di bawah form 0; menu duplikat (group>name sama, varian pred syscap): tidak ada.

## Status parse per file

### 7.25.2

| File | Byte | Status | Item tingkat atas | Menu | Key duplikat |
|---|---|---|---|---|---|
| advtool.jg | 10951 | ok | 6 | 6 | 0 |
| container.jg | 31211 | ok | 2 | 2 | 0 |
| dhcp.jg | 27778 | ok | 6 | 6 | 0 |
| dude.jg | 67553 | ok | 18 | 18 | 0 |
| gps.jg | 1825 | ok | 1 | 1 | 0 |
| hotspot.jg | 20296 | ok | 1 | 1 | 0 |
| iot.jg | 29930 | ok | 6 | 6 | 0 |
| ipv6.jg | 70629 | ok | 9 | 9 | 0 |
| netinstaller.jg | 4958 | ok | 1 | 1 | 0 |
| oflow.jg | 3950 | ok | 1 | 1 | 0 |
| ppp.jg | 40102 | ok | 1 | 1 | 0 |
| roteros.jg | 953692 | ok | 125 | 125 | 0 |
| secure.jg | 22794 | ok | 3 | 3 | 0 |
| storage.jg | 2 | ok | 0 | 0 | 0 |
| tr069.jg | 1128 | ok | 1 | 1 | 0 |
| ups.jg | 2326 | ok | 1 | 1 | 0 |
| userman5.jg | 17017 | ok | 1 | 1 | 0 |
| wave2.jg | 84903 | ok | 1 | 1 | 0 |
| wlan6.jg | 124258 | ok | 2 | 2 | 0 |
| zerotier.jg | 2166 | ok | 1 | 1 | 0 |

### 7.19.6

| File | Byte | Status | Item tingkat atas | Menu | Key duplikat |
|---|---|---|---|---|---|
| advtool.jg | 10629 | ok | 6 | 6 | 0 |
| dhcp.jg | 25055 | ok | 6 | 6 | 0 |
| hotspot.jg | 19549 | ok | 1 | 1 | 0 |
| ipv6.jg | 68554 | ok | 9 | 9 | 0 |
| ppp.jg | 38065 | ok | 1 | 1 | 0 |
| roteros.jg | 934818 | ok | 117 | 117 | 0 |
| secure.jg | 18440 | ok | 2 | 2 | 0 |
| wave2.jg | 66195 | ok | 1 | 1 | 0 |
| zerotier.jg | 2219 | ok | 1 | 1 | 0 |

### 6.49.23

| File | Byte | Status | Item tingkat atas | Menu | Key duplikat |
|---|---|---|---|---|---|
| advtool.jg | 5038 | ok | 6 | 6 | 0 |
| dhcp.jg | 19104 | ok | 6 | 6 | 0 |
| hotspot.jg | 19417 | ok | 1 | 1 | 0 |
| mpls.jg | 19226 | ok | 3 | 3 | 0 |
| ppp.jg | 29115 | ok | 1 | 1 | 0 |
| roteros.jg | 578675 | ok | 86 | 86 | 0 |
| roting4.jg | 54408 | ok | 9 | 9 | 0 |
| secure.jg | 17804 | ok | 2 | 2 | 0 |
| wlan6.jg | 121902 | ok | 2 | 2 | 0 |

## Tipe unik — 7.25.2

**Tipe form (8):** `action`×36, `alias`×1, `doit`×49, `item`×125, `map`×587, `query`×36, `setup`×3, `termopen`×1

**Tipe field (ber-id) (75):** `addr`×129, `age`×51, `as`×10, `bigbitrate`×43, `bigbytes`×136, `bigdecimal`×99, `bigfixedpoint`×9, `biginterval`×1, `bignumber`×30, `bignumberrange`×1, `bigunit`×73, `bitrate`×22, `bool`×1280, `buttonsep`×2, `bytes`×141, `clockdate`×2, `clocktime`×9, `dateandtime`×63, `decimal`×88, `enm`×2040, `fixedpoint`×162, `flag`×342, `gridmultinumber`×1, `group`×97, `hyperlink`×2, `integer`×172, `integerrange`×3, `interval`×387, `ip6addr`×99, `ipaddr`×318, `ipaddrandport`×2, `kbytes`×13, `macaddr`×248, `macnetwork`×6, `message`×2, `multi`×208, `multibignumber`×255, `multibits`×18, `multiip6addr`×4, `multiipaddr`×20, `multilinestring`×28, `multimacnetwork`×2, `multinetwork`×8, `multinetwork6`×2, `multinumber`×303, `multinumberrange`×31, `multiraw`×10, `multistring`×95, `multitristate`×10, `multitristatearray`×1, `netmask`×9, `network`×85, `network6`×62, `not`×492, `numbar`×66, `number`×2146, `numberrange`×101, `numberrangelist`×33, `numbertable`×3, `numflag`×12, `object`×3, `opt`×747, `packet`×1, `password`×16, `raw`×52, `script`×39, `secret`×169, `set`×206, `string`×1859, `stringarray`×4, `tags`×2, `timezone`×3, `toggle`×3, `unit`×53, `version`×12

**Tipe node (semua) (141):** `about`×103, `action`×36, `active`×18, `addon`×26, `addr`×155, `age`×51, `alias`×26, `arch`×27, `as`×10, `autoset`×10, `bigbitchangerate`×17, `bigbitrate`×64, `bigbytes`×195, `bigchangerate`×9, `bigdecimal`×99, `bigfixedpoint`×9, `biginterval`×1, `bignumber`×221, `bignumberrange`×1, `bigunit`×73, `bitmap`×463, `bitrate`×22, `board`×106, `bool`×1761, `buttonsep`×16, `bytes`×141, `changerate`×8, `clockdate`×2, `clocktime`×10, `columnalias`×17, `comment`×213, `community`×1, `concat`×57, `cond`×972, `contextmenu`×317, `dateandtime`×65, `decimal`×96, `deck`×71, `defenum`×144, `doit`×293, `dynamic`×1440, `enable`×224, `enm`×2216, `enmbools`×2, `enumfilter`×40, `file`×2, `filter`×26, `fixedpoint`×176, `flag`×349, `graph`×91, `graphbox`×42, `gridcell`×36, `gridmultinumber`×1, `group`×152, `hyperlink`×2, `integer`×223, `integerrange`×3, `interval`×418, `invalid`×102, `ip6addr`×103, `ipaddr`×338, `ipaddrandport`×2, `item`×125, `kbytes`×13, `label`×57, `lookup`×6, `macaddr`×255, `macnetwork`×8, `map`×587, `message`×7, `multi`×208, `multibignumber`×255, `multibits`×18, `multiip6addr`×4, `multiipaddr`×20, `multilinestring`×33, `multimacnetwork`×2, `multinetwork`×8, `multinetwork6`×2, `multinumber`×304, `multinumberrange`×31, `multiraw`×10, `multistring`×95, `multitristate`×10, `multitristatearray`×1, `multituple`×26, `netmask`×9, `network`×93, `network6`×64, `networkmap`×1, `not`×1116, `numarrayany`×29, `numbar`×66, `number`×3069, `numberrange`×117, `numberrangelist`×33, `numbertable`×3, `numflag`×12, `object`×22, `objtype`×2, `offsetenum`×5, `opt`×1840, `or`×87, `packet`×1, `pair`×114, `password`×16, `prefix`×2, `preset`×37, `query`×36, `queryenum`×9, `quickset`×31, `raw`×56, `remapenum`×2, `script`×41, `secret`×171, `separator`×1064, `set`×206, `setup`×3, `slot`×730, `slotenum`×2, `static`×1722, `status`×9, `statusbar`×44, `string`×2027, `stringarray`×4, `supportmsgid`×88, `syscap`×107, `tab`×643, `table`×14, `tag`×2, `tags`×2, `termopen`×1, `timezone`×3, `toggle`×3, `toolbar`×121, `tristate`×11, `tuple`×636, `union`×183, `unit`×55, `version`×12, `winbox`×1

## Tipe unik — 7.19.6

**Tipe form (8):** `action`×27, `alias`×1, `doit`×35, `item`×98, `map`×404, `query`×24, `setup`×2, `termopen`×1

**Tipe field (ber-id) (65):** `addr`×106, `age`×42, `as`×10, `bigbitrate`×39, `bigbytes`×75, `bigdecimal`×81, `bignumber`×40, `bigunit`×58, `bitrate`×16, `bool`×932, `bytes`×106, `clockdate`×2, `clocktime`×1, `dateandtime`×43, `decimal`×64, `enm`×1429, `fixedpoint`×109, `flag`×269, `group`×83, `hyperlink`×2, `integer`×73, `interval`×248, `ip6addr`×87, `ipaddr`×285, `ipaddrandport`×6, `kbytes`×7, `macaddr`×187, `macnetwork`×3, `multi`×133, `multibignumber`×142, `multibits`×18, `multiip6addr`×3, `multiipaddr`×16, `multilinestring`×14, `multimacnetwork`×2, `multinetwork`×6, `multinetwork6`×2, `multinumber`×221, `multinumberrange`×30, `multiraw`×6, `multistring`×51, `multitristate`×10, `multitristatearray`×1, `netmask`×9, `network`×75, `network6`×52, `not`×436, `numbar`×64, `number`×1564, `numberrange`×84, `numberrangelist`×32, `numflag`×9, `opt`×636, `packet`×1, `password`×14, `raw`×13, `script`×21, `secret`×133, `set`×123, `string`×1215, `stringarray`×4, `timezone`×3, `toggle`×1, `unit`×33, `version`×3

**Tipe node (semua) (126):** `about`×75, `action`×27, `active`×18, `addon`×22, `addr`×125, `age`×42, `alias`×26, `arch`×16, `as`×10, `autoset`×7, `bigbitchangerate`×14, `bigbitrate`×58, `bigbytes`×75, `bigchangerate`×8, `bigdecimal`×81, `bignumber`×179, `bigunit`×58, `bitmap`×368, `bitrate`×16, `board`×1999, `bool`×1330, `buttonsep`×11, `bytes`×106, `changerate`×6, `clockdate`×2, `clocktime`×2, `columnalias`×15, `comment`×162, `concat`×55, `cond`×693, `contextmenu`×245, `dateandtime`×45, `daughterboard`×12, `decimal`×72, `deck`×38, `defenum`×89, `doit`×226, `dynamic`×1010, `enable`×181, `enm`×1543, `enumfilter`×31, `file`×1, `filter`×22, `fixedpoint`×114, `flag`×269, `graph`×78, `graphbox`×31, `gridcell`×36, `group`×111, `hyperlink`×2, `integer`×121, `interval`×277, `invalid`×85, `ip6addr`×90, `ipaddr`×301, `ipaddrandport`×6, `item`×98, `kbytes`×7, `label`×23, `lookup`×5, `macaddr`×193, `macnetwork`×5, `map`×404, `multi`×133, `multibignumber`×142, `multibits`×18, `multiip6addr`×3, `multiipaddr`×16, `multilinestring`×14, `multimacnetwork`×2, `multinetwork`×6, `multinetwork6`×2, `multinumber`×221, `multinumberrange`×30, `multiraw`×6, `multistring`×51, `multitristate`×10, `multitristatearray`×1, `multituple`×22, `netmask`×9, `network`×81, `network6`×54, `not`×997, `numarrayany`×9, `numbar`×64, `number`×2189, `numberrange`×100, `numberrangelist`×32, `numflag`×9, `object`×19, `objtype`×2, `offsetenum`×4, `opt`×1274, `or`×558, `packet`×1, `pair`×100, `password`×14, `preset`×25, `query`×24, `queryenum`×8, `quickset`×31, `raw`×14, `script`×21, `secret`×135, `separator`×799, `set`×123, `setup`×2, `slot`×482, `static`×1194, `status`×8, `statusbar`×37, `string`×1319, `stringarray`×4, `syscap`×9, `tab`×485, `table`×14, `termopen`×1, `timezone`×3, `toggle`×1, `toolbar`×121, `tristate`×11, `tuple`×445, `union`×136, `unit`×35, `version`×3, `winbox`×1

## Tipe unik — 6.49.23

**Tipe form (8):** `action`×24, `alias`×1, `doit`×23, `item`×96, `map`×373, `query`×21, `setup`×2, `termopen`×1

**Tipe field (ber-id) (68):** `age`×36, `as`×23, `bigbitrate`×33, `bigbytes`×50, `bigdecimal`×61, `bignumber`×5, `bigunit`×26, `bitrate`×19, `bool`×718, `buttonsep`×2, `bytes`×14, `clockdate`×2, `clocktime`×1, `date`×16, `dateandtime`×16, `decimal`×64, `enm`×1195, `fixedpoint`×79, `flag`×163, `gridmultinumber`×1, `group`×95, `integer`×99, `integerrange`×3, `interval`×193, `ip6addr`×76, `ipaddr`×325, `ipaddrandport`×6, `kbytes`×7, `macaddr`×189, `macnetwork`×1, `multi`×70, `multibignumber`×135, `multibits`×8, `multiip6addr`×8, `multiipaddr`×24, `multilinestring`×9, `multimacnetwork`×2, `multinetwork`×6, `multinetwork6`×2, `multinumber`×211, `multinumberrange`×25, `multiraw`×5, `multistring`×27, `multitristate`×7, `multitristatearray`×1, `netmask`×7, `network`×92, `network6`×39, `not`×291, `number`×1239, `numberlist`×2, `numberrange`×73, `numberrangelist`×18, `numbertable`×2, `numflag`×10, `opt`×501, `packet`×1, `password`×13, `script`×19, `secret`×102, `set`×120, `string`×866, `stringarray`×1, `timezone`×3, `toggle`×3, `union`×18, `unit`×40, `version`×8

**Tipe node (semua) (130):** `about`×23, `action`×24, `active`×14, `addon`×19, `age`×36, `alias`×20, `arch`×10, `as`×24, `autoset`×7, `bigbitchangerate`×10, `bigbitrate`×36, `bigbytes`×50, `bigchangerate`×4, `bigdecimal`×61, `bignumber`×137, `bigunit`×26, `bitmap`×323, `bitrate`×35, `board`×694, `bool`×963, `buttonsep`×15, `bytes`×14, `changerate`×6, `clockdate`×2, `clocktime`×2, `columnalias`×11, `comment`×125, `community`×5, `concat`×45, `cond`×485, `contextmenu`×155, `date`×16, `dateandtime`×16, `daughterboard`×11, `decimal`×72, `deck`×30, `defenum`×104, `doit`×183, `dynamic`×769, `enable`×147, `enm`×1304, `enumfilter`×22, `file`×1, `filter`×22, `fixedpoint`×90, `flag`×163, `graph`×66, `graphbox`×28, `grid`×1, `gridcell`×27, `gridmultinumber`×1, `group`×137, `integer`×146, `integerrange`×3, `interval`×222, `invalid`×65, `ip6addr`×84, `ipaddr`×349, `ipaddrandport`×6, `item`×96, `kbytes`×7, `label`×16, `macaddr`×194, `macnetwork`×3, `map`×373, `multi`×70, `multibignumber`×135, `multibits`×8, `multiip6addr`×8, `multiipaddr`×24, `multilinestring`×9, `multimacnetwork`×2, `multinetwork`×6, `multinetwork6`×2, `multinumber`×211, `multinumberrange`×25, `multiraw`×5, `multistring`×27, `multitristate`×7, `multitristatearray`×1, `multituple`×25, `netmask`×7, `network`×98, `network6`×41, `not`×561, `numarrayany`×10, `number`×1781, `numberlist`×2, `numberrange`×79, `numberrangelist`×18, `numbertable`×2, `numflag`×10, `object`×18, `objtype`×1, `offsetenum`×5, `opt`×657, `or`×201, `packet`×1, `pair`×57, `password`×13, `prefix`×2, `preset`×27, `query`×21, `queryenum`×9, `quickset`×25, `remapenum`×2, `script`×19, `secret`×104, `separator`×730, `set`×120, `setup`×2, `slot`×416, `slotenum`×2, `static`×993, `status`×7, `statusbar`×48, `string`×928, `stringarray`×1, `tab`×404, `table`×9, `termopen`×1, `timezone`×3, `toggle`×3, `toolbar`×84, `tristate`×8, `tuple`×278, `union`×147, `unit`×50, `version`×8, `winbox`×1

## Checklist paritas — 7.25.2 (187 menu, 838 form, 13256 field)

### Group: Dude

#### Dude > Settings  (`dude.jg`, 1 form)

- [ ] **Dude Settings** (type=item, path=[103, 100], 3 field, 3 c-node)

#### Dude > SNMP Profiles  (`dude.jg`, 1 form)

- [ ] **SNMP Profile** (type=map, path=[103, 58], 11 field, 6 c-node)

#### Dude > Syslog Rules  (`dude.jg`, 1 form)

- [ ] **Syslog Rule** (type=map, path=[103, 67], 8 field, 8 c-node)

#### Dude > Probes  (`dude.jg`, 1 form)

- [ ] **Probe** (type=map, path=[103, 13], 54 field, 4 c-node)

#### Dude > Tools  (`dude.jg`, 1 form)

- [ ] **Tool** (type=map, path=[103, 4], 6 field, 6 c-node)

#### Dude > Mibs  (`dude.jg`, 2 form)

- [ ] **Mib Node** (type=map, path=[103, 53], 16 field, 22 c-node)
- [ ] **Mib Module** (type=map, path=[103, 54], 3 field, 4 c-node)

#### Dude > Files  (`dude.jg`, 1 form)

- [ ] **File** (type=map, path=[103, 5], 9 field, 7 c-node)

#### Dude > Versions  (`dude.jg`, 1 form)

- [ ] **Version** (type=map, path=[103, 6], 1 field, 1 c-node)

#### Dude > Notifications  (`dude.jg`, 1 form)

- [ ] **Notification** (type=map, path=[103, 24], 22 field, 5 c-node)

#### Dude > Links  (`dude.jg`, 2 form)

- [ ] **Link** (type=map, path=[103, 31], 4 field, 4 c-node)
- [ ] **Link Type** (type=map, path=[103, 34], 5 field, 5 c-node)

#### Dude > Networks  (`dude.jg`, 1 form)

- [ ] **Network** (type=map, path=[103, 16], 3 field, 4 c-node)

#### Dude > Network Maps  (`dude.jg`, 3 form)

- [ ] **Network Map** (type=map, path=[103, 10], 63 field, 75 c-node)
- [ ] **Network Map Elements** (type=map, path=[103, 74], 45 field, 17 c-node)
- [ ] **Discoveries** (type=map, path=[103, 11], 15 field, 17 c-node)

#### Dude > Charts  (`dude.jg`, 3 form)

- [ ] **Chart** (type=map, path=[103, 42], 1 field, 1 c-node)
- [ ] **Chart Line** (type=map, path=[103, 75], 7 field, 7 c-node)
- [ ] **Data Source** (type=map, path=[103, 41], 13 field, 13 c-node)

#### Dude > Devices  (`dude.jg`, 4 form)

- [ ] **Device** (type=map, path=[103, 15], 32 field, 39 c-node)
- [ ] **Device Type** (type=map, path=[103, 14], 7 field, 10 c-node)
- [ ] **Device Group** (type=map, path=[103, 49], 2 field, 3 c-node)
- [ ] **Mac Mapping** (type=map, path=[103, 62], 4 field, 4 c-node)

#### Dude > Services  (`dude.jg`, 1 form)

- [ ] **Service** (type=map, path=[103, 17], 15 field, 18 c-node)

#### Dude > Functions  (`dude.jg`, 1 form)

- [ ] **Function** (type=map, path=[103, 57], 4 field, 6 c-node)

#### Dude > Server Config  (`dude.jg`, 1 form)

- [ ] **Server Configuration** (type=item, path=[103, 3], 61 field, 77 c-node)

#### Dude > RouterOS Info  (`dude.jg`, 16 form)

- [ ] **Resources** (type=map, path=[103, 80, 24, 2], 17 field, 22 c-node)
- [ ] **Routerboard** (type=map, path=[103, 80, 24, 17], 8 field, 9 c-node)
- [ ] **Health** (type=map, path=[103, 80, 24, 14], 21 field, 21 c-node)
- [ ] **Interfaces** (type=map, path=[103, 79, 20, 0], 2 field, 6 c-node)
- [ ] **Addresses** (type=map, path=[103, 79, 20, 1], 4 field, 8 c-node)
- [ ] **ARPs** (type=map, path=[103, 79, 20, 8], 6 field, 19 c-node)
- [ ] **Neighbors** (type=map, path=[103, 79, 10, 1], 15 field, 21 c-node)
- [ ] **Queue Type** (type=map, path=[103, 79, 20, 10], 1 field, 1 c-node)
- [ ] **Simple Queues** (type=map, path=[103, 79, 20, 9], 64 field, 124 c-node)
- [ ] **Routes** (type=map, path=[103, 79, 44, 1], 47 field, 74 c-node)
- [ ] **Wireless Registrations** (type=map, path=[103, 79, 88, 1], 56 field, 88 c-node)
- [ ] **IP Pools** (type=map, path=[103, 79, 84, 2], 1 field, 1 c-node)
- [ ] **DHCP Servers** (type=map, path=[103, 79, 23, 0], 1 field, 1 c-node)
- [ ] **DHCP Options** (type=map, path=[103, 79, 23, 6], 1 field, 1 c-node)
- [ ] **DHCP Option Sets** (type=map, path=[103, 79, 23, 9], 1 field, 1 c-node)
- [ ] **DHCP Leases** (type=map, path=[103, 79, 23, 1], 27 field, 48 c-node)

### Group: IoT

#### IoT > Bluetooth  (`iot.jg`, 7 form)

- [ ] **Devices** (type=map, path=[141, 1], 13 field, 18 c-node)
- [ ] **Peripheral Devices** (type=map, path=[141, 7], 28 field, 46 c-node)
- [ ] **Advertisers** (type=map, path=[141, 5], 7 field, 10 c-node)
- [ ] **AD structures** (type=map, path=[141, 6], 3 field, 3 c-node)
- [ ] **Scanners** (type=map, path=[141, 2], 7 field, 8 c-node)
- [ ] **Advertising reports** (type=map, path=[141, 3], 10 field, 11 c-node)
- [ ] **Whitelist** (type=map, path=[141, 4], 3 field, 5 c-node)

#### IoT > MQTT  (`iot.jg`, 4 form)

- [ ] **Brokers** (type=map, path=[143, 2], 17 field, 20 c-node)
- [ ] **Publish** (type=doit, path=[143, 1], 5 field, 5 c-node)
- [ ] **Subscriptions** (type=map, path=[143, 3], 4 field, 4 c-node)
- [ ] **Subscription data** (type=map, path=[143, 4], 4 field, 6 c-node)

#### IoT > Modbus  (`iot.jg`, 2 form)

- [ ] **Modbus** (type=item, path=[142, 1], 4 field, 7 c-node)
- [ ] **Security rules** (type=map, path=[142, 2], 2 field, 4 c-node)

#### IoT > LoRa  (`iot.jg`, 9 form)

- [ ] **Devices** (type=map, path=[136, 10], 29 field, 50 c-node)
- [ ] **Channels** (type=map, path=[136, 12], 9 field, 14 c-node)
- [ ] **Radios** (type=map, path=[136, 11], 6 field, 6 c-node)
- [ ] **Traffic** (type=map, path=[136, 3], 37 field, 63 c-node)
- [ ] **Traffic Options** (type=item, path=[136, 6], 2 field, 2 c-node)
- [ ] **LoRa** (type=map, path=[136, 4], 1 field, 1 c-node)
- [ ] **Servers** (type=map, path=[136, 5], 12 field, 21 c-node)
- [ ] **JoinEUI** (type=map, path=[136, 8], 6 field, 8 c-node)
- [ ] **NetID** (type=map, path=[136, 7], 6 field, 8 c-node)

#### IoT > Wiliot  (`iot.jg`, 5 form)

- [ ] **Wiliot** (type=item, path=[59, 1], 12 field, 15 c-node)
- [ ] **Bluetooth traffic** (type=map, path=[59, 4], 5 field, 7 c-node)
- [ ] **MQTT traffic** (type=map, path=[59, 5], 3 field, 5 c-node)
- [ ] **Options** (type=item, path=[59, 6], 3 field, 3 c-node)
- [ ] **Servers** (type=map, path=[59, 3], 5 field, 6 c-node)

#### IoT > GPIO  (`iot.jg`, 2 form)

- [ ] **Analog Pins** (type=map, path=[144, 2], 3 field, 3 c-node)
- [ ] **Digital Pins** (type=map, path=[144, 1], 5 field, 7 c-node)

### Group: IP

#### IP > DHCP Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 1], 29 field, 53 c-node)
- [ ] **DHCP Client Options** (type=map, path=[43, 5], 4 field, 6 c-node)

#### IP > DHCP Server  (`dhcp.jg`, 9 form)

- [ ] **DHCP** (type=map, path=[23, 0], 28 field, 44 c-node)
- [ ] **DHCP Config** (type=item, path=[23, 5], 5 field, 6 c-node)
- [ ] **DHCP Setup** (type=setup, path=[23, 0], 8 field, 18 c-node)
- [ ] **Networks** (type=map, path=[23, 2], 15 field, 27 c-node)
- [ ] **Leases** (type=map, path=[23, 1], 47 field, 74 c-node)
- [ ] **Options** (type=map, path=[23, 6], 5 field, 6 c-node)
- [ ] **Option Sets** (type=map, path=[23, 9], 2 field, 4 c-node)
- [ ] **Option Matcher** (type=map, path=[23, 13], 7 field, 9 c-node)
- [ ] **Alerts** (type=map, path=[43, 3], 5 field, 12 c-node)

#### IP > DHCP Relay  (`dhcp.jg`, 1 form)

- [ ] **DHCP Relay** (type=map, path=[23, 4], 11 field, 23 c-node)

#### IP > Hotspot  (`hotspot.jg`, 12 form)

- [ ] **Servers** (type=map, path=[63, 11], 11 field, 18 c-node)
- [ ] **Hotspot Setup** (type=setup, path=[63], 11 field, 22 c-node)
- [ ] **Server Profiles** (type=map, path=[63, 14], 30 field, 63 c-node)
- [ ] **Users** (type=map, path=[63, 1], 19 field, 32 c-node)
- [ ] **User Profiles** (type=map, path=[63, 3], 32 field, 51 c-node)
- [ ] **Active** (type=map, path=[63, 13], 20 field, 30 c-node)
- [ ] **Hosts** (type=map, path=[63, 8], 19 field, 31 c-node)
- [ ] **IP Bindings** (type=map, path=[63, 10], 6 field, 8 c-node)
- [ ] **Service Ports** (type=map, path=[63, 9], 2 field, 4 c-node)
- [ ] **Walled Garden** (type=map, path=[96, 4], 23 field, 31 c-node)
- [ ] **Walled Garden IP List** (type=map, path=[63, 12], 23 field, 28 c-node)
- [ ] **Cookies** (type=map, path=[63, 5], 5 field, 5 c-node)

#### IP > Addresses  (`roteros.jg`, 1 form)

- [ ] **Address** (type=map, path=[20, 1], 5 field, 9 c-node)

#### IP > Routes  (`roteros.jg`, 2 form)

- [ ] **All Routes** (type=map, path=[44, 21], 10 field, 18 c-node)
- [ ] **Routes** (type=map, path=-, 50 field, 100 c-node)

#### IP > Pool  (`roteros.jg`, 2 form)

- [ ] **Pools** (type=map, path=[84, 2], 6 field, 8 c-node)
- [ ] **Used Addresses** (type=map, path=[84, 1], 4 field, 4 c-node)

#### IP > ARP  (`roteros.jg`, 1 form)

- [ ] **ARP List** (type=map, path=[20, 8], 10 field, 24 c-node)

#### IP > Firewall  (`roteros.jg`, 14 form)

- [ ] **Filter Rules** (type=map, path=[20, 3], 173 field, 233 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 2], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 5], 169 field, 224 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 4], 1 field, 1 c-node)
- [ ] **Mangle** (type=map, path=[20, 7], 184 field, 233 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 6], 1 field, 1 c-node)
- [ ] **Raw** (type=map, path=[20, 87], 130 field, 184 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 86], 1 field, 1 c-node)
- [ ] **Service Ports** (type=map, path=[20, 33], 4 field, 9 c-node)
- [ ] **Connections** (type=map, path=[20, 32], 37 field, 46 c-node)
- [ ] **Tracking** (type=item, path=[20, 17], 21 field, 25 c-node)
- [ ] **Address Lists** (type=map, path=[20, 35], 6 field, 12 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 34], 1 field, 1 c-node)
- [ ] **Layer7 Protocols** (type=map, path=[20, 45], 2 field, 3 c-node)

#### IP > Socksify  (`roteros.jg`, 1 form)

- [ ] **Socksify** (type=map, path=[164, 0], 7 field, 10 c-node)

#### IP > Socks  (`roteros.jg`, 4 form)

- [ ] **Settings** (type=item, path=[42, 3], 7 field, 7 c-node)
- [ ] **Access** (type=map, path=[42, 5], 16 field, 20 c-node)
- [ ] **Connections** (type=map, path=[42, 4], 11 field, 15 c-node)
- [ ] **Users** (type=map, path=[42, 6], 4 field, 5 c-node)

#### IP > SMB  (`roteros.jg`, 3 form)

- [ ] **Settings** (type=item, path=[79, 5], 5 field, 7 c-node)
- [ ] **Shares** (type=map, path=[79, 3], 9 field, 19 c-node)
- [ ] **Users** (type=map, path=[79, 4], 4 field, 8 c-node)

#### IP > UPnP  (`roteros.jg`, 2 form)

- [ ] **UPnP Settings** (type=item, path=[28, 0], 3 field, 3 c-node)
- [ ] **Interfaces** (type=map, path=[28, 0], 4 field, 8 c-node)

#### IP > Traffic Flow  (`roteros.jg`, 2 form)

- [ ] **Traffic Flow Settings** (type=item, path=[97, 1], 48 field, 57 c-node)
- [ ] **Targets** (type=map, path=[97, 2], 8 field, 14 c-node)

#### IP > Services  (`roteros.jg`, 2 form)

- [ ] **Services** (type=map, path=[68, 1], 17 field, 29 c-node)
- [ ] **Web Server** (type=item, path=[70, 2], 11 field, 18 c-node)

#### IP > Packing  (`roteros.jg`, 1 form)

- [ ] **IP Packing** (type=map, path=[10, 2], 4 field, 5 c-node)

#### IP > Neighbors  (`roteros.jg`, 3 form)

- [ ] **Neighbors** (type=map, path=[10, 1], 19 field, 28 c-node)
- [ ] **Discovery Settings** (type=item, path=[20, 17], 20 field, 34 c-node)
- [ ] **LLDP** (type=map, path=[10, 1], 15 field, 22 c-node)

#### IP > DNS  (`roteros.jg`, 5 form)

- [ ] **Settings** (type=item, path=[14, 2], 19 field, 31 c-node)
- [ ] **Static** (type=map, path=[14, 3], 30 field, 25 c-node)
- [ ] **Cache** (type=map, path=[14, 1], 15 field, 20 c-node)
- [ ] **Adlist** (type=map, path=[14, 5], 7 field, 14 c-node)
- [ ] **Forwarders** (type=map, path=[14, 6], 4 field, 8 c-node)

#### IP > SNMP  (`roteros.jg`, 3 form)

- [ ] **SNMP Settings** (type=item, path=[34], 16 field, 21 c-node)
- [ ] **Communities** (type=map, path=[34, 1], 12 field, 19 c-node)
- [ ] **Trap Generators** (type=map, path=[34, 2], 1 field, 1 c-node)

#### IP > TFTP  (`roteros.jg`, 2 form)

- [ ] **TFTP Rules** (type=map, path=[64, 1], 8 field, 11 c-node)
- [ ] **Settings** (type=item, path=[64, 2], 1 field, 2 c-node)

#### IP > Web Proxy  (`roteros.jg`, 7 form)

- [ ] **Web Proxy Settings** (type=item, path=[96, 1], 50 field, 73 c-node)
- [ ] **Access** (type=map, path=[96, 3], 26 field, 33 c-node)
- [ ] **Cache** (type=map, path=[96, 5], 26 field, 33 c-node)
- [ ] **Direct** (type=map, path=[96, 6], 26 field, 33 c-node)
- [ ] **Connections** (type=map, path=[96, 1], 10 field, 12 c-node)
- [ ] **Cache Contents** (type=map, path=[96, 8], 4 field, 4 c-node)
- [ ] **(tanpa judul)** (type=map, path=[96, 7], 1 field, 1 c-node)

#### IP > Settings  (`roteros.jg`, 1 form)

- [ ] **IP Settings** (type=item, path=[20, 17], 22 field, 29 c-node)

#### IP > Kid Control  (`roteros.jg`, 2 form)

- [ ] **Kids** (type=map, path=[134, 2], 21 field, 69 c-node)
- [ ] **Devices** (type=map, path=[134, 1], 13 field, 19 c-node)

#### IP > Media  (`roteros.jg`, 2 form)

- [ ] **Media** (type=map, path=[28, 1], 6 field, 9 c-node)
- [ ] **Settings** (type=item, path=[28, 1], 1 field, 1 c-node)

#### IP > Cloud  (`roteros.jg`, 3 form)

- [ ] **Cloud** (type=item, path=[123, 1], 27 field, 42 c-node)
- [ ] **Back To Home Users** (type=map, path=[156, 1], 17 field, 41 c-node)
- [ ] **Back To Home Files** (type=map, path=[156, 2], 10 field, 22 c-node)

#### IP > VRF  (`roteros.jg`, 1 form)

- [ ] **VRF** (type=map, path=[20, 101], 4 field, 6 c-node)

#### IP > NAT PMP  (`roteros.jg`, 2 form)

- [ ] **NAT PMP Settings** (type=item, path=[154, 0], 1 field, 1 c-node)
- [ ] **Interfaces** (type=map, path=[154, 0], 4 field, 4 c-node)

#### IP > Reverse Proxy  (`roteros.jg`, 1 form)

- [ ] **Rules** (type=map, path=[168, 2], 6 field, 11 c-node)

#### IP > IPsec  (`secure.jg`, 12 form)

- [ ] **Policies** (type=map, path=[85, 1], 23 field, 44 c-node)
- [ ] **Statistics** (type=item, path=[85, 8], 25 field, 31 c-node)
- [ ] **Proposals** (type=map, path=[85, 7], 5 field, 7 c-node)
- [ ] **Groups** (type=map, path=[85, 10], 1 field, 2 c-node)
- [ ] **Peers** (type=map, path=[85, 4], 12 field, 18 c-node)
- [ ] **Identities** (type=map, path=[85, 14], 23 field, 21 c-node)
- [ ] **Settings** (type=item, path=[85, 12], 3 field, 3 c-node)
- [ ] **Profiles** (type=map, path=[85, 13], 12 field, 16 c-node)
- [ ] **Active Peers** (type=map, path=[85, 9], 20 field, 29 c-node)
- [ ] **Mode Configs** (type=map, path=[85, 6], 14 field, 27 c-node)
- [ ] **Installed SAs** (type=map, path=[85, 2], 22 field, 31 c-node)
- [ ] **Keys** (type=map, path=[85, 5], 12 field, 19 c-node)

#### IP > SSH  (`secure.jg`, 1 form)

- [ ] **SSH** (type=item, path=[8, 2], 13 field, 23 c-node)

### Group: IPv6

#### IPv6 > DHCPv6 Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 4], 36 field, 59 c-node)
- [ ] **Client Options** (type=map, path=[43, 6], 4 field, 6 c-node)

#### IPv6 > DHCPv6 Server  (`dhcp.jg`, 4 form)

- [ ] **DHCP** (type=map, path=[23, 8], 20 field, 33 c-node)
- [ ] **Bindings** (type=map, path=[23, 7], 29 field, 43 c-node)
- [ ] **Options** (type=map, path=[23, 11], 4 field, 5 c-node)
- [ ] **Option Sets** (type=map, path=[23, 12], 2 field, 4 c-node)

#### IPv6 > DHCPv6 Relay  (`dhcp.jg`, 3 form)

- [ ] **DHCP Relay** (type=map, path=[23, 10], 11 field, 21 c-node)
- [ ] **Relayed Bindings** (type=map, path=[23, 14], 5 field, 5 c-node)
- [ ] **Options** (type=map, path=[23, 15], 5 field, 7 c-node)

#### IPv6 > Addresses  (`ipv6.jg`, 1 form)

- [ ] **Address** (type=map, path=[20, 37], 15 field, 22 c-node)

#### IPv6 > Routes  (`ipv6.jg`, 1 form)

- [ ] **Routes6** (type=map, path=-, 18 field, 41 c-node)

#### IPv6 > ND  (`ipv6.jg`, 5 form)

- [ ] **Interfaces** (type=map, path=[31, 1], 18 field, 23 c-node)
- [ ] **Settings** (type=item, path=[31, 4], 2 field, 3 c-node)
- [ ] **Prefixes** (type=map, path=[31, 2], 11 field, 21 c-node)
- [ ] **Default** (type=item, path=[31, 3], 4 field, 5 c-node)
- [ ] **Proxy** (type=map, path=[20, 129], 2 field, 4 c-node)

#### IPv6 > Neighbors  (`ipv6.jg`, 1 form)

- [ ] **Neighbor List** (type=map, path=[20, 38], 6 field, 17 c-node)

#### IPv6 > Firewall  (`ipv6.jg`, 11 form)

- [ ] **Filter Rules** (type=map, path=[20, 42], 163 field, 218 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 41], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 111], 154 field, 207 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 112], 1 field, 1 c-node)
- [ ] **Mangle** (type=map, path=[20, 44], 176 field, 220 c-node)
- [ ] **Raw** (type=map, path=[20, 89], 124 field, 175 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 88], 1 field, 1 c-node)
- [ ] **Connections** (type=map, path=[20, 59], 37 field, 46 c-node)
- [ ] **Address Lists** (type=map, path=[20, 48], 6 field, 12 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 47], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 43], 1 field, 1 c-node)

#### IPv6 > Pool  (`ipv6.jg`, 2 form)

- [ ] **Pools** (type=map, path=[30, 1], 7 field, 11 c-node)
- [ ] **Used Prefixes** (type=map, path=[30, 2], 4 field, 4 c-node)

#### IPv6 > Settings  (`ipv6.jg`, 1 form)

- [ ] **IPv6 Settings** (type=item, path=[20, 17], 19 field, 25 c-node)

### Group: MPLS

#### MPLS > MPLS  (`roteros.jg`, 10 form)

- [ ] **LDP Instance** (type=map, path=[44, 144], 10 field, 23 c-node)
- [ ] **LDP Interface** (type=map, path=[44, 145], 6 field, 13 c-node)
- [ ] **LDP Neighbor** (type=map, path=[44, 146], 18 field, 26 c-node)
- [ ] **Accept Filter** (type=map, path=[44, 149], 4 field, 10 c-node)
- [ ] **Advertise Filter** (type=map, path=[44, 150], 4 field, 10 c-node)
- [ ] **Local Mapping** (type=map, path=[44, 153], 11 field, 16 c-node)
- [ ] **Remote Mapping** (type=map, path=[44, 152], 9 field, 13 c-node)
- [ ] **MPLS Interface** (type=map, path=[44, 151], 4 field, 8 c-node)
- [ ] **MPLS Mangle** (type=map, path=[20, 127], 6 field, 10 c-node)
- [ ] **Forwarding Table** (type=map, path=[44, 162], 15 field, 17 c-node)

#### MPLS > VPLS  (`roteros.jg`, 2 form)

- [ ] **VPLS** (type=map, path=-, 23 field, 38 c-node)
- [ ] **BGP VPLS** (type=map, path=[44, 160], 16 field, 35 c-node)

#### MPLS > Traffic Eng  (`roteros.jg`, 4 form)

- [ ] **Interface** (type=map, path=[44, 155], 16 field, 31 c-node)
- [ ] **Tunnel Path** (type=map, path=[44, 158], 11 field, 24 c-node)
- [ ] **Tunnel** (type=map, path=[44, 157], 28 field, 57 c-node)
- [ ] **Flow** (type=map, path=[44, 156], 16 field, 17 c-node)

#### MPLS > Settings  (`roteros.jg`, 1 form)

- [ ] **MPLS Settings** (type=item, path=[44, 161], 5 field, 6 c-node)

### Group: Routing

#### Routing > RIP  (`roteros.jg`, 7 form)

- [ ] **Instance** (type=map, path=[44, 117], 12 field, 29 c-node)
- [ ] **Interface Templates** (type=map, path=[44, 118], 13 field, 23 c-node)
- [ ] **Interface** (type=map, path=[44, 119], 3 field, 3 c-node)
- [ ] **Neighbors** (type=map, path=[44, 120], 7 field, 9 c-node)
- [ ] **Static Neighbors** (type=map, path=[44, 121], 2 field, 4 c-node)
- [ ] **Keys** (type=map, path=[44, 122], 5 field, 8 c-node)
- [ ] **RIP Key Chain** (type=map, path=[44, 123], 1 field, 1 c-node)

#### Routing > OSPF  (`roteros.jg`, 9 form)

- [ ] **Instances** (type=map, path=[44, 109], 15 field, 35 c-node)
- [ ] **Areas** (type=map, path=[44, 113], 9 field, 16 c-node)
- [ ] **Area Ranges** (type=map, path=[44, 114], 4 field, 8 c-node)
- [ ] **Interface Templates** (type=map, path=[44, 112], 19 field, 31 c-node)
- [ ] **Interfaces** (type=map, path=[44, 111], 18 field, 31 c-node)
- [ ] **Static Neighbors** (type=map, path=[44, 116], 4 field, 8 c-node)
- [ ] **Neighbors** (type=map, path=[44, 110], 13 field, 19 c-node)
- [ ] **LSA** (type=map, path=[44, 115], 14 field, 15 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 86], 1 field, 1 c-node)

#### Routing > BGP  (`roteros.jg`, 9 form)

- [ ] **Instances** (type=map, path=[44, 48], 10 field, 24 c-node)
- [ ] **Templates** (type=map, path=[44, 32], 39 field, 97 c-node)
- [ ] **Connections** (type=map, path=[44, 34], 53 field, 131 c-node)
- [ ] **Sessions** (type=map, path=[44, 33], 57 field, 90 c-node)
- [ ] **Resend** (type=doit, path=[44, 33], 3 field, 3 c-node)
- [ ] **Refresh** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **Clear** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **Dump Adv.** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **VPN** (type=map, path=[44, 44], 12 field, 19 c-node)

#### Routing > ISIS  (`roteros.jg`, 5 form)

- [ ] **Instances** (type=map, path=[44, 128], 24 field, 50 c-node)
- [ ] **Interface Templates** (type=map, path=[44, 129], 29 field, 70 c-node)
- [ ] **Interfaces** (type=map, path=[44, 130], 22 field, 42 c-node)
- [ ] **Neighbor** (type=map, path=[44, 131], 6 field, 9 c-node)
- [ ] **LSP** (type=map, path=[44, 132], 7 field, 10 c-node)

#### Routing > BFD  (`roteros.jg`, 2 form)

- [ ] **Configuration** (type=map, path=[44, 37], 12 field, 21 c-node)
- [ ] **Session** (type=map, path=[44, 38], 16 field, 20 c-node)

#### Routing > Filters  (`roteros.jg`, 13 form)

- [ ] **Rule** (type=map, path=[44, 81], 2 field, 6 c-node)
- [ ] **Filter Wizard** (type=doit, path=[44, 125], 129 field, 257 c-node)
- [ ] **Select Rule** (type=map, path=[44, 83], 24 field, 24 c-node)
- [ ] **Num Set** (type=map, path=[44, 85], 2 field, 5 c-node)
- [ ] **Community Set** (type=map, path=[44, 87], 7 field, 6 c-node)
- [ ] **Community Ext Set** (type=map, path=[44, 88], 7 field, 6 c-node)
- [ ] **Community Large Set** (type=map, path=[44, 89], 7 field, 6 c-node)
- [ ] **Chain** (type=map, path=[44, 80], 1 field, 3 c-node)
- [ ] **Select Chain** (type=map, path=[44, 82], 1 field, 3 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 90], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 92], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 91], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 84], 1 field, 1 c-node)

#### Routing > Router ID  (`roteros.jg`, 1 form)

- [ ] **Router IDs** (type=map, path=[44, 25], 5 field, 12 c-node)

#### Routing > IGMP Proxy  (`roteros.jg`, 3 form)

- [ ] **Interface** (type=map, path=[80, 2], 17 field, 29 c-node)
- [ ] **Settings** (type=item, path=[80, 1], 4 field, 4 c-node)
- [ ] **MFC** (type=map, path=[80, 3], 9 field, 14 c-node)

#### Routing > PIM SM  (`roteros.jg`, 12 form)

- [ ] **Instance** (type=map, path=[44, 96], 11 field, 25 c-node)
- [ ] **Interface Template** (type=map, path=[44, 97], 12 field, 22 c-node)
- [ ] **IGMP Interface Template** (type=map, path=[44, 98], 7 field, 12 c-node)
- [ ] **Interface** (type=map, path=[44, 99], 17 field, 23 c-node)
- [ ] **Neighbor** (type=map, path=[44, 101], 8 field, 8 c-node)
- [ ] **Static RP** (type=map, path=[44, 102], 3 field, 7 c-node)
- [ ] **UIB G** (type=map, path=[44, 103], 5 field, 5 c-node)
- [ ] **UIB SG** (type=map, path=[44, 104], 7 field, 7 c-node)
- [ ] **BSR** (type=map, path=[44, 105], 7 field, 11 c-node)
- [ ] **RP Set** (type=map, path=[44, 108], 8 field, 8 c-node)
- [ ] **Candidate** (type=map, path=[44, 106], 6 field, 12 c-node)
- [ ] **RP Candidate** (type=map, path=[44, 107], 5 field, 10 c-node)

#### Routing > RPKI  (`roteros.jg`, 3 form)

- [ ] **RPKI** (type=map, path=[44, 95], 9 field, 21 c-node)
- [ ] **Sessions** (type=map, path=[44, 94], 8 field, 8 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 93], 1 field, 1 c-node)

#### Routing > Tables  (`roteros.jg`, 1 form)

- [ ] **Tables** (type=map, path=[44, 20], 4 field, 8 c-node)

#### Routing > Nexthops  (`roteros.jg`, 1 form)

- [ ] **Nexthops** (type=map, path=[44, 16], 19 field, 23 c-node)

#### Routing > Rules  (`roteros.jg`, 1 form)

- [ ] **Rules** (type=map, path=[44, 18], 9 field, 19 c-node)

#### Routing > GMP  (`roteros.jg`, 1 form)

- [ ] **GMP** (type=map, path=[44, 126], 7 field, 8 c-node)

#### Routing > Settings  (`roteros.jg`, 2 form)

- [ ] **Routing Settings** (type=item, path=[44, 47], 6 field, 8 c-node)
- [ ] **Chains** (type=map, path=[44, 19], 1 field, 1 c-node)

### Group: Switch

#### Switch > Settings  (`roteros.jg`, 1 form)

- [ ] **Switch** (type=map, path=[20, 51], 13 field, 31 c-node)

#### Switch > Ports  (`roteros.jg`, 1 form)

- [ ] **Port** (type=map, path=[20, 55], 19 field, 32 c-node)

#### Switch > VLAN  (`roteros.jg`, 1 form)

- [ ] **VLAN** (type=map, path=[20, 53], 4 field, 8 c-node)

#### Switch > Rule  (`roteros.jg`, 1 form)

- [ ] **Rule** (type=map, path=[20, 54], 63 field, 105 c-node)

#### Switch > Host  (`roteros.jg`, 1 form)

- [ ] **Host** (type=map, path=[20, 52], 10 field, 15 c-node)

#### Switch > Port Isolation  (`roteros.jg`, 1 form)

- [ ] **Port Isolation** (type=map, path=[20, 55], 4 field, 9 c-node)

#### Switch > L3HW  (`roteros.jg`, 1 form)

- [ ] **L3 Hw Settings** (type=item, path=[20, 17], 49 field, 70 c-node)

#### Switch > QoS  (`roteros.jg`, 10 form)

- [ ] **Port** (type=map, path=[20, 55], 240 field, 304 c-node)
- [ ] **Settings** (type=item, path=[20, 122], 7 field, 15 c-node)
- [ ] **QoS Monitor** (type=item, path=[20, 51], 31 field, 59 c-node)
- [ ] **Profile** (type=map, path=[20, 114], 7 field, 16 c-node)
- [ ] **VLAN PCP Mapping** (type=map, path=[20, 116], 6 field, 11 c-node)
- [ ] **IP DSCP Mapping** (type=map, path=[20, 117], 5 field, 10 c-node)
- [ ] **Maps** (type=map, path=[20, 115], 3 field, 5 c-node)
- [ ] **Priority Flow Control** (type=map, path=[20, 126], 10 field, 17 c-node)
- [ ] **Tx Queue** (type=map, path=[20, 121], 13 field, 26 c-node)
- [ ] **Tx Manager** (type=map, path=[20, 120], 5 field, 9 c-node)

#### Switch > Settings  (`roteros.jg`, 1 form)

- [ ] **Switch Settings** (type=item, path=[20, 51], 30 field, 44 c-node)

#### Switch > Ports  (`roteros.jg`, 4 form)

- [ ] **Ports** (type=map, path=[20, 74], 73 field, 101 c-node)
- [ ] **Trunk** (type=map, path=[20, 81], 2 field, 4 c-node)
- [ ] **Port Isolation** (type=map, path=[20, 78], 12 field, 17 c-node)
- [ ] **Port Leakage** (type=map, path=[20, 79], 12 field, 16 c-node)

#### Switch > VLAN  (`roteros.jg`, 7 form)

- [ ] **VLAN** (type=map, path=[20, 67], 7 field, 12 c-node)
- [ ] **Eg. VLAN Tag** (type=map, path=[20, 68], 2 field, 7 c-node)
- [ ] **In. VLAN Tran.** (type=map, path=[20, 69], 23 field, 32 c-node)
- [ ] **Eg. VLAN Tran.** (type=map, path=[20, 70], 20 field, 29 c-node)
- [ ] **1:1 VLAN Switching** (type=map, path=[20, 72], 3 field, 6 c-node)
- [ ] **MAC Based VLAN** (type=map, path=[20, 71], 3 field, 6 c-node)
- [ ] **Protocol Based VLAN** (type=map, path=[20, 73], 9 field, 16 c-node)

#### Switch > FDBs  (`roteros.jg`, 3 form)

- [ ] **Unicast FDB** (type=map, path=[20, 64], 9 field, 17 c-node)
- [ ] **Multicast FDB** (type=map, path=[20, 65], 7 field, 12 c-node)
- [ ] **Reserved FDB** (type=map, path=[20, 66], 5 field, 8 c-node)

#### Switch > QoS  (`roteros.jg`, 5 form)

- [ ] **Shaper** (type=map, path=[20, 77], 5 field, 8 c-node)
- [ ] **Ingress Port Policer** (type=map, path=[20, 83], 13 field, 16 c-node)
- [ ] **QoS Groups** (type=map, path=[20, 76], 9 field, 11 c-node)
- [ ] **QoS DSCP Map** (type=map, path=[20, 75], 6 field, 8 c-node)
- [ ] **Policer QoS Map** (type=map, path=[20, 84], 7 field, 10 c-node)

#### Switch > ACL  (`roteros.jg`, 2 form)

- [ ] **ACL** (type=map, path=[20, 80], 111 field, 141 c-node)
- [ ] **Policer** (type=map, path=[20, 82], 26 field, 32 c-node)

### Group: System

#### System > GPS  (`gps.jg`, 1 form)

- [ ] **GPS** (type=item, path=[58, 1], 23 field, 33 c-node)

#### System > Ports  (`roteros.jg`, 2 form)

- [ ] **Ports** (type=map, path=[52, 1], 9 field, 14 c-node)
- [ ] **Remote Access** (type=map, path=[83, 1], 13 field, 21 c-node)

#### System > Special Login  (`roteros.jg`, 1 form)

- [ ] **Special Login** (type=map, path=[48, 4], 2 field, 3 c-node)

#### System > Identity  (`roteros.jg`, 1 form)

- [ ] **Identity** (type=item, path=[24, 1], 2 field, 2 c-node)

#### System > Regulatory  (`roteros.jg`, 1 form)

- [ ] **Regulatory** (type=item, path=[24, 38], 1 field, 1 c-node)

#### System > Note  (`roteros.jg`, 1 form)

- [ ] **System Note** (type=item, path=[24, 33], 3 field, 3 c-node)

#### System > Clock  (`roteros.jg`, 2 form)

- [ ] **Clock** (type=item, path=[24, 0], 10 field, 14 c-node)
- [ ] **Timezone** (type=map, path=[24, 7], 1 field, 1 c-node)

#### System > Resources  (`roteros.jg`, 5 form)

- [ ] **Resources** (type=item, path=[24, 2], 20 field, 31 c-node)
- [ ] **Hardware** (type=map, path=[6, 2], 20 field, 27 c-node)
- [ ] **CPU** (type=map, path=[24, 2], 4 field, 5 c-node)
- [ ] **IRQ** (type=map, path=[20, 57], 8 field, 11 c-node)
- [ ] **RPS** (type=map, path=[20, 58], 1 field, 2 c-node)

#### System > License  (`roteros.jg`, 3 form)

- [ ] **License** (type=item, path=[65], 8 field, 18 c-node)
- [ ] **License** (type=item, path=[65], 5 field, 7 c-node)
- [ ] **Renew License** (type=action, path=[65], 4 field, 2 c-node)

#### System > Packages  (`roteros.jg`, 6 form)

- [ ] **Packages** (type=map, path=[24, 23], 8 field, 21 c-node)
- [ ] **Check Installation** (type=action, path=[24, 23], 1 field, 1 c-node)
- [ ] **Check For Updates** (type=item, path=[24, 24], 9 field, 26 c-node)
- [ ] **Local Update Packages** (type=map, path=[72, 3], 8 field, 12 c-node)
- [ ] **Local Package Sources** (type=map, path=[72, 2], 4 field, 6 c-node)
- [ ] **Mirror** (type=item, path=[72, 4], 9 field, 13 c-node)

#### System > Logging  (`roteros.jg`, 4 form)

- [ ] **Rules** (type=map, path=[3, 2], 4 field, 9 c-node)
- [ ] **Actions** (type=map, path=[3, 1], 28 field, 19 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 3], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 5], 1 field, 1 c-node)

#### System > History  (`roteros.jg`, 1 form)

- [ ] **History** (type=map, path=[17], 8 field, 10 c-node)

#### System > Console  (`roteros.jg`, 3 form)

- [ ] **Console** (type=map, path=[24, 15], 6 field, 12 c-node)
- [ ] **Screen** (type=item, path=[24, 16], 2 field, 2 c-node)
- [ ] **Console** (type=map, path=[24, 15], 5 field, 7 c-node)

#### System > Scripts  (`roteros.jg`, 3 form)

- [ ] **Scripts** (type=map, path=[48, 101], 7 field, 13 c-node)
- [ ] **Jobs** (type=map, path=[48, 102], 6 field, 6 c-node)
- [ ] **Environment** (type=map, path=[48, 8], 3 field, 4 c-node)

#### System > Scheduler  (`roteros.jg`, 1 form)

- [ ] **Scheduler** (type=map, path=[48, 3], 11 field, 18 c-node)

#### System > Watchdog  (`roteros.jg`, 1 form)

- [ ] **Watchdog** (type=item, path=[129, 1], 11 field, 18 c-node)

#### System > Health  (`roteros.jg`, 3 form)

- [ ] **System Health** (type=map, path=[24, 29], 9 field, 10 c-node)
- [ ] **Settings** (type=item, path=[24, 14], 17 field, 32 c-node)
- [ ] **System Health** (type=item, path=[24, 14], 12 field, 21 c-node)

#### System > Reboot  (`roteros.jg`, 1 form)

- [ ] **Reboot** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Shutdown  (`roteros.jg`, 1 form)

- [ ] **Shutdown** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Reset Configuration  (`roteros.jg`, 2 form)

- [ ] **Reset Configuration** (type=doit, path=[24], 7 field, 11 c-node)
- [ ] **Default Configuration** (type=item, path=[24, 8], 1 field, 1 c-node)

#### System > Users  (`roteros.jg`, 10 form)

- [ ] **(tanpa judul)** (type=map, path=[13, 3], 3 field, 3 c-node)
- [ ] **Users** (type=map, path=[13, 1], 13 field, 25 c-node)
- [ ] **Change Password** (type=item, path=[13, 1], 3 field, 3 c-node)
- [ ] **Settings** (type=item, path=[13, 9], 2 field, 2 c-node)
- [ ] **AAA** (type=item, path=[13, 5], 5 field, 6 c-node)
- [ ] **Groups** (type=map, path=[13, 2], 4 field, 6 c-node)
- [ ] **Skins** (type=map, path=[13, 8], 1 field, 1 c-node)
- [ ] **SSH Keys** (type=map, path=[8, 1], 13 field, 23 c-node)
- [ ] **SSH Private Keys** (type=map, path=[8, 3], 9 field, 15 c-node)
- [ ] **Active Users** (type=map, path=[13, 4], 11 field, 12 c-node)

#### System > Password  (`roteros.jg`, 2 form)

- [ ] **Change** (type=doit, path=[13, 1], 3 field, 3 c-node)
- [ ] **Change Now** (type=doit, path=[13, 1], 3 field, 5 c-node)

#### System > Certificates  (`roteros.jg`, 13 form)

- [ ] **Certificates** (type=map, path=[19, 1], 59 field, 100 c-node)
- [ ] **Create Cert. Request** (type=action, path=[19, 1], 5 field, 1 c-node)
- [ ] **Sign** (type=action, path=[19, 1], 4 field, 1 c-node)
- [ ] **Sign via SCEP** (type=doit, path=[19, 1], 3 field, 3 c-node)
- [ ] **Add ACME Certificate** (type=doit, path=[19, 1], 5 field, 5 c-node)
- [ ] **Export** (type=doit, path=[19, 1], 4 field, 4 c-node)
- [ ] **Settings** (type=item, path=[19, 13], 6 field, 12 c-node)
- [ ] **SCEP Servers** (type=map, path=[19, 4], 5 field, 7 c-node)
- [ ] **SCEP RA** (type=map, path=[19, 11], 14 field, 19 c-node)
- [ ] **Requests** (type=map, path=[19, 5], 14 field, 19 c-node)
- [ ] **OTP** (type=map, path=[19, 6], 5 field, 6 c-node)
- [ ] **CRL** (type=map, path=[19, 12], 9 field, 16 c-node)
- [ ] **Built In CA** (type=map, path=[19, 15], 36 field, 58 c-node)

#### System > Disks  (`roteros.jg`, 9 form)

- [ ] **Disks** (type=map, path=[79, 1], 146 field, 163 c-node)
- [ ] **Settings** (type=item, path=[79, 5], 5 field, 5 c-node)
- [ ] **Format Drive** (type=query, path=[79, 1], 5 field, 1 c-node)
- [ ] **Check File System** (type=query, path=[79, 1], 2 field, 1 c-node)
- [ ] **Repair File System** (type=query, path=[79, 1], 2 field, 1 c-node)
- [ ] **Smart Info** (type=query, path=[79, 1], 2 field, 1 c-node)
- [ ] **Copy** (type=query, path=[79, 1], 6 field, 1 c-node)
- [ ] **NVMe Discover** (type=query, path=[79, 1], 4 field, 1 c-node)
- [ ] **Test Disks** (type=query, path=[79, 6], 21 field, 17 c-node)

#### System > LEDs  (`roteros.jg`, 3 form)

- [ ] **Triggers** (type=map, path=[118, 2], 7 field, 13 c-node)
- [ ] **Settings** (type=item, path=[118, 3], 1 field, 1 c-node)
- [ ] **LEDs** (type=map, path=[118, 1], 1 field, 1 c-node)

#### System > RouterBOARD  (`roteros.jg`, 12 form)

- [ ] **RouterBOARD** (type=item, path=[24, 17], 9 field, 14 c-node)
- [ ] **Settings** (type=item, path=[24, 17], 23 field, 41 c-node)
- [ ] **PoE Settings** (type=item, path=[24, 21], 2 field, 3 c-node)
- [ ] **USB** (type=item, path=[24, 22], 3 field, 7 c-node)
- [ ] **USB Power Reset** (type=doit, path=[24, 22], 2 field, 4 c-node)
- [ ] **Mode Button** (type=item, path=[24, 26], 4 field, 5 c-node)
- [ ] **Reset Button** (type=item, path=[24, 30], 4 field, 5 c-node)
- [ ] **CPU Frequency** (type=map, path=[24, 20], 1 field, 1 c-node)
- [ ] **Mem Data Rate** (type=map, path=[24, 19], 1 field, 1 c-node)
- [ ] **Boot Devices** (type=map, path=[24, 18], 1 field, 1 c-node)
- [ ] **SIM Slots** (type=map, path=[20, 108], 1 field, 1 c-node)
- [ ] **SIM Links** (type=map, path=[20, 131], 1 field, 1 c-node)

#### System > SwOS  (`roteros.jg`, 2 form)

- [ ] **SwOS** (type=item, path=[24, 27], 11 field, 25 c-node)
- [ ] **Upgrade** (type=action, path=[24, 27], 2 field, 3 c-node)

#### System > NTP Client  (`roteros.jg`, 3 form)

- [ ] **NTP Client** (type=item, path=[47, 1], 9 field, 12 c-node)
- [ ] **Servers** (type=map, path=[47, 2], 6 field, 11 c-node)
- [ ] **Peers** (type=query, path=[47, 1], 12 field, 12 c-node)

#### System > NTP Server  (`roteros.jg`, 2 form)

- [ ] **NTP Server** (type=item, path=[47, 1], 9 field, 17 c-node)
- [ ] **Keys** (type=map, path=[47, 3], 2 field, 2 c-node)

#### System > PTP  (`roteros.jg`, 3 form)

- [ ] **PTP** (type=map, path=[137, 1], 20 field, 29 c-node)
- [ ] **Port** (type=map, path=[137, 2], 13 field, 16 c-node)
- [ ] **Status** (type=map, path=[137, 3], 6 field, 6 c-node)

#### System > CMR Client  (`roteros.jg`, 2 form)

- [ ] **CMR Client** (type=item, path=[153, 7], 11 field, 22 c-node)
- [ ] **Push Button** (type=action, path=[153, 7], 5 field, 5 c-node)

#### System > Figman  (`roteros.jg`, 8 form)

- [ ] **Connect** (type=map, path=[153, 2], 9 field, 12 c-node)
- [ ] **Generate ID** (type=item, path=[153, 2], 1 field, 1 c-node)
- [ ] **Peer** (type=map, path=[153, 3], 13 field, 16 c-node)
- [ ] **Stats** (type=action, path=[153, 3], 5 field, 4 c-node)
- [ ] **Store** (type=map, path=[153, 1], 3 field, 4 c-node)
- [ ] **Local** (type=map, path=[153, 4], 17 field, 19 c-node)
- [ ] **Remote** (type=map, path=[153, 5], 18 field, 21 c-node)
- [ ] **Accept** (type=map, path=[153, 6], 9 field, 10 c-node)

#### System > Device Mode  (`roteros.jg`, 3 form)

- [ ] **Device Mode** (type=item, path=[24, 31], 24 field, 48 c-node)
- [ ] **Update** (type=action, path=[24, 31], 24 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[24, 36], 1 field, 1 c-node)

#### System > Keymat Provider  (`secure.jg`, 4 form)

- [ ] **Keymat Provider** (type=map, path=[85, 16], 12 field, 18 c-node)
- [ ] **Get Status** (type=action, path=[85, 16], 13 field, 11 c-node)
- [ ] **Get Key** (type=doit, path=[85, 16], 6 field, 8 c-node)
- [ ] **Get Key With IDs** (type=doit, path=[85, 16], 5 field, 7 c-node)

#### System > UPS  (`ups.jg`, 2 form)

- [ ] **UPS** (type=map, path=[54, 1], 27 field, 36 c-node)
- [ ] **USB Port** (type=map, path=[54, 2], 1 field, 1 c-node)

### Group: Tools

#### Tools > IP Scan  (`advtool.jg`, 1 form)

- [ ] **IP Scan** (type=query, path=[101, 1], 10 field, 7 c-node)

#### Tools > Ping Speed  (`advtool.jg`, 1 form)

- [ ] **Ping Speed** (type=action, path=[77], 6 field, 2 c-node)

#### Tools > Flood Ping  (`advtool.jg`, 1 form)

- [ ] **Flood Ping** (type=action, path=[38], 10 field, 5 c-node)

#### Tools > Netwatch  (`advtool.jg`, 1 form)

- [ ] **Netwatch** (type=map, path=[51, 1], 54 field, 123 c-node)

#### Tools > SMS  (`advtool.jg`, 3 form)

- [ ] **SMS** (type=item, path=[20, 125], 8 field, 14 c-node)
- [ ] **Inbox** (type=map, path=[20, 125], 3 field, 3 c-node)
- [ ] **Send SMS** (type=doit, path=[20, 125], 9 field, 13 c-node)

#### Tools > WoL  (`advtool.jg`, 1 form)

- [ ] **Wake on LAN** (type=doit, path=[82], 2 field, 2 c-node)

#### Tools > Netinstall  (`netinstaller.jg`, 5 form)

- [ ] **Netinstall** (type=map, path=[152, 1], 20 field, 30 c-node)
- [ ] **Settings** (type=item, path=[152, 4], 1 field, 1 c-node)
- [ ] **Cache** (type=map, path=[152, 2], 6 field, 8 c-node)
- [ ] **Devices** (type=map, path=[152, 3], 13 field, 23 c-node)
- [ ] **Install** (type=doit, path=[152, 3], 4 field, 5 c-node)

#### Tools > Ping  (`roteros.jg`, 1 form)

- [ ] **Ping** (type=query, path=[22], 24 field, 11 c-node)

#### Tools > Traceroute  (`roteros.jg`, 1 form)

- [ ] **Traceroute** (type=query, path=[26], 29 field, 19 c-node)

#### Tools > Profile  (`roteros.jg`, 1 form)

- [ ] **Profile** (type=query, path=[49], 4 field, 3 c-node)

#### Tools > Bandwidth Test  (`roteros.jg`, 1 form)

- [ ] **Bandwidth Test** (type=action, path=[29], 26 field, 25 c-node)

#### Tools > BTest Server  (`roteros.jg`, 2 form)

- [ ] **BTest Server Settings** (type=item, path=[29, 1], 8 field, 8 c-node)
- [ ] **Sessions** (type=map, path=[29, 1], 5 field, 6 c-node)

#### Tools > Traffic Monitor  (`roteros.jg`, 1 form)

- [ ] **Traffic Monitor** (type=map, path=[20, 49], 6 field, 8 c-node)

#### Tools > Packet Sniffer  (`roteros.jg`, 6 form)

- [ ] **Packet Sniffer Settings** (type=item, path=[45, 1], 62 field, 70 c-node)
- [ ] **Packets** (type=map, path=[45, 6], 27 field, 33 c-node)
- [ ] **Connections** (type=map, path=[45, 4], 9 field, 12 c-node)
- [ ] **Hosts** (type=map, path=[45, 3], 7 field, 10 c-node)
- [ ] **Protocols** (type=map, path=[45, 2], 6 field, 6 c-node)
- [ ] **Quick** (type=query, path=[45, 1], 84 field, 36 c-node)

#### Tools > Traffic Generator  (`roteros.jg`, 7 form)

- [ ] **Traffic Generator** (type=item, path=[119, 1], 14 field, 32 c-node)
- [ ] **Inject Pcap** (type=action, path=[119, 1], 8 field, 3 c-node)
- [ ] **Quick Start** (type=query, path=[119, 1], 22 field, 20 c-node)
- [ ] **Ports** (type=map, path=[119, 8], 3 field, 6 c-node)
- [ ] **Packet Templates** (type=map, path=[119, 9], 73 field, 171 c-node)
- [ ] **Raw Packet Templates** (type=map, path=[119, 6], 17 field, 31 c-node)
- [ ] **Streams** (type=map, path=[119, 2], 10 field, 12 c-node)

#### Tools > Traffic Generator Stats  (`roteros.jg`, 4 form)

- [ ] **Streams** (type=map, path=[119, 4], 17 field, 23 c-node)
- [ ] **Latency Distribution** (type=query, path=[119, 7], 7 field, 3 c-node)
- [ ] **Ports** (type=map, path=[119, 5], 21 field, 29 c-node)
- [ ] **Raw** (type=map, path=[119, 3], 19 field, 27 c-node)

#### Tools > Torch  (`roteros.jg`, 1 form)

- [ ] **Torch** (type=query, path=[45, 5], 42 field, 18 c-node)

#### Tools > Telnet  (`roteros.jg`, 1 form)

- [ ] **Telnet** (type=termopen, path=-, 10 field, 4 c-node)

#### Tools > MAC Server  (`roteros.jg`, 4 form)

- [ ] **Active Sessions** (type=map, path=[15, 2], 3 field, 3 c-node)
- [ ] **MAC Telnet Server** (type=item, path=[15, 1], 1 field, 1 c-node)
- [ ] **MAC WinBox Server** (type=item, path=[2, 1], 1 field, 1 c-node)
- [ ] **MAC Ping Server** (type=item, path=[18], 1 field, 1 c-node)

#### Tools > Graphing  (`roteros.jg`, 7 form)

- [ ] **Interface Rules** (type=map, path=[25, 3], 4 field, 6 c-node)
- [ ] **Graphing Settings** (type=item, path=[25, 10], 2 field, 2 c-node)
- [ ] **Queue Rules** (type=map, path=[25, 2], 5 field, 7 c-node)
- [ ] **Resource Rules** (type=map, path=[25, 5], 3 field, 5 c-node)
- [ ] **Interface Graphs** (type=map, path=[25, 4], 5 field, 10 c-node)
- [ ] **Queue Graphs** (type=map, path=[25, 1], 5 field, 10 c-node)
- [ ] **Resource Graphs** (type=map, path=[25, 6], 14 field, 25 c-node)

#### Tools > Email  (`roteros.jg`, 2 form)

- [ ] **Email Settings** (type=item, path=[40], 13 field, 16 c-node)
- [ ] **Send Email** (type=doit, path=[40], 15 field, 25 c-node)

#### Tools > RoMON  (`roteros.jg`, 4 form)

- [ ] **RoMON** (type=item, path=[127, 2], 4 field, 7 c-node)
- [ ] **Ports** (type=map, path=[127, 1], 4 field, 12 c-node)
- [ ] **Discovery** (type=query, path=[127, 4], 10 field, 11 c-node)
- [ ] **Ping** (type=query, path=[127, 2], 13 field, 5 c-node)

#### Tools > Speed Test  (`roteros.jg`, 1 form)

- [ ] **Speed Test** (type=action, path=[29, 2], 14 field, 11 c-node)

#### Tools > Apptraffic  (`roteros.jg`, 3 form)

- [ ] **Applications** (type=map, path=[117, 1], 26 field, 33 c-node)
- [ ] **Configuration** (type=item, path=[117, 2], 1 field, 1 c-node)
- [ ] **Categories** (type=map, path=[117, 3], 25 field, 31 c-node)

### Group: Wireless

#### Wireless > Wireless  (`wlan6.jg`, 50 form)

- [ ] **WiFi Interfaces** (type=map, path=-, 16 field, 30 c-node)
- [ ] **CAP** (type=item, path=[88, 24], 12 field, 20 c-node)
- [ ] **Wireless** (type=map, path=-, 4 field, 9 c-node)
- [ ] **Wireless (Hardware)** (type=map, path=-, 149 field, 219 c-node)
- [ ] **Wireless (Atheros AR5212)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5211)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Prism)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5213)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5413)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros 11N)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9271)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9300)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR92xx)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9888)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (IPQ4019)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (QCA9984)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (QCA9888)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Virtual** (type=map, path=-, 56 field, 48 c-node)
- [ ] **WDS** (type=map, path=-, 4 field, 5 c-node)
- [ ] **WPS Client** (type=action, path=[88, 30], 10 field, 9 c-node)
- [ ] **Setup Repeater** (type=action, path=[88, 30], 6 field, 3 c-node)
- [ ] **Scanner** (type=query, path=[88, 6], 18 field, 17 c-node)
- [ ] **Freq. Usage** (type=query, path=[88, 8], 4 field, 3 c-node)
- [ ] **Spectral Scan** (type=query, path=[88, 18], 6 field, 3 c-node)
- [ ] **Alignment** (type=query, path=[88, 5], 11 field, 10 c-node)
- [ ] **Wireless Alignment Settings** (type=item, path=[88, 5], 9 field, 10 c-node)
- [ ] **Wireless Sniffer** (type=action, path=[88, 9], 13 field, 18 c-node)
- [ ] **Wireless Sniffer Settings** (type=item, path=[88, 9], 10 field, 15 c-node)
- [ ] **Wireless Sniffed Packets** (type=map, path=[88, 9], 9 field, 9 c-node)
- [ ] **Wireless Snooper** (type=query, path=[88, 10], 12 field, 24 c-node)
- [ ] **Wireless Frequency** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless Network** (type=map, path=-, 24 field, 29 c-node)
- [ ] **Wireless Station** (type=map, path=-, 29 field, 36 c-node)
- [ ] **Wireless Snooper Settings** (type=item, path=[88, 10], 3 field, 4 c-node)
- [ ] **W60G** (type=map, path=-, 24 field, 46 c-node)
- [ ] **Align** (type=action, path=[88, 29], 13 field, 22 c-node)
- [ ] **W60G Scanner** (type=query, path=[88, 33], 7 field, 6 c-node)
- [ ] **W60G Station** (type=map, path=-, 9 field, 14 c-node)
- [ ] **Nstreme Dual** (type=map, path=-, 40 field, 54 c-node)
- [ ] **Access List** (type=map, path=[88, 2], 18 field, 26 c-node)
- [ ] **Registration** (type=map, path=[88, 1], 58 field, 92 c-node)
- [ ] **Connect List** (type=map, path=[88, 15], 9 field, 13 c-node)
- [ ] **Security Profiles** (type=map, path=[88, 14], 36 field, 75 c-node)
- [ ] **Channels** (type=map, path=[88, 22], 6 field, 9 c-node)
- [ ] **Interworking Profiles** (type=map, path=[88, 25], 44 field, 61 c-node)
- [ ] **Channel Lists** (type=map, path=[88, 23], 1 field, 1 c-node)
- [ ] **Countries** (type=map, path=[88, 27], 1 field, 1 c-node)
- [ ] **All Countries** (type=map, path=[88, 35], 1 field, 1 c-node)
- [ ] **Freq. Modes** (type=map, path=[88, 28], 1 field, 1 c-node)
- [ ] **Connect** (type=doit, path=[88, 6], 2 field, 2 c-node)

#### Wireless > CAPsMAN  (`wlan6.jg`, 17 form)

- [ ] **CAP Interface** (type=map, path=-, 75 field, 165 c-node)
- [ ] **Manager** (type=item, path=[88, 155], 8 field, 12 c-node)
- [ ] **AAA** (type=item, path=[88, 162], 5 field, 5 c-node)
- [ ] **Provisioning** (type=map, path=[88, 154], 10 field, 17 c-node)
- [ ] **Configurations** (type=map, path=[88, 152], 61 field, 144 c-node)
- [ ] **Channels** (type=map, path=[88, 157], 11 field, 23 c-node)
- [ ] **Datapaths** (type=map, path=[88, 160], 13 field, 32 c-node)
- [ ] **Security Cfg.** (type=map, path=[88, 150], 11 field, 22 c-node)
- [ ] **Access List** (type=map, path=[88, 161], 17 field, 40 c-node)
- [ ] **Rates** (type=map, path=[88, 164], 7 field, 16 c-node)
- [ ] **Remote CAP** (type=map, path=[88, 158], 11 field, 16 c-node)
- [ ] **Set Identity** (type=doit, path=[88, 158], 2 field, 2 c-node)
- [ ] **Radio** (type=map, path=[88, 159], 6 field, 7 c-node)
- [ ] **Registration Table** (type=map, path=[88, 156], 15 field, 23 c-node)
- [ ] **Load Balancing Group** (type=map, path=[88, 163], 1 field, 1 c-node)
- [ ] **CAPs Manager Interfaces** (type=map, path=[88, 165], 2 field, 5 c-node)
- [ ] **CAPs Scanner** (type=query, path=[88, 153], 16 field, 15 c-node)

### Group: (top-level, tanpa group)

#### (top-level, tanpa group) > Container  (`container.jg`, 10 form)

- [ ] **Container** (type=map, path=[146, 1], 108 field, 161 c-node)
- [ ] **Repull** (type=doit, path=[146], 4 field, 11 c-node)
- [ ] **Save** (type=doit, path=[146], 5 field, 9 c-node)
- [ ] **Config** (type=item, path=[146, 5], 13 field, 17 c-node)
- [ ] **Mounts** (type=map, path=[146, 4], 5 field, 11 c-node)
- [ ] **(tanpa judul)** (type=map, path=[146, 8], 1 field, 1 c-node)
- [ ] **Envs** (type=map, path=[146, 3], 3 field, 5 c-node)
- [ ] **(tanpa judul)** (type=map, path=[146, 7], 1 field, 1 c-node)
- [ ] **Log** (type=map, path=[146, 6], 3 field, 3 c-node)
- [ ] **Layers** (type=map, path=[146, 9], 6 field, 8 c-node)

#### (top-level, tanpa group) > App  (`container.jg`, 6 form)

- [ ] **App** (type=map, path=[159, 1], 82 field, 143 c-node)
- [ ] **Setup** (type=setup, path=[159, 2], 4 field, 15 c-node)
- [ ] **Settings** (type=item, path=[159, 2], 25 field, 46 c-node)
- [ ] **Network** (type=map, path=[159, 3], 11 field, 15 c-node)
- [ ] **(tanpa judul)** (type=map, path=[159, 5], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[159, 6], 1 field, 1 c-node)

#### (top-level, tanpa group) > 6to4  (`ipv6.jg`, 3 form)

- [ ] **6to4 Tunnel** (type=map, path=-, 12 field, 20 c-node)
- [ ] **IPIPv6 Tunnel** (type=map, path=-, 11 field, 17 c-node)
- [ ] **EoIPv6 Tunnel** (type=map, path=-, 19 field, 27 c-node)

#### (top-level, tanpa group) > gre6  (`ipv6.jg`, 1 form)

- [ ] **GRE6 Tunnel** (type=map, path=-, 10 field, 16 c-node)

#### (top-level, tanpa group) > OpenFlow  (`oflow.jg`, 5 form)

- [ ] **Switches** (type=map, path=[125, 1], 14 field, 20 c-node)
- [ ] **Flows** (type=map, path=[125, 3], 9 field, 11 c-node)
- [ ] **Ports** (type=map, path=[125, 2], 7 field, 12 c-node)
- [ ] **Groups** (type=map, path=[125, 4], 10 field, 11 c-node)
- [ ] **Meters** (type=map, path=[125, 5], 7 field, 8 c-node)

#### (top-level, tanpa group) > PPP  (`ppp.jg`, 29 form)

- [ ] **Interface** (type=map, path=-, 13 field, 17 c-node)
- [ ] **PPP Server** (type=map, path=-, 12 field, 19 c-node)
- [ ] **PPP Client** (type=map, path=-, 25 field, 43 c-node)
- [ ] **PPP Scanner** (type=query, path=[27, 2], 8 field, 7 c-node)
- [ ] **PPP Info** (type=action, path=[27, 2], 22 field, 29 c-node)
- [ ] **PPTP Server** (type=item, path=[27, 21], 7 field, 7 c-node)
- [ ] **PPTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **PPTP Client** (type=map, path=-, 15 field, 25 c-node)
- [ ] **SSTP Server** (type=item, path=[27, 61], 13 field, 14 c-node)
- [ ] **SSTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **SSTP Client** (type=map, path=-, 24 field, 34 c-node)
- [ ] **L2TP Server** (type=item, path=[27, 31], 19 field, 25 c-node)
- [ ] **L2TP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **L2TP Client** (type=map, path=-, 23 field, 39 c-node)
- [ ] **Export .ovpn** (type=action, path=[27, 53], 9 field, 1 c-node)
- [ ] **OVPN Server Binding** (type=map, path=-, 2 field, 6 c-node)
- [ ] **OVPN Client** (type=map, path=-, 21 field, 31 c-node)
- [ ] **Import .ovpn** (type=action, path=[27, 53], 7 field, 1 c-node)
- [ ] **PPPoE Server Binding** (type=map, path=-, 6 field, 10 c-node)
- [ ] **PPPoE Client** (type=map, path=-, 22 field, 37 c-node)
- [ ] **PPPoE Scan** (type=query, path=[27, 15], 4 field, 3 c-node)
- [ ] **PPPoE Servers** (type=map, path=[27, 12], 14 field, 19 c-node)
- [ ] **OVPN Servers** (type=map, path=[27, 54], 23 field, 26 c-node)
- [ ] **Secrets** (type=map, path=[27, 101], 18 field, 26 c-node)
- [ ] **PPP Authentication & Accounting** (type=item, path=[27, 104], 5 field, 6 c-node)
- [ ] **Profiles** (type=map, path=[27, 102], 59 field, 82 c-node)
- [ ] **Active Connections** (type=map, path=[27, 103], 11 field, 14 c-node)
- [ ] **L2TP Ethernet** (type=map, path=-, 33 field, 46 c-node)
- [ ] **L2TP Secrets** (type=map, path=[27, 33], 3 field, 5 c-node)

#### (top-level, tanpa group) > Quick Set  (`roteros.jg`, 26 form)

- [ ] **CPE** (type=item, path=[120, 1], 77 field, 149 c-node)
- [ ] **PTP Bridge AP** (type=item, path=[120, 3], 52 field, 102 c-node)
- [ ] **PTP Bridge CPE** (type=item, path=[120, 9], 50 field, 85 c-node)
- [ ] **WISP AP** (type=item, path=[120, 2], 91 field, 193 c-node)
- [ ] **Home AP** (type=item, path=[120, 4], 76 field, 155 c-node)
- [ ] **Home AP** (type=item, path=[120, 17], 62 field, 135 c-node)
- [ ] **Home AP Dual** (type=item, path=[120, 7], 82 field, 171 c-node)
- [ ] **Home AP Dual** (type=item, path=[120, 15], 63 field, 140 c-node)
- [ ] **Home Mesh** (type=item, path=[120, 13], 64 field, 141 c-node)
- [ ] **LTE** (type=item, path=[120, 5], 51 field, 121 c-node)
- [ ] **LTE AP** (type=item, path=[120, 10], 87 field, 167 c-node)
- [ ] **LTE AP** (type=item, path=[120, 19], 73 field, 147 c-node)
- [ ] **LTE AP Dual** (type=item, path=[120, 11], 93 field, 183 c-node)
- [ ] **LTE AP Dual** (type=item, path=[120, 16], 74 field, 152 c-node)
- [ ] **LTE Mesh** (type=item, path=[120, 18], 75 field, 153 c-node)
- [ ] **W60G** (type=item, path=[120, 12], 20 field, 49 c-node)
- [ ] **Ethernet** (type=item, path=[120, 6], 42 field, 106 c-node)
- [ ] **CAP** (type=item, path=[120, 14], 15 field, 41 c-node)
- [ ] **CPE Connect** (type=doit, path=[120, 1], 6 field, 6 c-node)
- [ ] **PTP Connect** (type=doit, path=[120, 9], 6 field, 6 c-node)
- [ ] **Copy To ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Remove From ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Upgrade** (type=doit, path=[24, 24], 0 field, 0 c-node)
- [ ] **Countries** (type=map, path=[88, 27], 1 field, 1 c-node)
- [ ] **Countries** (type=map, path=[138, 6], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[120, 104], 1 field, 1 c-node)

#### (top-level, tanpa group) > Port Mapping  (`roteros.jg`, 1 form)

- [ ] **Port Mapping** (type=map, path=[120, 105], 5 field, 6 c-node)

#### (top-level, tanpa group) > Interfaces  (`roteros.jg`, 36 form)

- [ ] **Interface** (type=map, path=[20, 0], 35 field, 61 c-node)
- [ ] **Detect Internet State** (type=map, path=[132, 2], 2 field, 2 c-node)
- [ ] **Detect Internet** (type=item, path=[132, 1], 5 field, 6 c-node)
- [ ] **Interface Lists** (type=map, path=[20, 90], 3 field, 7 c-node)
- [ ] **Interface List** (type=map, path=[20, 91], 2 field, 7 c-node)
- [ ] **Ethernet** (type=map, path=-, 193 field, 318 c-node)
- [ ] **PWR** (type=map, path=-, 125 field, 193 c-node)
- [ ] **Power Cycle** (type=doit, path=[20, 0], 2 field, 4 c-node)
- [ ] **Cable Test** (type=action, path=[20, 0], 4 field, 6 c-node)
- [ ] **EoIP Tunnel** (type=map, path=-, 22 field, 31 c-node)
- [ ] **IP Tunnel** (type=map, path=-, 13 field, 19 c-node)
- [ ] **GRE Tunnel** (type=map, path=-, 13 field, 20 c-node)
- [ ] **VLAN** (type=map, path=-, 17 field, 23 c-node)
- [ ] **VXLAN** (type=map, path=-, 32 field, 42 c-node)
- [ ] **VTEP** (type=map, path=[20, 104], 4 field, 7 c-node)
- [ ] **FDB** (type=map, path=[20, 113], 4 field, 5 c-node)
- [ ] **VRRP** (type=map, path=-, 22 field, 32 c-node)
- [ ] **VETH** (type=map, path=-, 7 field, 10 c-node)
- [ ] **MACsec** (type=map, path=-, 9 field, 13 c-node)
- [ ] **Profiles** (type=map, path=[130, 6], 2 field, 3 c-node)
- [ ] **MACVLAN** (type=map, path=-, 5 field, 7 c-node)
- [ ] **Bonding** (type=map, path=-, 30 field, 41 c-node)
- [ ] **Monitor Slaves** (type=query, path=[20, 109], 10 field, 9 c-node)
- [ ] **Loopback** (type=map, path=-, 0 field, 0 c-node)
- [ ] **VRF** (type=map, path=-, 0 field, 0 c-node)
- [ ] **LTE** (type=map, path=-, 76 field, 213 c-node)
- [ ] **LTE Firmware Upgrade** (type=action, path=[20, 61], 6 field, 4 c-node)
- [ ] **LTE Cell Monitor** (type=query, path=[20, 61], 12 field, 10 c-node)
- [ ] **LTE APNs** (type=map, path=[20, 102], 15 field, 25 c-node)
- [ ] **LTE Scanner** (type=query, path=[20, 61], 8 field, 7 c-node)
- [ ] **LTE Bands** (type=map, path=[20, 85], 1 field, 1 c-node)
- [ ] **NR Bands** (type=map, path=[20, 103], 1 field, 1 c-node)
- [ ] **LTE Network Modes** (type=map, path=[20, 105], 1 field, 1 c-node)
- [ ] **Modem** (type=item, path=[20, 107], 7 field, 15 c-node)
- [ ] **Antenna Scan** (type=action, path=[20, 106], 2 field, 3 c-node)
- [ ] **PWR Configure** (type=doit, path=[20, 0], 6 field, 7 c-node)

#### (top-level, tanpa group) > LTE eSIM  (`roteros.jg`, 5 form)

- [ ] **LTE eSIM** (type=map, path=[20, 128], 6 field, 10 c-node)
- [ ] **Set Nickname** (type=doit, path=[20, 61], 2 field, 2 c-node)
- [ ] **Refresh Profile List** (type=doit, path=[20, 61], 1 field, 1 c-node)
- [ ] **Provision** (type=action, path=[20, 61], 9 field, 4 c-node)
- [ ] **eSIM ID** (type=action, path=[20, 61], 2 field, 1 c-node)

#### (top-level, tanpa group) > Bridge  (`roteros.jg`, 13 form)

- [ ] **Bridge** (type=map, path=-, 88 field, 111 c-node)
- [ ] **Settings** (type=item, path=[20, 17], 9 field, 13 c-node)
- [ ] **Ports** (type=map, path=[16, 2], 72 field, 59 c-node)
- [ ] **VLANs** (type=map, path=[16, 13], 7 field, 21 c-node)
- [ ] **MSTIs** (type=map, path=[16, 11], 15 field, 15 c-node)
- [ ] **Port MST Overrides** (type=map, path=[16, 12], 29 field, 13 c-node)
- [ ] **MVRP Attributes** (type=map, path=[16, 14], 6 field, 6 c-node)
- [ ] **Filters** (type=map, path=[20, 31], 167 field, 204 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 30], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 29], 167 field, 204 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 28], 1 field, 1 c-node)
- [ ] **Hosts** (type=map, path=[16, 3], 16 field, 20 c-node)
- [ ] **MDB** (type=map, path=[16, 9], 6 field, 12 c-node)

#### (top-level, tanpa group) > Mesh  (`roteros.jg`, 4 form)

- [ ] **Mesh** (type=map, path=-, 17 field, 21 c-node)
- [ ] **Mesh Traceroute** (type=query, path=[135, 8], 6 field, 3 c-node)
- [ ] **Ports** (type=map, path=[135, 6], 8 field, 14 c-node)
- [ ] **FDB** (type=map, path=[135, 7], 10 field, 11 c-node)

#### (top-level, tanpa group) > Marks  (`roteros.jg`, 2 form)

- [ ] **Flow Mark** (type=map, path=[20, 13], 1 field, 1 c-node)
- [ ] **Conn Mark** (type=map, path=[20, 14], 1 field, 1 c-node)

#### (top-level, tanpa group) > Dot1X  (`roteros.jg`, 4 form)

- [ ] **Client** (type=map, path=[130, 4], 7 field, 12 c-node)
- [ ] **Server** (type=map, path=[130, 2], 16 field, 25 c-node)
- [ ] **State** (type=map, path=[130, 1], 2 field, 2 c-node)
- [ ] **Active** (type=map, path=[130, 3], 6 field, 6 c-node)

#### (top-level, tanpa group) > Queues  (`roteros.jg`, 4 form)

- [ ] **Simple Queues** (type=map, path=[20, 9], 65 field, 129 c-node)
- [ ] **Interface Queues** (type=map, path=[20, 0], 4 field, 4 c-node)
- [ ] **Queue Tree** (type=map, path=[20, 12], 22 field, 38 c-node)
- [ ] **Queue Types** (type=map, path=[20, 10], 50 field, 7 c-node)

#### (top-level, tanpa group) > About  (`roteros.jg`, 1 form)

- [ ] **About** (type=item, path=[24, 2], 5 field, 7 c-node)

#### (top-level, tanpa group) > Files  (`roteros.jg`, 28 form)

- [ ] **File** (type=map, path=[72], 16 field, 39 c-node)
- [ ] **Text File** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Directory** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Store** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Package** (type=map, path=-, 3 field, 3 c-node)
- [ ] **Backup** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Script** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Support Info** (type=map, path=-, 0 field, 0 c-node)
- [ ] **SSH Key** (type=map, path=-, 0 field, 0 c-node)
- [ ] **File** (type=map, path=[72, 5], 16 field, 41 c-node)
- [ ] **Text File** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Directory** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Store** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Package** (type=map, path=-, 3 field, 3 c-node)
- [ ] **Backup** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Script** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Support Info** (type=map, path=-, 0 field, 0 c-node)
- [ ] **SSH Key** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Backup Config** (type=doit, path=[67], 4 field, 6 c-node)
- [ ] **Restore** (type=doit, path=[67], 3 field, 7 c-node)
- [ ] **Share** (type=action, path=[72], 5 field, 1 c-node)
- [ ] **Unshare** (type=doit, path=[72], 2 field, 6 c-node)
- [ ] **Cloud Backup** (type=map, path=[123, 2], 6 field, 8 c-node)
- [ ] **Upload Backup** (type=action, path=[123, 2], 7 field, 2 c-node)
- [ ] **Download Backup** (type=action, path=[123, 2], 5 field, 2 c-node)
- [ ] **Remove Backup** (type=action, path=[123, 2], 2 field, 1 c-node)
- [ ] **Sync** (type=map, path=[145, 1], 8 field, 14 c-node)
- [ ] **Rsync Daemon** (type=item, path=[145, 2], 1 field, 1 c-node)

#### (top-level, tanpa group) > Log  (`roteros.jg`, 1 form)

- [ ] **Log** (type=map, path=[3, 4], 4 field, 10 c-node)

#### (top-level, tanpa group) > RADIUS  (`roteros.jg`, 2 form)

- [ ] **RADIUS** (type=map, path=[5, 1], 25 field, 42 c-node)
- [ ] **Incoming** (type=item, path=[5, 3], 7 field, 10 c-node)

#### (top-level, tanpa group) > LCD  (`roteros.jg`, 5 form)

- [ ] **LCD** (type=item, path=[124, 1], 9 field, 15 c-node)
- [ ] **Pin** (type=item, path=[124, 1], 2 field, 2 c-node)
- [ ] **LCD Screen List** (type=map, path=[124, 2], 2 field, 4 c-node)
- [ ] **LCD Interface List** (type=map, path=[124, 3], 4 field, 9 c-node)
- [ ] **LCD Page List** (type=map, path=[124, 4], 1 field, 3 c-node)

#### (top-level, tanpa group) > New Terminal  (`roteros.jg`, 1 form)

- [ ] **Terminal** (type=alias, path=-, 0 field, 0 c-node)

#### (top-level, tanpa group) > Partition  (`roteros.jg`, 5 form)

- [ ] **Partitions** (type=map, path=[92, 1], 6 field, 9 c-node)
- [ ] **Repartition** (type=doit, path=[92, 1], 1 field, 1 c-node)
- [ ] **Copy To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Save Config To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Restore Config From** (type=action, path=[92, 1], 2 field, 1 c-node)

#### (top-level, tanpa group) > BTRFS  (`roteros.jg`, 7 form)

- [ ] **BTRFS** (type=map, path=[79, 7], 17 field, 33 c-node)
- [ ] **Add Device** (type=doit, path=[79, 7], 2 field, 2 c-node)
- [ ] **Remove Device** (type=doit, path=[79, 7], 2 field, 2 c-node)
- [ ] **Replace Device** (type=doit, path=[79, 7], 3 field, 3 c-node)
- [ ] **Balance Start** (type=doit, path=[79, 7], 4 field, 4 c-node)
- [ ] **Subvolume** (type=map, path=[79, 8], 26 field, 28 c-node)
- [ ] **Transfer** (type=map, path=[79, 9], 11 field, 12 c-node)

#### (top-level, tanpa group) > Make Supout.rif  (`roteros.jg`, 1 form)

- [ ] **Make it!** (type=action, path=[24, 25], 2 field, 1 c-node)

#### (top-level, tanpa group) > WireGuard  (`roteros.jg`, 4 form)

- [ ] **WireGuard** (type=map, path=-, 5 field, 8 c-node)
- [ ] **WG Export** (type=doit, path=[20, 110], 2 field, 2 c-node)
- [ ] **WG Import** (type=doit, path=[20, 110], 2 field, 6 c-node)
- [ ] **Peers** (type=map, path=[20, 110], 26 field, 38 c-node)

#### (top-level, tanpa group) > TR069  (`tr069.jg`, 1 form)

- [ ] **TR069 Client** (type=item, path=[131, 1], 13 field, 20 c-node)

#### (top-level, tanpa group) > User Manager  (`userman5.jg`, 17 form)

- [ ] **Routers** (type=map, path=[100, 3], 16 field, 28 c-node)
- [ ] **Settings** (type=item, path=[100, 1], 8 field, 11 c-node)
- [ ] **Advanced** (type=item, path=[100, 2], 8 field, 11 c-node)
- [ ] **Database** (type=item, path=[100, 13], 12 field, 30 c-node)
- [ ] **Generate Report** (type=doit, path=[100, 15], 2 field, 2 c-node)
- [ ] **Users** (type=map, path=[100, 4], 20 field, 31 c-node)
- [ ] **Generate Voucher** (type=doit, path=[100, 15], 2 field, 2 c-node)
- [ ] **Add Batch Users** (type=doit, path=[100, 4], 12 field, 13 c-node)
- [ ] **User Groups** (type=map, path=[100, 5], 7 field, 10 c-node)
- [ ] **Sessions** (type=map, path=[100, 12], 19 field, 24 c-node)
- [ ] **Profiles** (type=map, path=[100, 7], 6 field, 8 c-node)
- [ ] **User Profiles** (type=map, path=[100, 8], 4 field, 6 c-node)
- [ ] **Limitations** (type=map, path=[100, 9], 18 field, 28 c-node)
- [ ] **Profile Limitations** (type=map, path=[100, 10], 5 field, 6 c-node)
- [ ] **Attributes** (type=map, path=[100, 6], 6 field, 7 c-node)
- [ ] **Payment** (type=map, path=[100, 14], 9 field, 9 c-node)
- [ ] **Reports** (type=map, path=[100, 15], 2 field, 2 c-node)

#### (top-level, tanpa group) > WiFi  (`wave2.jg`, 33 form)

- [ ] **WiFi** (type=map, path=-, 159 field, 332 c-node)
- [ ] **CAP** (type=item, path=[138, 15], 15 field, 27 c-node)
- [ ] **CAPsMAN** (type=item, path=[138, 16], 9 field, 16 c-node)
- [ ] **WPS Client** (type=action, path=[138, 11], 11 field, 8 c-node)
- [ ] **Scan** (type=query, path=[138, 2], 9 field, 10 c-node)
- [ ] **Freq. Usage** (type=query, path=[138, 3], 10 field, 9 c-node)
- [ ] **Spectral Scan** (type=query, path=[138, 30], 5 field, 3 c-node)
- [ ] **Sniffer** (type=query, path=[138, 21], 13 field, 7 c-node)
- [ ] **Flat Snoop** (type=query, path=[138, 28], 34 field, 33 c-node)
- [ ] **Network** (type=map, path=[138, 38], 54 field, 125 c-node)
- [ ] **Network Radios** (type=map, path=[138, 39], 24 field, 53 c-node)
- [ ] **Labels** (type=map, path=[138, 40], 1 field, 1 c-node)
- [ ] **Configuration** (type=map, path=[138, 13], 137 field, 280 c-node)
- [ ] **Channel** (type=map, path=[138, 14], 14 field, 28 c-node)
- [ ] **Security** (type=map, path=[138, 12], 34 field, 76 c-node)
- [ ] **Multi Passphrase Group** (type=map, path=[138, 31], 6 field, 11 c-node)
- [ ] **(tanpa judul)** (type=map, path=[138, 32], 1 field, 1 c-node)
- [ ] **AAA** (type=map, path=[138, 9], 8 field, 17 c-node)
- [ ] **Datapath** (type=map, path=[138, 19], 9 field, 23 c-node)
- [ ] **Interworking** (type=map, path=[138, 20], 43 field, 76 c-node)
- [ ] **Steering** (type=map, path=[138, 26], 10 field, 23 c-node)
- [ ] **Neighbor Group** (type=map, path=[138, 27], 2 field, 4 c-node)
- [ ] **Registration** (type=map, path=[138, 4], 21 field, 27 c-node)
- [ ] **Access List** (type=map, path=[138, 8], 19 field, 42 c-node)
- [ ] **Provisioning** (type=map, path=[138, 18], 14 field, 27 c-node)
- [ ] **Radios** (type=map, path=[138, 10], 28 field, 40 c-node)
- [ ] **Regulatory Info** (type=action, path=[138, 10], 3 field, 2 c-node)
- [ ] **Radios Settings** (type=item, path=[138, 34], 2 field, 6 c-node)
- [ ] **Remote CAP** (type=map, path=[138, 17], 10 field, 13 c-node)
- [ ] **Set Identity** (type=doit, path=[138, 17], 2 field, 2 c-node)
- [ ] **Connect** (type=doit, path=[138, 2], 2 field, 2 c-node)
- [ ] **Countries** (type=map, path=[138, 25], 1 field, 1 c-node)
- [ ] **All Countries** (type=map, path=[138, 6], 1 field, 1 c-node)

#### (top-level, tanpa group) > ZeroTier  (`zerotier.jg`, 3 form)

- [ ] **ZeroTier** (type=map, path=-, 13 field, 16 c-node)
- [ ] **Instance** (type=map, path=[149, 1], 10 field, 15 c-node)
- [ ] **Peer** (type=map, path=[149, 5], 6 field, 7 c-node)

## Checklist paritas — 7.19.6 (144 menu, 592 form, 9583 field)

### Group: IP

#### IP > DHCP Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 1], 25 field, 48 c-node)
- [ ] **DHCP Client Options** (type=map, path=[43, 5], 4 field, 6 c-node)

#### IP > DHCP Server  (`dhcp.jg`, 9 form)

- [ ] **DHCP** (type=map, path=[23, 0], 23 field, 36 c-node)
- [ ] **DHCP Config** (type=item, path=[23, 5], 5 field, 6 c-node)
- [ ] **DHCP Setup** (type=setup, path=[23, 0], 7 field, 16 c-node)
- [ ] **Networks** (type=map, path=[23, 2], 14 field, 23 c-node)
- [ ] **Leases** (type=map, path=[23, 1], 40 field, 65 c-node)
- [ ] **Options** (type=map, path=[23, 6], 5 field, 6 c-node)
- [ ] **Option Sets** (type=map, path=[23, 9], 2 field, 4 c-node)
- [ ] **Option Matcher** (type=map, path=[23, 13], 7 field, 9 c-node)
- [ ] **Alerts** (type=map, path=[43, 3], 5 field, 12 c-node)

#### IP > DHCP Relay  (`dhcp.jg`, 1 form)

- [ ] **DHCP Relay** (type=map, path=[23, 4], 11 field, 23 c-node)

#### IP > Hotspot  (`hotspot.jg`, 12 form)

- [ ] **Servers** (type=map, path=[63, 11], 11 field, 18 c-node)
- [ ] **Hotspot Setup** (type=setup, path=[63], 11 field, 22 c-node)
- [ ] **Server Profiles** (type=map, path=[63, 14], 28 field, 57 c-node)
- [ ] **Users** (type=map, path=[63, 1], 18 field, 31 c-node)
- [ ] **User Profiles** (type=map, path=[63, 3], 32 field, 51 c-node)
- [ ] **Active** (type=map, path=[63, 13], 20 field, 30 c-node)
- [ ] **Hosts** (type=map, path=[63, 8], 19 field, 31 c-node)
- [ ] **IP Bindings** (type=map, path=[63, 10], 6 field, 8 c-node)
- [ ] **Service Ports** (type=map, path=[63, 9], 2 field, 4 c-node)
- [ ] **Walled Garden** (type=map, path=[96, 4], 23 field, 31 c-node)
- [ ] **Walled Garden IP List** (type=map, path=[63, 12], 23 field, 28 c-node)
- [ ] **Cookies** (type=map, path=[63, 5], 5 field, 5 c-node)

#### IP > Addresses  (`roteros.jg`, 1 form)

- [ ] **Address** (type=map, path=[20, 1], 4 field, 8 c-node)

#### IP > Routes  (`roteros.jg`, 2 form)

- [ ] **All Routes** (type=map, path=[44, 21], 10 field, 18 c-node)
- [ ] **Routes** (type=map, path=-, 48 field, 92 c-node)

#### IP > Pool  (`roteros.jg`, 2 form)

- [ ] **Pools** (type=map, path=[84, 2], 6 field, 8 c-node)
- [ ] **Used Addresses** (type=map, path=[84, 1], 4 field, 4 c-node)

#### IP > ARP  (`roteros.jg`, 1 form)

- [ ] **ARP List** (type=map, path=[20, 8], 9 field, 23 c-node)

#### IP > Firewall  (`roteros.jg`, 14 form)

- [ ] **Filter Rules** (type=map, path=[20, 3], 169 field, 227 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 2], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 5], 162 field, 220 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 4], 1 field, 1 c-node)
- [ ] **Mangle** (type=map, path=[20, 7], 180 field, 229 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 6], 1 field, 1 c-node)
- [ ] **Raw** (type=map, path=[20, 87], 126 field, 180 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 86], 1 field, 1 c-node)
- [ ] **Service Ports** (type=map, path=[20, 33], 4 field, 9 c-node)
- [ ] **Connections** (type=map, path=[20, 32], 32 field, 41 c-node)
- [ ] **Tracking** (type=item, path=[20, 17], 18 field, 22 c-node)
- [ ] **Address Lists** (type=map, path=[20, 35], 6 field, 12 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 34], 1 field, 1 c-node)
- [ ] **Layer7 Protocols** (type=map, path=[20, 45], 2 field, 3 c-node)

#### IP > Socks  (`roteros.jg`, 4 form)

- [ ] **Settings** (type=item, path=[42, 3], 7 field, 7 c-node)
- [ ] **Access** (type=map, path=[42, 5], 16 field, 20 c-node)
- [ ] **Connections** (type=map, path=[42, 4], 11 field, 15 c-node)
- [ ] **Users** (type=map, path=[42, 6], 4 field, 5 c-node)

#### IP > SMB  (`roteros.jg`, 3 form)

- [ ] **Settings** (type=item, path=[79, 5], 5 field, 7 c-node)
- [ ] **Shares** (type=map, path=[79, 3], 8 field, 14 c-node)
- [ ] **Users** (type=map, path=[79, 4], 4 field, 8 c-node)

#### IP > UPnP  (`roteros.jg`, 2 form)

- [ ] **UPnP Settings** (type=item, path=[28, 0], 3 field, 3 c-node)
- [ ] **Interfaces** (type=map, path=[28, 0], 4 field, 8 c-node)

#### IP > Traffic Flow  (`roteros.jg`, 2 form)

- [ ] **Traffic Flow Settings** (type=item, path=[97, 1], 48 field, 57 c-node)
- [ ] **Targets** (type=map, path=[97, 2], 8 field, 14 c-node)

#### IP > Services  (`roteros.jg`, 1 form)

- [ ] **Services** (type=map, path=[68, 1], 15 field, 27 c-node)

#### IP > Packing  (`roteros.jg`, 1 form)

- [ ] **IP Packing** (type=map, path=[10, 2], 4 field, 5 c-node)

#### IP > Neighbors  (`roteros.jg`, 2 form)

- [ ] **Neighbors** (type=map, path=[10, 1], 18 field, 26 c-node)
- [ ] **Discovery Settings** (type=item, path=[20, 17], 13 field, 17 c-node)

#### IP > DNS  (`roteros.jg`, 5 form)

- [ ] **Settings** (type=item, path=[14, 2], 22 field, 33 c-node)
- [ ] **Static** (type=map, path=[14, 3], 30 field, 25 c-node)
- [ ] **Cache** (type=map, path=[14, 1], 15 field, 20 c-node)
- [ ] **Adlist** (type=map, path=[14, 5], 6 field, 9 c-node)
- [ ] **Forwarders** (type=map, path=[14, 6], 4 field, 8 c-node)

#### IP > SNMP  (`roteros.jg`, 3 form)

- [ ] **SNMP Settings** (type=item, path=[34], 16 field, 21 c-node)
- [ ] **Communities** (type=map, path=[34, 1], 11 field, 17 c-node)
- [ ] **Trap Generators** (type=map, path=[34, 2], 1 field, 1 c-node)

#### IP > TFTP  (`roteros.jg`, 2 form)

- [ ] **TFTP Rules** (type=map, path=[64, 1], 8 field, 11 c-node)
- [ ] **Settings** (type=item, path=[64, 2], 1 field, 2 c-node)

#### IP > Web Proxy  (`roteros.jg`, 7 form)

- [ ] **Web Proxy Settings** (type=item, path=[96, 1], 49 field, 68 c-node)
- [ ] **Access** (type=map, path=[96, 3], 26 field, 33 c-node)
- [ ] **Cache** (type=map, path=[96, 5], 26 field, 33 c-node)
- [ ] **Direct** (type=map, path=[96, 6], 26 field, 33 c-node)
- [ ] **Connections** (type=map, path=[96, 1], 10 field, 12 c-node)
- [ ] **Cache Contents** (type=map, path=[96, 8], 4 field, 4 c-node)
- [ ] **(tanpa judul)** (type=map, path=[96, 7], 1 field, 1 c-node)

#### IP > Settings  (`roteros.jg`, 1 form)

- [ ] **IP Settings** (type=item, path=[20, 17], 20 field, 27 c-node)

#### IP > Kid Control  (`roteros.jg`, 2 form)

- [ ] **Kids** (type=map, path=[134, 2], 21 field, 69 c-node)
- [ ] **Devices** (type=map, path=[134, 1], 13 field, 19 c-node)

#### IP > Media  (`roteros.jg`, 2 form)

- [ ] **Media** (type=map, path=[28, 1], 6 field, 9 c-node)
- [ ] **Settings** (type=item, path=[28, 1], 1 field, 1 c-node)

#### IP > Cloud  (`roteros.jg`, 3 form)

- [ ] **Cloud** (type=item, path=[123, 1], 27 field, 42 c-node)
- [ ] **Back To Home Users** (type=map, path=[156, 1], 14 field, 30 c-node)
- [ ] **Back To Home Files** (type=map, path=[156, 2], 8 field, 14 c-node)

#### IP > VRF  (`roteros.jg`, 1 form)

- [ ] **VRF** (type=map, path=[20, 101], 4 field, 6 c-node)

#### IP > NAT PMP  (`roteros.jg`, 2 form)

- [ ] **NAT PMP Settings** (type=item, path=[154, 0], 1 field, 1 c-node)
- [ ] **Interfaces** (type=map, path=[154, 0], 4 field, 4 c-node)

#### IP > IPsec  (`secure.jg`, 12 form)

- [ ] **Policies** (type=map, path=[85, 1], 23 field, 44 c-node)
- [ ] **Statistics** (type=item, path=[85, 8], 25 field, 31 c-node)
- [ ] **Proposals** (type=map, path=[85, 7], 5 field, 7 c-node)
- [ ] **Groups** (type=map, path=[85, 10], 1 field, 2 c-node)
- [ ] **Peers** (type=map, path=[85, 4], 12 field, 18 c-node)
- [ ] **Identities** (type=map, path=[85, 14], 23 field, 21 c-node)
- [ ] **Settings** (type=item, path=[85, 12], 3 field, 3 c-node)
- [ ] **Profiles** (type=map, path=[85, 13], 11 field, 15 c-node)
- [ ] **Active Peers** (type=map, path=[85, 9], 17 field, 26 c-node)
- [ ] **Mode Configs** (type=map, path=[85, 6], 14 field, 27 c-node)
- [ ] **Installed SAs** (type=map, path=[85, 2], 22 field, 31 c-node)
- [ ] **Keys** (type=map, path=[85, 5], 11 field, 14 c-node)

#### IP > SSH  (`secure.jg`, 1 form)

- [ ] **SSH** (type=item, path=[8, 2], 10 field, 16 c-node)

### Group: IPv6

#### IPv6 > DHCP Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 4], 30 field, 49 c-node)
- [ ] **Client Options** (type=map, path=[43, 6], 4 field, 6 c-node)

#### IPv6 > DHCP Server  (`dhcp.jg`, 4 form)

- [ ] **DHCP** (type=map, path=[23, 8], 16 field, 26 c-node)
- [ ] **Bindings** (type=map, path=[23, 7], 28 field, 41 c-node)
- [ ] **Options** (type=map, path=[23, 11], 4 field, 5 c-node)
- [ ] **Option Sets** (type=map, path=[23, 12], 2 field, 4 c-node)

#### IPv6 > DHCP Relay  (`dhcp.jg`, 2 form)

- [ ] **DHCP Relay** (type=map, path=[23, 10], 10 field, 17 c-node)
- [ ] **Relayed Bindings** (type=map, path=[23, 14], 5 field, 5 c-node)

#### IPv6 > Addresses  (`ipv6.jg`, 1 form)

- [ ] **Address** (type=map, path=[20, 37], 13 field, 23 c-node)

#### IPv6 > Routes  (`ipv6.jg`, 1 form)

- [ ] **Routes6** (type=map, path=-, 34 field, 65 c-node)

#### IPv6 > ND  (`ipv6.jg`, 3 form)

- [ ] **Interfaces** (type=map, path=[31, 1], 16 field, 20 c-node)
- [ ] **Prefixes** (type=map, path=[31, 2], 7 field, 14 c-node)
- [ ] **Default** (type=item, path=[31, 3], 3 field, 4 c-node)

#### IPv6 > Neighbors  (`ipv6.jg`, 1 form)

- [ ] **Neighbor List** (type=map, path=[20, 38], 5 field, 16 c-node)

#### IPv6 > Firewall  (`ipv6.jg`, 11 form)

- [ ] **Filter Rules** (type=map, path=[20, 42], 159 field, 214 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 41], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 111], 150 field, 203 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 112], 1 field, 1 c-node)
- [ ] **Mangle** (type=map, path=[20, 44], 172 field, 216 c-node)
- [ ] **Raw** (type=map, path=[20, 89], 120 field, 171 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 88], 1 field, 1 c-node)
- [ ] **Connections** (type=map, path=[20, 59], 25 field, 25 c-node)
- [ ] **Address Lists** (type=map, path=[20, 48], 6 field, 12 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 47], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 43], 1 field, 1 c-node)

#### IPv6 > Pool  (`ipv6.jg`, 2 form)

- [ ] **Pools** (type=map, path=[30, 1], 4 field, 6 c-node)
- [ ] **Used Prefixes** (type=map, path=[30, 2], 4 field, 4 c-node)

#### IPv6 > Settings  (`ipv6.jg`, 1 form)

- [ ] **IPv6 Settings** (type=item, path=[20, 17], 18 field, 24 c-node)

### Group: MPLS

#### MPLS > MPLS  (`roteros.jg`, 8 form)

- [ ] **LDP Instance** (type=map, path=[44, 144], 10 field, 23 c-node)
- [ ] **LDP Interface** (type=map, path=[44, 145], 6 field, 13 c-node)
- [ ] **LDP Neighbor** (type=map, path=[44, 146], 18 field, 26 c-node)
- [ ] **Accept Filter** (type=map, path=[44, 149], 4 field, 10 c-node)
- [ ] **Advertise Filter** (type=map, path=[44, 150], 4 field, 10 c-node)
- [ ] **Local Mapping** (type=map, path=[44, 153], 11 field, 16 c-node)
- [ ] **Remote Mapping** (type=map, path=[44, 152], 9 field, 13 c-node)
- [ ] **MPLS Interface** (type=map, path=[44, 151], 4 field, 8 c-node)

#### MPLS > VPLS  (`roteros.jg`, 2 form)

- [ ] **VPLS** (type=map, path=-, 23 field, 38 c-node)
- [ ] **BGP VPLS** (type=map, path=[44, 160], 16 field, 35 c-node)

#### MPLS > Traffic Eng  (`roteros.jg`, 4 form)

- [ ] **Interface** (type=map, path=[44, 155], 16 field, 31 c-node)
- [ ] **Tunnel Path** (type=map, path=[44, 158], 12 field, 23 c-node)
- [ ] **Tunnel** (type=map, path=[44, 157], 28 field, 56 c-node)
- [ ] **Flow** (type=map, path=[44, 156], 16 field, 17 c-node)

#### MPLS > Settings  (`roteros.jg`, 1 form)

- [ ] **MPLS Settings** (type=item, path=[44, 161], 5 field, 6 c-node)

### Group: Routing

#### Routing > RIP  (`roteros.jg`, 7 form)

- [ ] **Instance** (type=map, path=[44, 117], 12 field, 29 c-node)
- [ ] **Interface Templates** (type=map, path=[44, 118], 13 field, 23 c-node)
- [ ] **Interface** (type=map, path=[44, 119], 2 field, 2 c-node)
- [ ] **Neighbors** (type=map, path=[44, 120], 7 field, 9 c-node)
- [ ] **Static Neighbors** (type=map, path=[44, 121], 2 field, 4 c-node)
- [ ] **Keys** (type=map, path=[44, 122], 5 field, 8 c-node)
- [ ] **RIP Key Chain** (type=map, path=[44, 123], 1 field, 1 c-node)

#### Routing > OSPF  (`roteros.jg`, 9 form)

- [ ] **Instances** (type=map, path=[44, 109], 15 field, 35 c-node)
- [ ] **Interface Templates** (type=map, path=[44, 112], 21 field, 36 c-node)
- [ ] **Interfaces** (type=map, path=[44, 111], 18 field, 21 c-node)
- [ ] **Areas** (type=map, path=[44, 113], 9 field, 16 c-node)
- [ ] **Area Ranges** (type=map, path=[44, 114], 4 field, 8 c-node)
- [ ] **Static Neighbors** (type=map, path=[44, 116], 4 field, 8 c-node)
- [ ] **Neighbors** (type=map, path=[44, 110], 13 field, 19 c-node)
- [ ] **LSA** (type=map, path=[44, 115], 14 field, 15 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 86], 1 field, 1 c-node)

#### Routing > BGP  (`roteros.jg`, 8 form)

- [ ] **Connection** (type=map, path=[44, 34], 53 field, 129 c-node)
- [ ] **Templates** (type=map, path=[44, 32], 41 field, 100 c-node)
- [ ] **Sessions** (type=map, path=[44, 33], 60 field, 95 c-node)
- [ ] **Resend** (type=doit, path=[44, 33], 3 field, 3 c-node)
- [ ] **Refresh** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **Clear** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **Dump Adv.** (type=doit, path=[44, 33], 2 field, 2 c-node)
- [ ] **VPN** (type=map, path=[44, 44], 13 field, 20 c-node)

#### Routing > BFD  (`roteros.jg`, 2 form)

- [ ] **Configuration** (type=map, path=[44, 37], 12 field, 21 c-node)
- [ ] **Session** (type=map, path=[44, 38], 16 field, 20 c-node)

#### Routing > Filters  (`roteros.jg`, 12 form)

- [ ] **Rule** (type=map, path=[44, 81], 2 field, 6 c-node)
- [ ] **Select Rule** (type=map, path=[44, 83], 24 field, 24 c-node)
- [ ] **Num Set** (type=map, path=[44, 85], 3 field, 7 c-node)
- [ ] **Community Set** (type=map, path=[44, 87], 7 field, 6 c-node)
- [ ] **Community Ext Set** (type=map, path=[44, 88], 7 field, 6 c-node)
- [ ] **Community Large Set** (type=map, path=[44, 89], 7 field, 6 c-node)
- [ ] **Chain** (type=map, path=[44, 80], 1 field, 3 c-node)
- [ ] **Select Chain** (type=map, path=[44, 82], 1 field, 3 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 90], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 92], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 91], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 84], 1 field, 1 c-node)

#### Routing > Router ID  (`roteros.jg`, 1 form)

- [ ] **Router IDs** (type=map, path=[44, 25], 5 field, 12 c-node)

#### Routing > IGMP Proxy  (`roteros.jg`, 3 form)

- [ ] **Interface** (type=map, path=[80, 2], 12 field, 18 c-node)
- [ ] **Settings** (type=item, path=[80, 1], 3 field, 3 c-node)
- [ ] **MFC** (type=map, path=[80, 3], 9 field, 14 c-node)

#### Routing > PIM SM  (`roteros.jg`, 10 form)

- [ ] **Instance** (type=map, path=[44, 96], 11 field, 24 c-node)
- [ ] **Interface Template** (type=map, path=[44, 97], 12 field, 22 c-node)
- [ ] **Interface** (type=map, path=[44, 99], 8 field, 10 c-node)
- [ ] **Neighbor** (type=map, path=[44, 101], 9 field, 9 c-node)
- [ ] **Static RP** (type=map, path=[44, 102], 3 field, 5 c-node)
- [ ] **UIB G** (type=map, path=[44, 103], 5 field, 5 c-node)
- [ ] **UIB SG** (type=map, path=[44, 104], 7 field, 7 c-node)
- [ ] **BSR** (type=map, path=[44, 105], 7 field, 10 c-node)
- [ ] **Candidate** (type=map, path=[44, 106], 7 field, 11 c-node)
- [ ] **RP Candidate** (type=map, path=[44, 107], 5 field, 7 c-node)

#### Routing > RPKI  (`roteros.jg`, 2 form)

- [ ] **RPKI** (type=map, path=[44, 95], 8 field, 19 c-node)
- [ ] **(tanpa judul)** (type=map, path=[44, 93], 1 field, 1 c-node)

#### Routing > Tables  (`roteros.jg`, 1 form)

- [ ] **Tables** (type=map, path=[44, 20], 4 field, 8 c-node)

#### Routing > Nexthops  (`roteros.jg`, 1 form)

- [ ] **Nexthops** (type=map, path=[44, 16], 19 field, 23 c-node)

#### Routing > Rules  (`roteros.jg`, 1 form)

- [ ] **Rules** (type=map, path=[44, 18], 7 field, 16 c-node)

#### Routing > GMP  (`roteros.jg`, 1 form)

- [ ] **GMP** (type=map, path=[44, 126], 7 field, 8 c-node)

#### Routing > Settings  (`roteros.jg`, 1 form)

- [ ] **Routing Settings** (type=item, path=[44, 47], 1 field, 1 c-node)

### Group: Switch

#### Switch > Settings  (`roteros.jg`, 1 form)

- [ ] **Switch** (type=map, path=[20, 51], 13 field, 27 c-node)

#### Switch > Ports  (`roteros.jg`, 1 form)

- [ ] **Port** (type=map, path=[20, 55], 17 field, 30 c-node)

#### Switch > VLAN  (`roteros.jg`, 1 form)

- [ ] **VLAN** (type=map, path=[20, 53], 4 field, 8 c-node)

#### Switch > Rule  (`roteros.jg`, 1 form)

- [ ] **Rule** (type=map, path=[20, 54], 60 field, 94 c-node)

#### Switch > Host  (`roteros.jg`, 1 form)

- [ ] **Host** (type=map, path=[20, 52], 10 field, 15 c-node)

#### Switch > Port Isolation  (`roteros.jg`, 1 form)

- [ ] **Port Isolation** (type=map, path=[20, 55], 4 field, 9 c-node)

#### Switch > L3HW  (`roteros.jg`, 1 form)

- [ ] **L3 Hw Settings** (type=item, path=[20, 17], 49 field, 70 c-node)

#### Switch > QoS  (`roteros.jg`, 10 form)

- [ ] **Port** (type=map, path=[20, 55], 213 field, 345 c-node)
- [ ] **Settings** (type=item, path=[20, 122], 11 field, 18 c-node)
- [ ] **QoS Monitor** (type=item, path=[20, 51], 46 field, 82 c-node)
- [ ] **Profile** (type=map, path=[20, 114], 6 field, 14 c-node)
- [ ] **Map** (type=map, path=[20, 115], 3 field, 6 c-node)
- [ ] **IP** (type=map, path=[20, 117], 6 field, 8 c-node)
- [ ] **VLAN** (type=map, path=[20, 116], 7 field, 9 c-node)
- [ ] **Priority Flow Control** (type=map, path=[20, 126], 10 field, 14 c-node)
- [ ] **Tx Manager** (type=map, path=[20, 120], 5 field, 14 c-node)
- [ ] **Queue** (type=map, path=[20, 121], 15 field, 25 c-node)

#### Switch > Settings  (`roteros.jg`, 1 form)

- [ ] **Switch Settings** (type=item, path=[20, 51], 30 field, 44 c-node)

#### Switch > Ports  (`roteros.jg`, 4 form)

- [ ] **Ports** (type=map, path=[20, 74], 73 field, 101 c-node)
- [ ] **Trunk** (type=map, path=[20, 81], 2 field, 4 c-node)
- [ ] **Port Isolation** (type=map, path=[20, 78], 12 field, 17 c-node)
- [ ] **Port Leakage** (type=map, path=[20, 79], 12 field, 16 c-node)

#### Switch > VLAN  (`roteros.jg`, 7 form)

- [ ] **VLAN** (type=map, path=[20, 67], 7 field, 12 c-node)
- [ ] **Eg. VLAN Tag** (type=map, path=[20, 68], 2 field, 7 c-node)
- [ ] **In. VLAN Tran.** (type=map, path=[20, 69], 23 field, 32 c-node)
- [ ] **Eg. VLAN Tran.** (type=map, path=[20, 70], 20 field, 29 c-node)
- [ ] **1:1 VLAN Switching** (type=map, path=[20, 72], 3 field, 6 c-node)
- [ ] **MAC Based VLAN** (type=map, path=[20, 71], 3 field, 6 c-node)
- [ ] **Protocol Based VLAN** (type=map, path=[20, 73], 9 field, 16 c-node)

#### Switch > FDBs  (`roteros.jg`, 3 form)

- [ ] **Unicast FDB** (type=map, path=[20, 64], 9 field, 17 c-node)
- [ ] **Multicast FDB** (type=map, path=[20, 65], 7 field, 12 c-node)
- [ ] **Reserved FDB** (type=map, path=[20, 66], 5 field, 8 c-node)

#### Switch > QoS  (`roteros.jg`, 5 form)

- [ ] **Shaper** (type=map, path=[20, 77], 5 field, 8 c-node)
- [ ] **Ingress Port Policer** (type=map, path=[20, 83], 13 field, 16 c-node)
- [ ] **QoS Groups** (type=map, path=[20, 76], 9 field, 11 c-node)
- [ ] **QoS DSCP Map** (type=map, path=[20, 75], 6 field, 8 c-node)
- [ ] **Policer QoS Map** (type=map, path=[20, 84], 7 field, 10 c-node)

#### Switch > ACL  (`roteros.jg`, 2 form)

- [ ] **ACL** (type=map, path=[20, 80], 111 field, 141 c-node)
- [ ] **Policer** (type=map, path=[20, 82], 26 field, 32 c-node)

### Group: System

#### System > Ports  (`roteros.jg`, 2 form)

- [ ] **Ports** (type=map, path=[52, 1], 9 field, 14 c-node)
- [ ] **Remote Access** (type=map, path=[83, 1], 12 field, 18 c-node)

#### System > Special Login  (`roteros.jg`, 1 form)

- [ ] **Special Login** (type=map, path=[48, 4], 2 field, 3 c-node)

#### System > Identity  (`roteros.jg`, 1 form)

- [ ] **Identity** (type=item, path=[24, 1], 2 field, 2 c-node)

#### System > Note  (`roteros.jg`, 1 form)

- [ ] **System Note** (type=item, path=[24, 33], 3 field, 3 c-node)

#### System > Clock  (`roteros.jg`, 2 form)

- [ ] **Clock** (type=item, path=[24, 0], 10 field, 14 c-node)
- [ ] **Timezone** (type=map, path=[24, 7], 1 field, 1 c-node)

#### System > Resources  (`roteros.jg`, 6 form)

- [ ] **Resources** (type=item, path=[24, 2], 20 field, 31 c-node)
- [ ] **PCI** (type=map, path=[24, 5], 9 field, 11 c-node)
- [ ] **USB** (type=map, path=[24, 6], 9 field, 11 c-node)
- [ ] **CPU** (type=map, path=[24, 2], 4 field, 5 c-node)
- [ ] **IRQ** (type=map, path=[20, 57], 8 field, 11 c-node)
- [ ] **RPS** (type=map, path=[20, 58], 1 field, 2 c-node)

#### System > License  (`roteros.jg`, 3 form)

- [ ] **License** (type=item, path=[65], 9 field, 20 c-node)
- [ ] **License** (type=item, path=[65], 5 field, 7 c-node)
- [ ] **Renew License** (type=action, path=[65], 4 field, 2 c-node)

#### System > Packages  (`roteros.jg`, 6 form)

- [ ] **Packages** (type=map, path=[24, 23], 8 field, 21 c-node)
- [ ] **Check Installation** (type=action, path=[24, 23], 1 field, 1 c-node)
- [ ] **Check For Updates** (type=item, path=[24, 24], 6 field, 20 c-node)
- [ ] **Local Update Packages** (type=map, path=[72, 3], 7 field, 10 c-node)
- [ ] **Local Package Sources** (type=map, path=[72, 2], 3 field, 3 c-node)
- [ ] **Mirror** (type=item, path=[72, 4], 7 field, 9 c-node)

#### System > Logging  (`roteros.jg`, 4 form)

- [ ] **Rules** (type=map, path=[3, 2], 4 field, 8 c-node)
- [ ] **Actions** (type=map, path=[3, 1], 24 field, 13 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 3], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 5], 1 field, 1 c-node)

#### System > History  (`roteros.jg`, 1 form)

- [ ] **History** (type=map, path=[17], 6 field, 6 c-node)

#### System > Console  (`roteros.jg`, 3 form)

- [ ] **Console** (type=map, path=[24, 15], 6 field, 12 c-node)
- [ ] **Screen** (type=item, path=[24, 16], 2 field, 2 c-node)
- [ ] **Console** (type=map, path=[24, 15], 5 field, 7 c-node)

#### System > Scripts  (`roteros.jg`, 3 form)

- [ ] **Scripts** (type=map, path=[48, 101], 7 field, 13 c-node)
- [ ] **Jobs** (type=map, path=[48, 102], 6 field, 6 c-node)
- [ ] **Environment** (type=map, path=[48, 8], 3 field, 3 c-node)

#### System > Scheduler  (`roteros.jg`, 1 form)

- [ ] **Scheduler** (type=map, path=[48, 3], 9 field, 15 c-node)

#### System > Watchdog  (`roteros.jg`, 1 form)

- [ ] **Watchdog** (type=item, path=[129, 1], 11 field, 18 c-node)

#### System > Health  (`roteros.jg`, 3 form)

- [ ] **System Health** (type=map, path=[24, 29], 9 field, 10 c-node)
- [ ] **Settings** (type=item, path=[24, 14], 13 field, 23 c-node)
- [ ] **System Health** (type=item, path=[24, 14], 12 field, 21 c-node)

#### System > Reboot  (`roteros.jg`, 1 form)

- [ ] **Reboot** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Shutdown  (`roteros.jg`, 1 form)

- [ ] **Shutdown** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Reset Configuration  (`roteros.jg`, 2 form)

- [ ] **Reset Configuration** (type=doit, path=[24], 5 field, 5 c-node)
- [ ] **Default Configuration** (type=item, path=[24, 8], 1 field, 1 c-node)

#### System > Users  (`roteros.jg`, 10 form)

- [ ] **(tanpa judul)** (type=map, path=[13, 3], 3 field, 3 c-node)
- [ ] **Users** (type=map, path=[13, 1], 13 field, 25 c-node)
- [ ] **Change Password** (type=item, path=[13, 1], 3 field, 3 c-node)
- [ ] **Settings** (type=item, path=[13, 9], 2 field, 2 c-node)
- [ ] **AAA** (type=item, path=[13, 5], 5 field, 6 c-node)
- [ ] **Groups** (type=map, path=[13, 2], 4 field, 6 c-node)
- [ ] **Skins** (type=map, path=[13, 8], 1 field, 1 c-node)
- [ ] **SSH Keys** (type=map, path=[8, 1], 8 field, 9 c-node)
- [ ] **SSH Private Keys** (type=map, path=[8, 3], 8 field, 9 c-node)
- [ ] **Active Users** (type=map, path=[13, 4], 11 field, 13 c-node)

#### System > Password  (`roteros.jg`, 2 form)

- [ ] **Change Now** (type=doit, path=[13, 1], 3 field, 3 c-node)
- [ ] **Change Now** (type=doit, path=[13, 1], 3 field, 5 c-node)

#### System > Certificates  (`roteros.jg`, 12 form)

- [ ] **Certificates** (type=map, path=[19, 1], 50 field, 79 c-node)
- [ ] **Create Cert. Request** (type=action, path=[19, 1], 5 field, 1 c-node)
- [ ] **Sign** (type=action, path=[19, 1], 4 field, 1 c-node)
- [ ] **Sign via SCEP** (type=doit, path=[19, 1], 3 field, 3 c-node)
- [ ] **Export** (type=doit, path=[19, 1], 4 field, 4 c-node)
- [ ] **Settings** (type=item, path=[19, 13], 4 field, 5 c-node)
- [ ] **SCEP Servers** (type=map, path=[19, 4], 5 field, 7 c-node)
- [ ] **SCEP RA** (type=map, path=[19, 11], 14 field, 19 c-node)
- [ ] **Requests** (type=map, path=[19, 5], 14 field, 19 c-node)
- [ ] **OTP** (type=map, path=[19, 6], 5 field, 6 c-node)
- [ ] **CRL** (type=map, path=[19, 12], 8 field, 15 c-node)
- [ ] **Built In CA** (type=map, path=[19, 15], 33 field, 51 c-node)

#### System > Disks  (`roteros.jg`, 6 form)

- [ ] **Disks** (type=map, path=[79, 1], 139 field, 139 c-node)
- [ ] **Settings** (type=item, path=[79, 5], 5 field, 5 c-node)
- [ ] **Format Drive** (type=query, path=[79, 1], 5 field, 1 c-node)
- [ ] **Copy** (type=query, path=[79, 1], 6 field, 1 c-node)
- [ ] **NVMe Discover** (type=query, path=[79, 1], 4 field, 1 c-node)
- [ ] **Test Disks** (type=query, path=[79, 6], 21 field, 17 c-node)

#### System > LEDs  (`roteros.jg`, 3 form)

- [ ] **Triggers** (type=map, path=[118, 2], 5 field, 11 c-node)
- [ ] **Settings** (type=item, path=[118, 3], 1 field, 1 c-node)
- [ ] **LEDs** (type=map, path=[118, 1], 1 field, 1 c-node)

#### System > RouterBOARD  (`roteros.jg`, 11 form)

- [ ] **RouterBOARD** (type=item, path=[24, 17], 9 field, 14 c-node)
- [ ] **Settings** (type=item, path=[24, 17], 22 field, 38 c-node)
- [ ] **PoE Settings** (type=item, path=[24, 21], 2 field, 3 c-node)
- [ ] **USB** (type=item, path=[24, 22], 3 field, 7 c-node)
- [ ] **USB Power Reset** (type=doit, path=[24, 22], 2 field, 4 c-node)
- [ ] **Mode Button** (type=item, path=[24, 26], 4 field, 5 c-node)
- [ ] **Reset Button** (type=item, path=[24, 30], 4 field, 5 c-node)
- [ ] **CPU Frequency** (type=map, path=[24, 20], 1 field, 1 c-node)
- [ ] **Mem Data Rate** (type=map, path=[24, 19], 1 field, 1 c-node)
- [ ] **Boot Devices** (type=map, path=[24, 18], 1 field, 1 c-node)
- [ ] **SIM Slots** (type=map, path=[20, 108], 1 field, 1 c-node)

#### System > SwOS  (`roteros.jg`, 2 form)

- [ ] **SwOS** (type=item, path=[24, 27], 7 field, 12 c-node)
- [ ] **Upgrade** (type=action, path=[24, 27], 2 field, 3 c-node)

#### System > NTP Client  (`roteros.jg`, 3 form)

- [ ] **NTP Client** (type=item, path=[47, 1], 9 field, 12 c-node)
- [ ] **Servers** (type=map, path=[47, 2], 6 field, 11 c-node)
- [ ] **Peers** (type=query, path=[47, 1], 12 field, 12 c-node)

#### System > NTP Server  (`roteros.jg`, 2 form)

- [ ] **NTP Server** (type=item, path=[47, 1], 9 field, 17 c-node)
- [ ] **Keys** (type=map, path=[47, 3], 2 field, 2 c-node)

#### System > PTP  (`roteros.jg`, 3 form)

- [ ] **PTP** (type=map, path=[137, 1], 19 field, 28 c-node)
- [ ] **Port** (type=map, path=[137, 2], 2 field, 5 c-node)
- [ ] **Status** (type=map, path=[137, 3], 6 field, 6 c-node)

### Group: Tools

#### Tools > IP Scan  (`advtool.jg`, 1 form)

- [ ] **IP Scan** (type=query, path=[101, 1], 10 field, 7 c-node)

#### Tools > Ping Speed  (`advtool.jg`, 1 form)

- [ ] **Ping Speed** (type=action, path=[77], 6 field, 2 c-node)

#### Tools > Flood Ping  (`advtool.jg`, 1 form)

- [ ] **Flood Ping** (type=action, path=[38], 9 field, 5 c-node)

#### Tools > Netwatch  (`advtool.jg`, 1 form)

- [ ] **Netwatch** (type=map, path=[51, 1], 52 field, 119 c-node)

#### Tools > SMS  (`advtool.jg`, 3 form)

- [ ] **SMS** (type=item, path=[20, 125], 7 field, 13 c-node)
- [ ] **Inbox** (type=map, path=[20, 125], 3 field, 3 c-node)
- [ ] **Send SMS** (type=doit, path=[20, 125], 9 field, 13 c-node)

#### Tools > WoL  (`advtool.jg`, 1 form)

- [ ] **Wake on LAN** (type=doit, path=[82], 2 field, 2 c-node)

#### Tools > Ping  (`roteros.jg`, 1 form)

- [ ] **Ping** (type=query, path=[22], 27 field, 11 c-node)

#### Tools > Traceroute  (`roteros.jg`, 1 form)

- [ ] **Traceroute** (type=query, path=[26], 32 field, 19 c-node)

#### Tools > Profile  (`roteros.jg`, 1 form)

- [ ] **Profile** (type=query, path=[49], 4 field, 3 c-node)

#### Tools > Bandwidth Test  (`roteros.jg`, 1 form)

- [ ] **Bandwidth Test** (type=action, path=[29], 27 field, 25 c-node)

#### Tools > BTest Server  (`roteros.jg`, 2 form)

- [ ] **BTest Server Settings** (type=item, path=[29, 1], 8 field, 8 c-node)
- [ ] **Sessions** (type=map, path=[29, 1], 5 field, 6 c-node)

#### Tools > Traffic Monitor  (`roteros.jg`, 1 form)

- [ ] **Traffic Monitor** (type=map, path=[20, 49], 6 field, 8 c-node)

#### Tools > Packet Sniffer  (`roteros.jg`, 5 form)

- [ ] **Packet Sniffer Settings** (type=item, path=[45, 1], 62 field, 70 c-node)
- [ ] **Packets** (type=map, path=[45, 6], 24 field, 29 c-node)
- [ ] **Connections** (type=map, path=[45, 4], 9 field, 12 c-node)
- [ ] **Hosts** (type=map, path=[45, 3], 7 field, 10 c-node)
- [ ] **Protocols** (type=map, path=[45, 2], 6 field, 6 c-node)

#### Tools > Traffic Generator  (`roteros.jg`, 7 form)

- [ ] **Traffic Generator** (type=item, path=[119, 1], 14 field, 32 c-node)
- [ ] **Inject Pcap** (type=action, path=[119, 1], 7 field, 3 c-node)
- [ ] **Quick Start** (type=query, path=[119, 1], 22 field, 20 c-node)
- [ ] **Ports** (type=map, path=[119, 8], 3 field, 6 c-node)
- [ ] **Packet Templates** (type=map, path=[119, 9], 73 field, 171 c-node)
- [ ] **Raw Packet Templates** (type=map, path=[119, 6], 17 field, 31 c-node)
- [ ] **Streams** (type=map, path=[119, 2], 9 field, 11 c-node)

#### Tools > Traffic Generator Stats  (`roteros.jg`, 4 form)

- [ ] **Streams** (type=map, path=[119, 4], 17 field, 23 c-node)
- [ ] **Latency Distribution** (type=query, path=[119, 7], 7 field, 3 c-node)
- [ ] **Ports** (type=map, path=[119, 5], 21 field, 29 c-node)
- [ ] **Raw** (type=map, path=[119, 3], 19 field, 27 c-node)

#### Tools > Torch  (`roteros.jg`, 1 form)

- [ ] **Torch** (type=query, path=[45, 5], 42 field, 18 c-node)

#### Tools > Telnet  (`roteros.jg`, 1 form)

- [ ] **Telnet** (type=termopen, path=-, 10 field, 4 c-node)

#### Tools > MAC Server  (`roteros.jg`, 4 form)

- [ ] **Active Sessions** (type=map, path=[15, 2], 3 field, 3 c-node)
- [ ] **MAC Telnet Server** (type=item, path=[15, 1], 1 field, 1 c-node)
- [ ] **MAC WinBox Server** (type=item, path=[2, 1], 1 field, 1 c-node)
- [ ] **MAC Ping Server** (type=item, path=[18], 1 field, 1 c-node)

#### Tools > Graphing  (`roteros.jg`, 7 form)

- [ ] **Interface Rules** (type=map, path=[25, 3], 4 field, 6 c-node)
- [ ] **Graphing Settings** (type=item, path=[25, 10], 2 field, 2 c-node)
- [ ] **Queue Rules** (type=map, path=[25, 2], 5 field, 7 c-node)
- [ ] **Resource Rules** (type=map, path=[25, 5], 3 field, 5 c-node)
- [ ] **Interface Graphs** (type=map, path=[25, 4], 5 field, 10 c-node)
- [ ] **Queue Graphs** (type=map, path=[25, 1], 5 field, 10 c-node)
- [ ] **Resource Graphs** (type=map, path=[25, 6], 13 field, 24 c-node)

#### Tools > Email  (`roteros.jg`, 2 form)

- [ ] **Email Settings** (type=item, path=[40], 9 field, 11 c-node)
- [ ] **Send Email** (type=doit, path=[40], 13 field, 18 c-node)

#### Tools > RoMON  (`roteros.jg`, 4 form)

- [ ] **RoMON** (type=item, path=[127, 2], 4 field, 7 c-node)
- [ ] **Ports** (type=map, path=[127, 1], 4 field, 9 c-node)
- [ ] **Discovery** (type=query, path=[127, 4], 10 field, 11 c-node)
- [ ] **Ping** (type=query, path=[127, 2], 13 field, 5 c-node)

#### Tools > Speed Test  (`roteros.jg`, 1 form)

- [ ] **Speed Test** (type=action, path=[29, 2], 15 field, 11 c-node)

### Group: (top-level, tanpa group)

#### (top-level, tanpa group) > 6to4  (`ipv6.jg`, 3 form)

- [ ] **6to4 Tunnel** (type=map, path=-, 12 field, 20 c-node)
- [ ] **IPIPv6 Tunnel** (type=map, path=-, 10 field, 16 c-node)
- [ ] **EoIPv6 Tunnel** (type=map, path=-, 18 field, 26 c-node)

#### (top-level, tanpa group) > gre6  (`ipv6.jg`, 1 form)

- [ ] **GRE6 Tunnel** (type=map, path=-, 10 field, 16 c-node)

#### (top-level, tanpa group) > PPP  (`ppp.jg`, 29 form)

- [ ] **Interface** (type=map, path=-, 13 field, 17 c-node)
- [ ] **PPP Server** (type=map, path=-, 12 field, 19 c-node)
- [ ] **PPP Client** (type=map, path=-, 25 field, 43 c-node)
- [ ] **PPP Scanner** (type=query, path=[27, 2], 8 field, 7 c-node)
- [ ] **PPP Info** (type=action, path=[27, 2], 20 field, 23 c-node)
- [ ] **PPTP Server** (type=item, path=[27, 21], 7 field, 7 c-node)
- [ ] **PPTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **PPTP Client** (type=map, path=-, 15 field, 25 c-node)
- [ ] **SSTP Server** (type=item, path=[27, 61], 13 field, 14 c-node)
- [ ] **SSTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **SSTP Client** (type=map, path=-, 24 field, 34 c-node)
- [ ] **L2TP Server** (type=item, path=[27, 31], 19 field, 25 c-node)
- [ ] **L2TP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **L2TP Client** (type=map, path=-, 23 field, 39 c-node)
- [ ] **Export .ovpn** (type=action, path=[27, 53], 6 field, 1 c-node)
- [ ] **OVPN Server Binding** (type=map, path=-, 2 field, 6 c-node)
- [ ] **OVPN Client** (type=map, path=-, 21 field, 31 c-node)
- [ ] **Import .ovpn** (type=action, path=[27, 53], 6 field, 1 c-node)
- [ ] **PPPoE Server Binding** (type=map, path=-, 6 field, 10 c-node)
- [ ] **PPPoE Client** (type=map, path=-, 22 field, 37 c-node)
- [ ] **PPPoE Scan** (type=query, path=[27, 15], 4 field, 3 c-node)
- [ ] **PPPoE Servers** (type=map, path=[27, 12], 13 field, 18 c-node)
- [ ] **OVPN Servers** (type=map, path=[27, 54], 22 field, 25 c-node)
- [ ] **Secrets** (type=map, path=[27, 101], 18 field, 26 c-node)
- [ ] **PPP Authentication&Accounting** (type=item, path=[27, 104], 5 field, 6 c-node)
- [ ] **Profiles** (type=map, path=[27, 102], 53 field, 75 c-node)
- [ ] **Active Connections** (type=map, path=[27, 103], 11 field, 14 c-node)
- [ ] **L2TP Ethernet** (type=map, path=-, 33 field, 48 c-node)
- [ ] **L2TP Secrets** (type=map, path=[27, 33], 3 field, 5 c-node)

#### (top-level, tanpa group) > Quick Set  (`roteros.jg`, 26 form)

- [ ] **CPE** (type=item, path=[120, 1], 77 field, 149 c-node)
- [ ] **PTP Bridge AP** (type=item, path=[120, 3], 52 field, 102 c-node)
- [ ] **PTP Bridge CPE** (type=item, path=[120, 9], 50 field, 85 c-node)
- [ ] **WISP AP** (type=item, path=[120, 2], 91 field, 193 c-node)
- [ ] **Home AP** (type=item, path=[120, 4], 76 field, 155 c-node)
- [ ] **Home AP** (type=item, path=[120, 17], 62 field, 135 c-node)
- [ ] **Home AP Dual** (type=item, path=[120, 7], 82 field, 171 c-node)
- [ ] **Home AP Dual** (type=item, path=[120, 15], 63 field, 140 c-node)
- [ ] **Home Mesh** (type=item, path=[120, 13], 64 field, 141 c-node)
- [ ] **LTE** (type=item, path=[120, 5], 51 field, 121 c-node)
- [ ] **LTE AP** (type=item, path=[120, 10], 87 field, 167 c-node)
- [ ] **LTE AP** (type=item, path=[120, 19], 73 field, 147 c-node)
- [ ] **LTE AP Dual** (type=item, path=[120, 11], 93 field, 183 c-node)
- [ ] **LTE AP Dual** (type=item, path=[120, 16], 74 field, 152 c-node)
- [ ] **LTE Mesh** (type=item, path=[120, 18], 75 field, 153 c-node)
- [ ] **W60G** (type=item, path=[120, 12], 20 field, 49 c-node)
- [ ] **Ethernet** (type=item, path=[120, 6], 42 field, 106 c-node)
- [ ] **CAP** (type=item, path=[120, 14], 15 field, 41 c-node)
- [ ] **CPE Connect** (type=doit, path=[120, 1], 6 field, 6 c-node)
- [ ] **PTP Connect** (type=doit, path=[120, 9], 6 field, 6 c-node)
- [ ] **Copy To ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Remove From ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Upgrade** (type=doit, path=[24, 24], 0 field, 0 c-node)
- [ ] **Countries** (type=map, path=[88, 27], 1 field, 1 c-node)
- [ ] **Countries** (type=map, path=[138, 6], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[120, 104], 1 field, 1 c-node)

#### (top-level, tanpa group) > Port Mapping  (`roteros.jg`, 1 form)

- [ ] **Port Mapping** (type=map, path=[120, 105], 5 field, 6 c-node)

#### (top-level, tanpa group) > Interfaces  (`roteros.jg`, 37 form)

- [ ] **Interface** (type=map, path=[20, 0], 33 field, 59 c-node)
- [ ] **Detect Internet State** (type=map, path=[132, 2], 2 field, 2 c-node)
- [ ] **Detect Internet** (type=item, path=[132, 1], 4 field, 5 c-node)
- [ ] **Interface Lists** (type=map, path=[20, 90], 3 field, 7 c-node)
- [ ] **Interface List** (type=map, path=[20, 91], 2 field, 7 c-node)
- [ ] **Ethernet** (type=map, path=-, 152 field, 303 c-node)
- [ ] **PWR** (type=map, path=-, 87 field, 186 c-node)
- [ ] **Power Cycle** (type=doit, path=[20, 0], 2 field, 2 c-node)
- [ ] **Cable Test** (type=action, path=[20, 0], 4 field, 6 c-node)
- [ ] **EoIP Tunnel** (type=map, path=-, 21 field, 30 c-node)
- [ ] **IP Tunnel** (type=map, path=-, 13 field, 19 c-node)
- [ ] **GRE Tunnel** (type=map, path=-, 13 field, 20 c-node)
- [ ] **VLAN** (type=map, path=-, 12 field, 16 c-node)
- [ ] **VXLAN** (type=map, path=-, 27 field, 37 c-node)
- [ ] **VTEP** (type=map, path=[20, 104], 4 field, 7 c-node)
- [ ] **FDB** (type=map, path=[20, 113], 4 field, 5 c-node)
- [ ] **VRRP** (type=map, path=-, 19 field, 29 c-node)
- [ ] **VETH** (type=map, path=-, 3 field, 6 c-node)
- [ ] **MACsec** (type=map, path=-, 7 field, 11 c-node)
- [ ] **Profiles** (type=map, path=[130, 6], 2 field, 3 c-node)
- [ ] **MACVLAN** (type=map, path=-, 4 field, 6 c-node)
- [ ] **Bonding** (type=map, path=-, 27 field, 38 c-node)
- [ ] **Monitor Slaves** (type=query, path=[20, 109], 10 field, 9 c-node)
- [ ] **Loopback** (type=map, path=-, 0 field, 0 c-node)
- [ ] **VRF** (type=map, path=-, 0 field, 0 c-node)
- [ ] **LTE** (type=map, path=-, 73 field, 205 c-node)
- [ ] **LTE Firmware Check** (type=action, path=[20, 61], 3 field, 2 c-node)
- [ ] **LTE Firmware Upgrade** (type=action, path=[20, 61], 2 field, 2 c-node)
- [ ] **LTE Cell Monitor** (type=query, path=[20, 61], 12 field, 10 c-node)
- [ ] **LTE APNs** (type=map, path=[20, 102], 15 field, 24 c-node)
- [ ] **LTE Scanner** (type=query, path=[20, 61], 8 field, 7 c-node)
- [ ] **LTE Bands** (type=map, path=[20, 85], 1 field, 1 c-node)
- [ ] **NR Bands** (type=map, path=[20, 103], 1 field, 1 c-node)
- [ ] **LTE Network Modes** (type=map, path=[20, 105], 1 field, 1 c-node)
- [ ] **Modem** (type=item, path=[20, 107], 6 field, 10 c-node)
- [ ] **Antenna Scan** (type=action, path=[20, 106], 2 field, 3 c-node)
- [ ] **PWR Configure** (type=doit, path=[20, 0], 6 field, 7 c-node)

#### (top-level, tanpa group) > LTE eSIM  (`roteros.jg`, 5 form)

- [ ] **LTE eSIM** (type=map, path=[20, 128], 6 field, 10 c-node)
- [ ] **Set Nickname** (type=doit, path=[20, 61], 2 field, 2 c-node)
- [ ] **Refresh Profile List** (type=doit, path=[20, 61], 1 field, 1 c-node)
- [ ] **Provision** (type=action, path=[20, 61], 4 field, 1 c-node)
- [ ] **eSIM ID** (type=action, path=[20, 61], 2 field, 1 c-node)

#### (top-level, tanpa group) > Bridge  (`roteros.jg`, 14 form)

- [ ] **Bridge** (type=map, path=-, 68 field, 80 c-node)
- [ ] **Settings** (type=item, path=[20, 17], 9 field, 13 c-node)
- [ ] **MLAG** (type=item, path=[16, 40], 6 field, 8 c-node)
- [ ] **Ports** (type=map, path=[16, 2], 69 field, 53 c-node)
- [ ] **VLANs** (type=map, path=[16, 13], 7 field, 20 c-node)
- [ ] **MSTIs** (type=map, path=[16, 11], 14 field, 13 c-node)
- [ ] **Port MST Overrides** (type=map, path=[16, 12], 29 field, 13 c-node)
- [ ] **MVRP Attributes** (type=map, path=[16, 14], 6 field, 6 c-node)
- [ ] **Filters** (type=map, path=[20, 31], 161 field, 187 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 30], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 29], 161 field, 187 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 28], 1 field, 1 c-node)
- [ ] **Hosts** (type=map, path=[16, 3], 10 field, 14 c-node)
- [ ] **MDB** (type=map, path=[16, 9], 6 field, 12 c-node)

#### (top-level, tanpa group) > Mesh  (`roteros.jg`, 4 form)

- [ ] **Mesh** (type=map, path=-, 17 field, 21 c-node)
- [ ] **Mesh Traceroute** (type=query, path=[135, 8], 6 field, 3 c-node)
- [ ] **Ports** (type=map, path=[135, 6], 8 field, 14 c-node)
- [ ] **FDB** (type=map, path=[135, 7], 10 field, 11 c-node)

#### (top-level, tanpa group) > Marks  (`roteros.jg`, 2 form)

- [ ] **Flow Mark** (type=map, path=[20, 13], 1 field, 1 c-node)
- [ ] **Conn Mark** (type=map, path=[20, 14], 1 field, 1 c-node)

#### (top-level, tanpa group) > Dot1X  (`roteros.jg`, 4 form)

- [ ] **Client** (type=map, path=[130, 4], 7 field, 12 c-node)
- [ ] **Server** (type=map, path=[130, 2], 16 field, 25 c-node)
- [ ] **State** (type=map, path=[130, 1], 2 field, 2 c-node)
- [ ] **Active** (type=map, path=[130, 3], 6 field, 6 c-node)

#### (top-level, tanpa group) > Queues  (`roteros.jg`, 4 form)

- [ ] **Simple Queues** (type=map, path=[20, 9], 65 field, 129 c-node)
- [ ] **Interface Queues** (type=map, path=[20, 0], 4 field, 4 c-node)
- [ ] **Queue Tree** (type=map, path=[20, 12], 22 field, 38 c-node)
- [ ] **Queue Types** (type=map, path=[20, 10], 50 field, 5 c-node)

#### (top-level, tanpa group) > About  (`roteros.jg`, 1 form)

- [ ] **About** (type=item, path=[24, 2], 5 field, 7 c-node)

#### (top-level, tanpa group) > Files  (`roteros.jg`, 17 form)

- [ ] **File** (type=map, path=[72], 15 field, 32 c-node)
- [ ] **Backup** (type=doit, path=[67], 4 field, 6 c-node)
- [ ] **Restore** (type=doit, path=[67], 2 field, 2 c-node)
- [ ] **Cloud Backup** (type=map, path=[123, 2], 6 field, 8 c-node)
- [ ] **Upload Backup** (type=action, path=[123, 2], 6 field, 2 c-node)
- [ ] **Download Backup** (type=action, path=[123, 2], 5 field, 2 c-node)
- [ ] **Remove Backup** (type=action, path=[123, 2], 2 field, 1 c-node)
- [ ] **Text File** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Directory** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Store** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Package** (type=map, path=-, 3 field, 3 c-node)
- [ ] **Backup** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Script** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Support Info** (type=map, path=-, 0 field, 0 c-node)
- [ ] **SSH Key** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Sync** (type=map, path=[145, 1], 8 field, 13 c-node)
- [ ] **Rsync Daemon** (type=item, path=[145, 2], 1 field, 1 c-node)

#### (top-level, tanpa group) > Log  (`roteros.jg`, 1 form)

- [ ] **Log** (type=map, path=[3, 4], 4 field, 10 c-node)

#### (top-level, tanpa group) > RADIUS  (`roteros.jg`, 2 form)

- [ ] **RADIUS** (type=map, path=[5, 1], 25 field, 42 c-node)
- [ ] **Incoming** (type=item, path=[5, 3], 7 field, 10 c-node)

#### (top-level, tanpa group) > LCD  (`roteros.jg`, 5 form)

- [ ] **LCD** (type=item, path=[124, 1], 9 field, 15 c-node)
- [ ] **Pin** (type=item, path=[124, 1], 2 field, 2 c-node)
- [ ] **LCD Screen List** (type=map, path=[124, 2], 2 field, 4 c-node)
- [ ] **LCD Interface List** (type=map, path=[124, 3], 4 field, 9 c-node)
- [ ] **LCD Page List** (type=map, path=[124, 4], 1 field, 3 c-node)

#### (top-level, tanpa group) > New Terminal  (`roteros.jg`, 1 form)

- [ ] **Terminal** (type=alias, path=-, 0 field, 0 c-node)

#### (top-level, tanpa group) > Partition  (`roteros.jg`, 5 form)

- [ ] **Partitions** (type=map, path=[92, 1], 6 field, 9 c-node)
- [ ] **Repartition** (type=doit, path=[92, 1], 1 field, 1 c-node)
- [ ] **Copy To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Save Config To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Restore Config From** (type=action, path=[92, 1], 2 field, 1 c-node)

#### (top-level, tanpa group) > Disk BTRFS  (`roteros.jg`, 7 form)

- [ ] **Disk BTRFS** (type=map, path=[79, 7], 17 field, 32 c-node)
- [ ] **Add Device** (type=doit, path=[79, 7], 2 field, 2 c-node)
- [ ] **Remove Device** (type=doit, path=[79, 7], 2 field, 2 c-node)
- [ ] **Replace Device** (type=doit, path=[79, 7], 3 field, 3 c-node)
- [ ] **Balance Start** (type=doit, path=[79, 7], 4 field, 4 c-node)
- [ ] **Subvolume** (type=map, path=[79, 8], 26 field, 27 c-node)
- [ ] **Transfer** (type=map, path=[79, 9], 11 field, 12 c-node)

#### (top-level, tanpa group) > Make Supout.rif  (`roteros.jg`, 1 form)

- [ ] **Make it!** (type=action, path=[24, 25], 2 field, 1 c-node)

#### (top-level, tanpa group) > WireGuard  (`roteros.jg`, 4 form)

- [ ] **WireGuard** (type=map, path=-, 5 field, 8 c-node)
- [ ] **WG Export** (type=doit, path=[20, 110], 2 field, 2 c-node)
- [ ] **WG Import** (type=doit, path=[20, 110], 1 field, 1 c-node)
- [ ] **Peers** (type=map, path=[20, 110], 24 field, 34 c-node)

#### (top-level, tanpa group) > WiFi  (`wave2.jg`, 27 form)

- [ ] **WiFi** (type=map, path=-, 141 field, 287 c-node)
- [ ] **CAP** (type=item, path=[138, 15], 13 field, 23 c-node)
- [ ] **WPS Client** (type=action, path=[138, 11], 11 field, 8 c-node)
- [ ] **Scan** (type=query, path=[138, 2], 9 field, 9 c-node)
- [ ] **Freq. Usage** (type=query, path=[138, 3], 10 field, 9 c-node)
- [ ] **Sniffer** (type=query, path=[138, 21], 13 field, 7 c-node)
- [ ] **Flat Snoop** (type=query, path=[138, 28], 34 field, 33 c-node)
- [ ] **Configuration** (type=map, path=[138, 13], 123 field, 251 c-node)
- [ ] **Channel** (type=map, path=[138, 14], 10 field, 20 c-node)
- [ ] **Security** (type=map, path=[138, 12], 33 field, 74 c-node)
- [ ] **Multi Passphrase Group** (type=map, path=[138, 31], 6 field, 11 c-node)
- [ ] **(tanpa judul)** (type=map, path=[138, 32], 1 field, 1 c-node)
- [ ] **AAA** (type=map, path=[138, 9], 8 field, 17 c-node)
- [ ] **Datapath** (type=map, path=[138, 19], 9 field, 23 c-node)
- [ ] **Interworking** (type=map, path=[138, 20], 42 field, 74 c-node)
- [ ] **Steering** (type=map, path=[138, 26], 4 field, 10 c-node)
- [ ] **Neighbor Group** (type=map, path=[138, 27], 2 field, 4 c-node)
- [ ] **Registration** (type=map, path=[138, 4], 18 field, 23 c-node)
- [ ] **Access List** (type=map, path=[138, 8], 19 field, 42 c-node)
- [ ] **Provisioning** (type=map, path=[138, 18], 12 field, 23 c-node)
- [ ] **Radios** (type=map, path=[138, 10], 25 field, 34 c-node)
- [ ] **Remote CAP** (type=map, path=[138, 17], 8 field, 11 c-node)
- [ ] **Set Identity** (type=doit, path=[138, 17], 2 field, 2 c-node)
- [ ] **CAPsMAN** (type=item, path=[138, 16], 9 field, 13 c-node)
- [ ] **Connect** (type=doit, path=[138, 2], 2 field, 2 c-node)
- [ ] **Countries** (type=map, path=[138, 25], 1 field, 1 c-node)
- [ ] **All Countries** (type=map, path=[138, 6], 1 field, 1 c-node)

#### (top-level, tanpa group) > ZeroTier  (`zerotier.jg`, 3 form)

- [ ] **ZeroTier** (type=map, path=-, 13 field, 16 c-node)
- [ ] **Instance** (type=map, path=[149, 1], 10 field, 15 c-node)
- [ ] **Peer** (type=map, path=[149, 5], 6 field, 7 c-node)

## Checklist paritas — 6.49.23 (116 menu, 541 form, 7526 field)

### Group: IP

#### IP > DHCP Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 1], 17 field, 36 c-node)
- [ ] **DHCP Client Options** (type=map, path=[43, 5], 4 field, 5 c-node)

#### IP > DHCP Server  (`dhcp.jg`, 9 form)

- [ ] **DHCP** (type=map, path=[23, 0], 21 field, 32 c-node)
- [ ] **DHCP Config** (type=item, path=[23, 5], 1 field, 1 c-node)
- [ ] **DHCP Setup** (type=setup, path=[23, 0], 7 field, 16 c-node)
- [ ] **Networks** (type=map, path=[23, 2], 13 field, 22 c-node)
- [ ] **Leases** (type=map, path=[23, 1], 28 field, 49 c-node)
- [ ] **Options** (type=map, path=[23, 6], 4 field, 4 c-node)
- [ ] **Option Sets** (type=map, path=[23, 9], 2 field, 3 c-node)
- [ ] **Vendor Classes** (type=map, path=[23, 13], 4 field, 5 c-node)
- [ ] **Alerts** (type=map, path=[43, 3], 5 field, 11 c-node)

#### IP > DHCP Relay  (`dhcp.jg`, 1 form)

- [ ] **DHCP Relay** (type=map, path=[23, 4], 9 field, 19 c-node)

#### IP > Hotspot  (`hotspot.jg`, 12 form)

- [ ] **Servers** (type=map, path=[63, 11], 11 field, 18 c-node)
- [ ] **Hotspot Setup** (type=setup, path=[63], 11 field, 22 c-node)
- [ ] **Server Profiles** (type=map, path=[63, 14], 28 field, 55 c-node)
- [ ] **Users** (type=map, path=[63, 1], 18 field, 31 c-node)
- [ ] **User Profiles** (type=map, path=[63, 3], 32 field, 51 c-node)
- [ ] **Active** (type=map, path=[63, 13], 20 field, 30 c-node)
- [ ] **Hosts** (type=map, path=[63, 8], 18 field, 30 c-node)
- [ ] **IP Bindings** (type=map, path=[63, 10], 6 field, 8 c-node)
- [ ] **Service Ports** (type=map, path=[63, 9], 2 field, 4 c-node)
- [ ] **Walled Garden** (type=map, path=[96, 4], 23 field, 31 c-node)
- [ ] **Walled Garden IP List** (type=map, path=[63, 12], 23 field, 28 c-node)
- [ ] **Cookies** (type=map, path=[63, 5], 5 field, 5 c-node)

#### IP > Addresses  (`roteros.jg`, 1 form)

- [ ] **Address** (type=map, path=[20, 1], 3 field, 7 c-node)

#### IP > Routes  (`roteros.jg`, 4 form)

- [ ] **Routes** (type=map, path=[44, 1], 46 field, 74 c-node)
- [ ] **Nexthops** (type=map, path=[44, 2], 8 field, 10 c-node)
- [ ] **Rules** (type=map, path=[44, 10], 10 field, 14 c-node)
- [ ] **VRF** (type=map, path=[44, 15], 22 field, 31 c-node)

#### IP > Pool  (`roteros.jg`, 2 form)

- [ ] **Pools** (type=map, path=[84, 2], 3 field, 5 c-node)
- [ ] **Used Addresses** (type=map, path=[84, 1], 4 field, 4 c-node)

#### IP > ARP  (`roteros.jg`, 1 form)

- [ ] **ARP List** (type=map, path=[20, 8], 8 field, 19 c-node)

#### IP > Firewall  (`roteros.jg`, 14 form)

- [ ] **Filter Rules** (type=map, path=[20, 3], 172 field, 229 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 2], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 5], 168 field, 223 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 4], 1 field, 1 c-node)
- [ ] **Mangle** (type=map, path=[20, 7], 184 field, 231 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 6], 1 field, 1 c-node)
- [ ] **Raw** (type=map, path=[20, 87], 127 field, 179 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 86], 1 field, 1 c-node)
- [ ] **Service Ports** (type=map, path=[20, 33], 4 field, 9 c-node)
- [ ] **Connections** (type=map, path=[20, 32], 31 field, 40 c-node)
- [ ] **Tracking** (type=item, path=[20, 17], 16 field, 19 c-node)
- [ ] **Address Lists** (type=map, path=[20, 35], 6 field, 12 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 34], 1 field, 1 c-node)
- [ ] **Layer7 Protocols** (type=map, path=[20, 45], 2 field, 3 c-node)

#### IP > Socks  (`roteros.jg`, 4 form)

- [ ] **Settings** (type=item, path=[42, 3], 6 field, 6 c-node)
- [ ] **Access** (type=map, path=[42, 5], 16 field, 20 c-node)
- [ ] **Connections** (type=map, path=[42, 4], 11 field, 15 c-node)
- [ ] **Users** (type=map, path=[42, 6], 4 field, 5 c-node)

#### IP > SMB  (`roteros.jg`, 3 form)

- [ ] **Settings** (type=item, path=[122, 1], 5 field, 6 c-node)
- [ ] **Shares** (type=map, path=[122, 3], 3 field, 7 c-node)
- [ ] **Users** (type=map, path=[122, 2], 3 field, 5 c-node)

#### IP > UPnP  (`roteros.jg`, 2 form)

- [ ] **UPnP Settings** (type=item, path=[28, 0], 3 field, 3 c-node)
- [ ] **Interfaces** (type=map, path=[28, 0], 4 field, 8 c-node)

#### IP > Traffic Flow  (`roteros.jg`, 2 form)

- [ ] **Traffic Flow Settings** (type=item, path=[97, 1], 48 field, 57 c-node)
- [ ] **Targets** (type=map, path=[97, 2], 8 field, 14 c-node)

#### IP > Accounting  (`roteros.jg`, 3 form)

- [ ] **Traffic Accounting** (type=item, path=[46], 3 field, 3 c-node)
- [ ] **Snapshot** (type=map, path=[46], 4 field, 5 c-node)
- [ ] **Web Access** (type=item, path=[50], 2 field, 2 c-node)

#### IP > Services  (`roteros.jg`, 1 form)

- [ ] **Services** (type=map, path=[68, 1], 7 field, 12 c-node)

#### IP > Packing  (`roteros.jg`, 1 form)

- [ ] **IP Packing** (type=map, path=[10, 2], 4 field, 5 c-node)

#### IP > Neighbors  (`roteros.jg`, 2 form)

- [ ] **Neighbors** (type=map, path=[10, 1], 14 field, 20 c-node)
- [ ] **Discovery Settings** (type=item, path=[20, 17], 4 field, 4 c-node)

#### IP > DNS  (`roteros.jg`, 3 form)

- [ ] **Settings** (type=item, path=[14, 2], 17 field, 24 c-node)
- [ ] **Static** (type=map, path=[14, 3], 18 field, 9 c-node)
- [ ] **Cache** (type=map, path=[14, 1], 15 field, 20 c-node)

#### IP > SNMP  (`roteros.jg`, 3 form)

- [ ] **SNMP Settings** (type=item, path=[34], 14 field, 19 c-node)
- [ ] **Communities** (type=map, path=[34, 1], 11 field, 17 c-node)
- [ ] **Trap Generators** (type=map, path=[34, 2], 1 field, 1 c-node)

#### IP > TFTP  (`roteros.jg`, 2 form)

- [ ] **TFTP Rules** (type=map, path=[64, 1], 8 field, 11 c-node)
- [ ] **Settings** (type=item, path=[64, 2], 1 field, 2 c-node)

#### IP > Web Proxy  (`roteros.jg`, 7 form)

- [ ] **Web Proxy Settings** (type=item, path=[96, 1], 49 field, 68 c-node)
- [ ] **Access** (type=map, path=[96, 3], 27 field, 36 c-node)
- [ ] **Cache** (type=map, path=[96, 5], 25 field, 34 c-node)
- [ ] **Direct** (type=map, path=[96, 6], 25 field, 34 c-node)
- [ ] **Connections** (type=map, path=[96, 1], 10 field, 12 c-node)
- [ ] **Cache Contents** (type=map, path=[96, 8], 4 field, 4 c-node)
- [ ] **(tanpa judul)** (type=map, path=[96, 7], 1 field, 1 c-node)

#### IP > Settings  (`roteros.jg`, 1 form)

- [ ] **IP Settings** (type=item, path=[20, 17], 18 field, 25 c-node)

#### IP > Kid Control  (`roteros.jg`, 2 form)

- [ ] **Kids** (type=map, path=[134, 2], 21 field, 69 c-node)
- [ ] **Devices** (type=map, path=[134, 1], 13 field, 19 c-node)

#### IP > Cloud  (`roteros.jg`, 1 form)

- [ ] **Cloud** (type=item, path=[123, 1], 9 field, 12 c-node)

#### IP > IPsec  (`secure.jg`, 12 form)

- [ ] **Policies** (type=map, path=[85, 1], 23 field, 44 c-node)
- [ ] **Statistics** (type=item, path=[85, 8], 25 field, 31 c-node)
- [ ] **Proposals** (type=map, path=[85, 7], 5 field, 7 c-node)
- [ ] **Groups** (type=map, path=[85, 10], 1 field, 2 c-node)
- [ ] **Peers** (type=map, path=[85, 4], 12 field, 18 c-node)
- [ ] **Identities** (type=map, path=[85, 14], 21 field, 21 c-node)
- [ ] **Settings** (type=item, path=[85, 12], 3 field, 3 c-node)
- [ ] **Profiles** (type=map, path=[85, 13], 11 field, 15 c-node)
- [ ] **Active Peers** (type=map, path=[85, 9], 17 field, 26 c-node)
- [ ] **Mode Configs** (type=map, path=[85, 6], 14 field, 27 c-node)
- [ ] **Installed SAs** (type=map, path=[85, 2], 22 field, 31 c-node)
- [ ] **Keys** (type=map, path=[85, 5], 11 field, 14 c-node)

#### IP > SSH  (`secure.jg`, 1 form)

- [ ] **SSH** (type=item, path=[8, 2], 7 field, 10 c-node)

### Group: IPv6

#### IPv6 > DHCP Client  (`dhcp.jg`, 2 form)

- [ ] **DHCP Client** (type=map, path=[43, 4], 18 field, 33 c-node)
- [ ] **Client Options** (type=map, path=[43, 6], 4 field, 5 c-node)

#### IPv6 > DHCP Server  (`dhcp.jg`, 4 form)

- [ ] **DHCP** (type=map, path=[23, 8], 8 field, 13 c-node)
- [ ] **Bindings** (type=map, path=[23, 7], 15 field, 25 c-node)
- [ ] **Options** (type=map, path=[23, 11], 4 field, 4 c-node)
- [ ] **Option Sets** (type=map, path=[23, 12], 2 field, 3 c-node)

#### IPv6 > DHCP Relay  (`dhcp.jg`, 1 form)

- [ ] **DHCP Relay** (type=map, path=[23, 10], 9 field, 16 c-node)

### Group: MPLS

#### MPLS > MPLS  (`mpls.jg`, 10 form)

- [ ] **LDP Interface** (type=map, path=[44, 241], 5 field, 8 c-node)
- [ ] **MPLS Settings** (type=item, path=[44, 244], 2 field, 2 c-node)
- [ ] **LDP Settings** (type=item, path=[44, 240], 8 field, 8 c-node)
- [ ] **LDP Neighbor** (type=map, path=[44, 246], 9 field, 15 c-node)
- [ ] **Accept Filter** (type=map, path=[44, 247], 3 field, 5 c-node)
- [ ] **Advertise Filter** (type=map, path=[44, 248], 3 field, 5 c-node)
- [ ] **Forwarding Table** (type=map, path=[44, 243], 18 field, 28 c-node)
- [ ] **MPLS Interface** (type=map, path=[44, 250], 2 field, 4 c-node)
- [ ] **Local Bindings** (type=map, path=[44, 242], 8 field, 16 c-node)
- [ ] **Remote Bindings** (type=map, path=[44, 245], 7 field, 13 c-node)

#### MPLS > VPLS  (`mpls.jg`, 3 form)

- [ ] **VPLS** (type=map, path=-, 25 field, 36 c-node)
- [ ] **BGP VPLS** (type=map, path=[44, 251], 27 field, 36 c-node)
- [ ] **Cisco BGP VPLS** (type=map, path=[44, 53], 32 field, 43 c-node)

#### MPLS > Traffic Eng  (`mpls.jg`, 5 form)

- [ ] **Interface** (type=map, path=[44, 252], 12 field, 15 c-node)
- [ ] **Tunnel Path** (type=map, path=[44, 52], 18 field, 26 c-node)
- [ ] **Path State** (type=map, path=[44, 253], 21 field, 28 c-node)
- [ ] **Resv. State** (type=map, path=[44, 50], 13 field, 16 c-node)
- [ ] **Traffic Eng Interface** (type=map, path=-, 40 field, 51 c-node)

### Group: Routing

#### Routing > Filters  (`roting4.jg`, 2 form)

- [ ] **Route Filters** (type=map, path=[44, 8], 147 field, 180 c-node)
- [ ] **Route Chain** (type=map, path=[44, 9], 1 field, 1 c-node)

#### Routing > RIP  (`roting4.jg`, 8 form)

- [ ] **Interfaces** (type=map, path=[44, 104], 14 field, 20 c-node)
- [ ] **RIP Settings** (type=item, path=[44, 103], 14 field, 17 c-node)
- [ ] **Networks** (type=map, path=[44, 107], 1 field, 3 c-node)
- [ ] **Keys** (type=map, path=[44, 109], 6 field, 7 c-node)
- [ ] **RIP Key Chain** (type=map, path=[44, 108], 1 field, 1 c-node)
- [ ] **Neighbours** (type=map, path=[44, 105], 1 field, 2 c-node)
- [ ] **Routes** (type=map, path=[44, 106], 11 field, 11 c-node)
- [ ] **Prefix List Chain** (type=map, path=[44, 14], 1 field, 1 c-node)

#### Routing > OSPF  (`roting4.jg`, 13 form)

- [ ] **Interfaces** (type=map, path=[44, 121], 24 field, 32 c-node)
- [ ] **Instances** (type=map, path=[44, 120], 29 field, 39 c-node)
- [ ] **Networks** (type=map, path=[44, 124], 2 field, 5 c-node)
- [ ] **Areas** (type=map, path=[44, 122], 11 field, 20 c-node)
- [ ] **Area Ranges** (type=map, path=[44, 127], 4 field, 8 c-node)
- [ ] **Virtual Links** (type=map, path=[44, 123], 7 field, 11 c-node)
- [ ] **Neighbors** (type=map, path=[44, 125], 13 field, 15 c-node)
- [ ] **NBMA Neighbors** (type=map, path=[44, 126], 4 field, 6 c-node)
- [ ] **Sham Links** (type=map, path=[44, 133], 5 field, 8 c-node)
- [ ] **LSA** (type=map, path=[44, 129], 10 field, 10 c-node)
- [ ] **Routes** (type=map, path=[44, 130], 7 field, 12 c-node)
- [ ] **AS Border Routers** (type=map, path=[44, 132], 6 field, 10 c-node)
- [ ] **Area Border Routers** (type=map, path=[44, 131], 7 field, 12 c-node)

#### Routing > OSPFv3  (`roting4.jg`, 11 form)

- [ ] **Interfaces** (type=map, path=[44, 136], 21 field, 28 c-node)
- [ ] **Instances** (type=map, path=[44, 135], 19 field, 26 c-node)
- [ ] **Areas** (type=map, path=[44, 137], 11 field, 20 c-node)
- [ ] **Area Ranges** (type=map, path=[44, 141], 4 field, 8 c-node)
- [ ] **Virtual Links** (type=map, path=[44, 138], 4 field, 6 c-node)
- [ ] **Neighbors** (type=map, path=[44, 139], 13 field, 15 c-node)
- [ ] **NBMA Neighbors** (type=map, path=[44, 140], 4 field, 6 c-node)
- [ ] **LSA** (type=map, path=[44, 143], 10 field, 10 c-node)
- [ ] **Routes** (type=map, path=[44, 144], 7 field, 12 c-node)
- [ ] **AS Border Routers** (type=map, path=[44, 146], 6 field, 10 c-node)
- [ ] **OSPFv3 Routers** (type=map, path=[44, 145], 7 field, 12 c-node)

#### Routing > BGP  (`roting4.jg`, 7 form)

- [ ] **Instances** (type=map, path=[44, 101], 19 field, 24 c-node)
- [ ] **VRFs** (type=map, path=[44, 113], 9 field, 14 c-node)
- [ ] **Peers** (type=map, path=[44, 102], 47 field, 67 c-node)
- [ ] **Networks** (type=map, path=[44, 111], 3 field, 6 c-node)
- [ ] **Aggregates** (type=map, path=[44, 110], 10 field, 14 c-node)
- [ ] **VPN4 Routes** (type=map, path=[44, 16], 29 field, 38 c-node)
- [ ] **Advertisements** (type=map, path=[44, 112], 16 field, 23 c-node)

#### Routing > MME  (`roting4.jg`, 4 form)

- [ ] **Interface** (type=map, path=[44, 151], 5 field, 8 c-node)
- [ ] **Settings** (type=item, path=[44, 150], 8 field, 10 c-node)
- [ ] **Networks** (type=map, path=[44, 152], 1 field, 2 c-node)
- [ ] **Originators** (type=map, path=[44, 153], 4 field, 6 c-node)

#### Routing > RIPng  (`roting4.jg`, 3 form)

- [ ] **Interfaces** (type=map, path=[44, 201], 9 field, 13 c-node)
- [ ] **RIPng Settings** (type=item, path=[44, 200], 13 field, 15 c-node)
- [ ] **Routes** (type=map, path=[44, 203], 11 field, 11 c-node)

#### Routing > Prefix Lists  (`roting4.jg`, 1 form)

- [ ] **Prefix Lists** (type=map, path=[44, 13], 9 field, 14 c-node)

#### Routing > BFD  (`roting4.jg`, 2 form)

- [ ] **Interfaces** (type=map, path=[115, 1], 4 field, 7 c-node)
- [ ] **Neighbors** (type=map, path=[115, 2], 16 field, 22 c-node)

### Group: Switch

#### Switch > Settings  (`roteros.jg`, 1 form)

- [ ] **Switch Settings** (type=item, path=[20, 51], 30 field, 44 c-node)

#### Switch > Ports  (`roteros.jg`, 4 form)

- [ ] **Ports** (type=map, path=[20, 74], 73 field, 101 c-node)
- [ ] **Trunk** (type=map, path=[20, 81], 2 field, 4 c-node)
- [ ] **Port Isolation** (type=map, path=[20, 78], 12 field, 17 c-node)
- [ ] **Port Leakage** (type=map, path=[20, 79], 12 field, 16 c-node)

#### Switch > VLAN  (`roteros.jg`, 7 form)

- [ ] **VLAN** (type=map, path=[20, 67], 7 field, 12 c-node)
- [ ] **Eg. VLAN Tag** (type=map, path=[20, 68], 2 field, 7 c-node)
- [ ] **In. VLAN Tran.** (type=map, path=[20, 69], 23 field, 32 c-node)
- [ ] **Eg. VLAN Tran.** (type=map, path=[20, 70], 20 field, 29 c-node)
- [ ] **1:1 VLAN Switching** (type=map, path=[20, 72], 3 field, 6 c-node)
- [ ] **MAC Based VLAN** (type=map, path=[20, 71], 3 field, 6 c-node)
- [ ] **Protocol Based VLAN** (type=map, path=[20, 73], 9 field, 16 c-node)

#### Switch > FDBs  (`roteros.jg`, 3 form)

- [ ] **Unicast FDB** (type=map, path=[20, 64], 9 field, 17 c-node)
- [ ] **Multicast FDB** (type=map, path=[20, 65], 7 field, 12 c-node)
- [ ] **Reserved FDB** (type=map, path=[20, 66], 5 field, 8 c-node)

#### Switch > QoS  (`roteros.jg`, 5 form)

- [ ] **Shaper** (type=map, path=[20, 77], 5 field, 8 c-node)
- [ ] **Ingress Port Policer** (type=map, path=[20, 83], 13 field, 16 c-node)
- [ ] **QoS Groups** (type=map, path=[20, 76], 9 field, 11 c-node)
- [ ] **QoS DSCP Map** (type=map, path=[20, 75], 6 field, 8 c-node)
- [ ] **Policer QoS Map** (type=map, path=[20, 84], 7 field, 10 c-node)

#### Switch > ACL  (`roteros.jg`, 2 form)

- [ ] **ACL** (type=map, path=[20, 80], 111 field, 141 c-node)
- [ ] **Policer** (type=map, path=[20, 82], 26 field, 32 c-node)

### Group: System

#### System > Ports  (`roteros.jg`, 3 form)

- [ ] **Ports** (type=map, path=[52, 1], 9 field, 14 c-node)
- [ ] **Firmware** (type=item, path=[6, 1], 2 field, 2 c-node)
- [ ] **Remote Access** (type=map, path=[83, 1], 13 field, 19 c-node)

#### System > Special Login  (`roteros.jg`, 1 form)

- [ ] **Special Login** (type=map, path=[48, 4], 2 field, 3 c-node)

#### System > Identity  (`roteros.jg`, 1 form)

- [ ] **Identity** (type=item, path=[24, 1], 2 field, 2 c-node)

#### System > Note  (`roteros.jg`, 1 form)

- [ ] **System Note** (type=item, path=[48, 5], 2 field, 2 c-node)

#### System > Clock  (`roteros.jg`, 2 form)

- [ ] **Clock** (type=item, path=[24, 0], 10 field, 14 c-node)
- [ ] **Timezone** (type=map, path=[24, 7], 1 field, 1 c-node)

#### System > SNTP Client  (`roteros.jg`, 1 form)

- [ ] **SNTP Client** (type=item, path=[24, 9], 21 field, 30 c-node)

#### System > Resources  (`roteros.jg`, 7 form)

- [ ] **Resources** (type=item, path=[24, 2], 20 field, 33 c-node)
- [ ] **PCI** (type=map, path=[24, 5], 9 field, 11 c-node)
- [ ] **USB** (type=map, path=[24, 6], 9 field, 11 c-node)
- [ ] **CPU** (type=map, path=[24, 2], 4 field, 5 c-node)
- [ ] **IRQ** (type=map, path=[20, 57], 7 field, 10 c-node)
- [ ] **RPS** (type=map, path=[20, 58], 1 field, 2 c-node)
- [ ] **Hardware** (type=item, path=[24, 10], 1 field, 1 c-node)

#### System > License  (`roteros.jg`, 4 form)

- [ ] **License** (type=item, path=[65], 9 field, 20 c-node)
- [ ] **License** (type=item, path=[65], 5 field, 7 c-node)
- [ ] **Renew License** (type=action, path=[65], 4 field, 2 c-node)
- [ ] **Upgrade/Get New Key...** (type=action, path=[55], 7 field, 2 c-node)

#### System > Packages  (`roteros.jg`, 3 form)

- [ ] **Packages** (type=map, path=[24, 23], 5 field, 16 c-node)
- [ ] **Check Installation** (type=action, path=[24, 23], 1 field, 1 c-node)
- [ ] **Check For Updates** (type=item, path=[24, 24], 6 field, 20 c-node)

#### System > Auto Upgrade  (`roteros.jg`, 3 form)

- [ ] **Available Packages** (type=map, path=[72, 3], 7 field, 10 c-node)
- [ ] **Upgrade Package Sources** (type=map, path=[72, 2], 3 field, 3 c-node)
- [ ] **Mirror** (type=item, path=[72, 4], 7 field, 9 c-node)

#### System > Logging  (`roteros.jg`, 4 form)

- [ ] **Rules** (type=map, path=[3, 2], 3 field, 7 c-node)
- [ ] **Actions** (type=map, path=[3, 1], 19 field, 9 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 3], 1 field, 1 c-node)
- [ ] **(tanpa judul)** (type=map, path=[3, 5], 1 field, 1 c-node)

#### System > History  (`roteros.jg`, 1 form)

- [ ] **History** (type=map, path=[17], 5 field, 5 c-node)

#### System > Console  (`roteros.jg`, 3 form)

- [ ] **Console** (type=map, path=[24, 15], 5 field, 10 c-node)
- [ ] **Screen** (type=item, path=[24, 16], 2 field, 2 c-node)
- [ ] **Console** (type=map, path=[24, 15], 5 field, 6 c-node)

#### System > Scripts  (`roteros.jg`, 3 form)

- [ ] **Scripts** (type=map, path=[48, 101], 7 field, 13 c-node)
- [ ] **Jobs** (type=map, path=[48, 102], 6 field, 6 c-node)
- [ ] **Environment** (type=map, path=[48, 8], 3 field, 3 c-node)

#### System > Scheduler  (`roteros.jg`, 1 form)

- [ ] **Scheduler** (type=map, path=[48, 3], 9 field, 15 c-node)

#### System > Watchdog  (`roteros.jg`, 1 form)

- [ ] **Watchdog** (type=item, path=[129, 1], 11 field, 18 c-node)

#### System > Health  (`roteros.jg`, 3 form)

- [ ] **System Health** (type=map, path=[24, 29], 8 field, 10 c-node)
- [ ] **Settings** (type=item, path=[24, 14], 8 field, 16 c-node)
- [ ] **System Health** (type=item, path=[24, 14], 12 field, 21 c-node)

#### System > Reboot  (`roteros.jg`, 1 form)

- [ ] **Reboot** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Shutdown  (`roteros.jg`, 1 form)

- [ ] **Shutdown** (type=doit, path=[24], 0 field, 0 c-node)

#### System > Reset Configuration  (`roteros.jg`, 2 form)

- [ ] **Reset Configuration** (type=doit, path=[24], 5 field, 5 c-node)
- [ ] **Default Configuration** (type=item, path=[24, 8], 1 field, 1 c-node)

#### System > Users  (`roteros.jg`, 9 form)

- [ ] **(tanpa judul)** (type=map, path=[13, 3], 3 field, 3 c-node)
- [ ] **Users** (type=map, path=[13, 1], 11 field, 23 c-node)
- [ ] **Change Password** (type=item, path=[13, 1], 3 field, 3 c-node)
- [ ] **AAA** (type=item, path=[13, 5], 5 field, 6 c-node)
- [ ] **Groups** (type=map, path=[13, 2], 4 field, 6 c-node)
- [ ] **Skins** (type=map, path=[13, 8], 1 field, 1 c-node)
- [ ] **SSH Keys** (type=map, path=[8, 1], 4 field, 5 c-node)
- [ ] **SSH Private Keys** (type=map, path=[8, 3], 6 field, 7 c-node)
- [ ] **Active Users** (type=map, path=[13, 4], 11 field, 12 c-node)

#### System > Password  (`roteros.jg`, 2 form)

- [ ] **Password** (type=doit, path=[13, 1], 3 field, 3 c-node)
- [ ] **Change Now** (type=doit, path=[13, 1], 3 field, 5 c-node)

#### System > Certificates  (`roteros.jg`, 11 form)

- [ ] **Certificates** (type=map, path=[19, 1], 46 field, 75 c-node)
- [ ] **Create Cert. Request** (type=action, path=[19, 1], 6 field, 1 c-node)
- [ ] **Sign** (type=action, path=[19, 1], 4 field, 1 c-node)
- [ ] **Sign via SCEP** (type=doit, path=[19, 1], 3 field, 3 c-node)
- [ ] **Export** (type=doit, path=[19, 1], 4 field, 4 c-node)
- [ ] **Settings** (type=item, path=[19, 13], 3 field, 4 c-node)
- [ ] **SCEP Servers** (type=map, path=[19, 4], 5 field, 7 c-node)
- [ ] **SCEP RA** (type=map, path=[19, 11], 14 field, 19 c-node)
- [ ] **Requests** (type=map, path=[19, 5], 14 field, 19 c-node)
- [ ] **OTP** (type=map, path=[19, 6], 5 field, 6 c-node)
- [ ] **CRL** (type=map, path=[19, 12], 8 field, 13 c-node)

#### System > Disks  (`roteros.jg`, 2 form)

- [ ] **Disks** (type=map, path=[79, 1], 6 field, 7 c-node)
- [ ] **Format Drive** (type=action, path=[79, 1], 4 field, 1 c-node)

#### System > LEDs  (`roteros.jg`, 3 form)

- [ ] **Triggers** (type=map, path=[118, 2], 5 field, 11 c-node)
- [ ] **Settings** (type=item, path=[118, 3], 1 field, 1 c-node)
- [ ] **LEDs** (type=map, path=[118, 1], 1 field, 1 c-node)

#### System > RouterBOARD  (`roteros.jg`, 14 form)

- [ ] **RouterBOARD** (type=item, path=[61, 1], 5 field, 6 c-node)
- [ ] **BIOS** (type=item, path=[61, 2], 12 field, 12 c-node)
- [ ] **RouterBOARD** (type=item, path=[24, 17], 9 field, 14 c-node)
- [ ] **Settings** (type=item, path=[24, 17], 19 field, 33 c-node)
- [ ] **PoE Settings** (type=item, path=[24, 21], 2 field, 3 c-node)
- [ ] **USB** (type=item, path=[24, 22], 3 field, 7 c-node)
- [ ] **USB Power Reset** (type=doit, path=[24, 22], 2 field, 4 c-node)
- [ ] **Modem** (type=item, path=[24, 3], 1 field, 1 c-node)
- [ ] **Mode Button** (type=item, path=[24, 26], 4 field, 5 c-node)
- [ ] **Reset Button** (type=item, path=[24, 30], 4 field, 5 c-node)
- [ ] **CPU Frequency** (type=map, path=[24, 20], 1 field, 1 c-node)
- [ ] **Mem Data Rate** (type=map, path=[24, 19], 1 field, 1 c-node)
- [ ] **Boot Devices** (type=map, path=[24, 18], 1 field, 1 c-node)
- [ ] **SIM Slots** (type=map, path=[24, 4], 1 field, 1 c-node)

#### System > SwOS  (`roteros.jg`, 2 form)

- [ ] **SwOS** (type=item, path=[24, 27], 6 field, 11 c-node)
- [ ] **Upgrade** (type=action, path=[24, 27], 2 field, 3 c-node)

#### System > PTP  (`roteros.jg`, 3 form)

- [ ] **PTP** (type=map, path=[137, 1], 17 field, 24 c-node)
- [ ] **Port** (type=map, path=[137, 2], 2 field, 5 c-node)
- [ ] **Status** (type=map, path=[137, 3], 6 field, 6 c-node)

### Group: Tools

#### Tools > IP Scan  (`advtool.jg`, 1 form)

- [ ] **IP Scan** (type=query, path=[101, 1], 10 field, 7 c-node)

#### Tools > Ping Speed  (`advtool.jg`, 1 form)

- [ ] **Ping Speed** (type=action, path=[77], 6 field, 2 c-node)

#### Tools > Flood Ping  (`advtool.jg`, 1 form)

- [ ] **Flood Ping** (type=action, path=[38], 9 field, 5 c-node)

#### Tools > Netwatch  (`advtool.jg`, 1 form)

- [ ] **Netwatch** (type=map, path=[51], 8 field, 15 c-node)

#### Tools > SMS  (`advtool.jg`, 3 form)

- [ ] **SMS** (type=item, path=[41, 1], 8 field, 14 c-node)
- [ ] **Inbox** (type=map, path=[41, 1], 3 field, 3 c-node)
- [ ] **Send SMS** (type=doit, path=[41, 1], 7 field, 11 c-node)

#### Tools > WoL  (`advtool.jg`, 1 form)

- [ ] **Wake on LAN** (type=doit, path=[82], 2 field, 2 c-node)

#### Tools > Ping  (`roteros.jg`, 1 form)

- [ ] **Ping** (type=query, path=[22], 27 field, 11 c-node)

#### Tools > Traceroute  (`roteros.jg`, 1 form)

- [ ] **Traceroute** (type=query, path=[26], 31 field, 19 c-node)

#### Tools > Profile  (`roteros.jg`, 1 form)

- [ ] **Profile** (type=query, path=[49], 4 field, 3 c-node)

#### Tools > Bandwidth Test  (`roteros.jg`, 1 form)

- [ ] **Bandwidth Test** (type=action, path=[29], 25 field, 23 c-node)

#### Tools > BTest Server  (`roteros.jg`, 2 form)

- [ ] **BTest Server Settings** (type=item, path=[29, 1], 4 field, 4 c-node)
- [ ] **Sessions** (type=map, path=[29, 1], 5 field, 6 c-node)

#### Tools > Traffic Monitor  (`roteros.jg`, 1 form)

- [ ] **Traffic Monitor** (type=map, path=[20, 49], 6 field, 8 c-node)

#### Tools > Packet Sniffer  (`roteros.jg`, 5 form)

- [ ] **Packet Sniffer Settings** (type=item, path=[45, 1], 35 field, 43 c-node)
- [ ] **Packets** (type=map, path=[45, 6], 23 field, 28 c-node)
- [ ] **Connections** (type=map, path=[45, 4], 9 field, 12 c-node)
- [ ] **Hosts** (type=map, path=[45, 3], 7 field, 10 c-node)
- [ ] **Protocols** (type=map, path=[45, 2], 6 field, 6 c-node)

#### Tools > Traffic Generator  (`roteros.jg`, 7 form)

- [ ] **Traffic Generator** (type=item, path=[119, 1], 14 field, 32 c-node)
- [ ] **Inject Pcap** (type=action, path=[119, 1], 7 field, 3 c-node)
- [ ] **Quick Start** (type=query, path=[119, 1], 21 field, 19 c-node)
- [ ] **Ports** (type=map, path=[119, 8], 3 field, 6 c-node)
- [ ] **Packet Templates** (type=map, path=[119, 9], 57 field, 135 c-node)
- [ ] **Raw Packet Templates** (type=map, path=[119, 6], 17 field, 31 c-node)
- [ ] **Streams** (type=map, path=[119, 2], 9 field, 11 c-node)

#### Tools > Traffic Generator Stats  (`roteros.jg`, 4 form)

- [ ] **Streams** (type=map, path=[119, 4], 16 field, 22 c-node)
- [ ] **Latency Distribution** (type=query, path=[119, 7], 7 field, 3 c-node)
- [ ] **Ports** (type=map, path=[119, 5], 20 field, 28 c-node)
- [ ] **Raw** (type=map, path=[119, 3], 18 field, 26 c-node)

#### Tools > Torch  (`roteros.jg`, 1 form)

- [ ] **Torch** (type=query, path=[45, 5], 38 field, 18 c-node)

#### Tools > Telnet  (`roteros.jg`, 1 form)

- [ ] **Telnet** (type=termopen, path=-, 6 field, 3 c-node)

#### Tools > MAC Server  (`roteros.jg`, 4 form)

- [ ] **Active Sessions** (type=map, path=[15, 2], 3 field, 3 c-node)
- [ ] **MAC Telnet Server** (type=item, path=[15, 1], 1 field, 1 c-node)
- [ ] **MAC WinBox Server** (type=item, path=[2, 1], 1 field, 1 c-node)
- [ ] **MAC Ping Server** (type=item, path=[18], 1 field, 1 c-node)

#### Tools > Graphing  (`roteros.jg`, 7 form)

- [ ] **Interface Rules** (type=map, path=[25, 3], 4 field, 5 c-node)
- [ ] **Graphing Settings** (type=item, path=[25, 10], 1 field, 1 c-node)
- [ ] **Queue Rules** (type=map, path=[25, 2], 5 field, 6 c-node)
- [ ] **Resource Rules** (type=map, path=[25, 5], 3 field, 4 c-node)
- [ ] **Interface Graphs** (type=map, path=[25, 4], 5 field, 10 c-node)
- [ ] **Queue Graphs** (type=map, path=[25, 1], 5 field, 10 c-node)
- [ ] **Resource Graphs** (type=map, path=[25, 6], 13 field, 24 c-node)

#### Tools > Email  (`roteros.jg`, 2 form)

- [ ] **Email Settings** (type=item, path=[40], 8 field, 10 c-node)
- [ ] **Send Email** (type=doit, path=[40], 12 field, 17 c-node)

#### Tools > RoMON  (`roteros.jg`, 4 form)

- [ ] **RoMON** (type=item, path=[127, 2], 4 field, 7 c-node)
- [ ] **Ports** (type=map, path=[127, 1], 4 field, 9 c-node)
- [ ] **Discovery** (type=query, path=[127, 4], 8 field, 9 c-node)
- [ ] **Ping** (type=query, path=[127, 2], 13 field, 5 c-node)

### Group: (top-level, tanpa group)

#### (top-level, tanpa group) > PPP  (`ppp.jg`, 26 form)

- [ ] **Interface** (type=map, path=-, 9 field, 13 c-node)
- [ ] **PPP Server** (type=map, path=-, 12 field, 19 c-node)
- [ ] **PPP Client** (type=map, path=-, 25 field, 43 c-node)
- [ ] **PPP Scanner** (type=query, path=[27, 2], 8 field, 7 c-node)
- [ ] **PPP Info** (type=action, path=[27, 2], 11 field, 12 c-node)
- [ ] **PPTP Server** (type=item, path=[27, 21], 7 field, 7 c-node)
- [ ] **PPTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **PPTP Client** (type=map, path=-, 15 field, 25 c-node)
- [ ] **SSTP Server** (type=item, path=[27, 61], 13 field, 14 c-node)
- [ ] **SSTP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **SSTP Client** (type=map, path=-, 22 field, 33 c-node)
- [ ] **L2TP Server** (type=item, path=[27, 31], 13 field, 17 c-node)
- [ ] **L2TP Server Binding** (type=map, path=-, 2 field, 5 c-node)
- [ ] **L2TP Client** (type=map, path=-, 19 field, 33 c-node)
- [ ] **OVPN Server** (type=item, path=[27, 51], 12 field, 13 c-node)
- [ ] **OVPN Server Binding** (type=map, path=-, 2 field, 6 c-node)
- [ ] **OVPN Client** (type=map, path=-, 16 field, 25 c-node)
- [ ] **PPPoE Server Binding** (type=map, path=-, 5 field, 9 c-node)
- [ ] **PPPoE Client** (type=map, path=-, 20 field, 35 c-node)
- [ ] **PPPoE Scan** (type=query, path=[27, 15], 4 field, 3 c-node)
- [ ] **PPPoE Servers** (type=map, path=[27, 12], 11 field, 14 c-node)
- [ ] **Secrets** (type=map, path=[27, 101], 18 field, 26 c-node)
- [ ] **PPP Authentication&Accounting** (type=item, path=[27, 104], 4 field, 5 c-node)
- [ ] **Profiles** (type=map, path=[27, 102], 48 field, 69 c-node)
- [ ] **Active Connections** (type=map, path=[27, 103], 11 field, 14 c-node)
- [ ] **L2TP Secrets** (type=map, path=[27, 33], 2 field, 3 c-node)

#### (top-level, tanpa group) > Quick Set  (`roteros.jg`, 20 form)

- [ ] **CPE** (type=item, path=[120, 1], 77 field, 146 c-node)
- [ ] **PTP Bridge AP** (type=item, path=[120, 3], 47 field, 95 c-node)
- [ ] **PTP Bridge CPE** (type=item, path=[120, 9], 50 field, 82 c-node)
- [ ] **WISP AP** (type=item, path=[120, 2], 86 field, 186 c-node)
- [ ] **Home AP** (type=item, path=[120, 4], 71 field, 148 c-node)
- [ ] **Basic AP** (type=item, path=[120, 8], 5 field, 14 c-node)
- [ ] **Home AP Dual** (type=item, path=[120, 7], 77 field, 163 c-node)
- [ ] **Home Mesh** (type=item, path=[120, 13], 55 field, 132 c-node)
- [ ] **LTE** (type=item, path=[120, 5], 31 field, 74 c-node)
- [ ] **LTE AP** (type=item, path=[120, 10], 58 field, 109 c-node)
- [ ] **LTE AP Dual** (type=item, path=[120, 11], 64 field, 124 c-node)
- [ ] **W60G** (type=item, path=[120, 12], 20 field, 46 c-node)
- [ ] **Ethernet** (type=item, path=[120, 6], 42 field, 103 c-node)
- [ ] **CAP** (type=item, path=[120, 14], 15 field, 38 c-node)
- [ ] **CPE Connect** (type=doit, path=[120, 1], 6 field, 6 c-node)
- [ ] **PTP Connect** (type=doit, path=[120, 9], 6 field, 6 c-node)
- [ ] **Copy To ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Remove From ACL** (type=doit, path=[120, 102], 1 field, 1 c-node)
- [ ] **Upgrade** (type=doit, path=[24, 24], 0 field, 0 c-node)
- [ ] **Countries** (type=map, path=[88, 27], 1 field, 1 c-node)

#### (top-level, tanpa group) > Port Mapping  (`roteros.jg`, 1 form)

- [ ] **Port Mapping** (type=map, path=[120, 104], 5 field, 6 c-node)

#### (top-level, tanpa group) > Interfaces  (`roteros.jg`, 22 form)

- [ ] **Interface** (type=map, path=[20, 0], 29 field, 53 c-node)
- [ ] **Detect Internet** (type=item, path=[132, 1], 4 field, 5 c-node)
- [ ] **Detect Internet State** (type=map, path=[132, 2], 2 field, 2 c-node)
- [ ] **Interface Lists** (type=map, path=[20, 90], 3 field, 7 c-node)
- [ ] **Interface List** (type=map, path=[20, 91], 2 field, 7 c-node)
- [ ] **Ethernet** (type=map, path=-, 136 field, 276 c-node)
- [ ] **PWR** (type=map, path=-, 87 field, 186 c-node)
- [ ] **Power Cycle** (type=doit, path=[20, 0], 2 field, 2 c-node)
- [ ] **Cable Test** (type=action, path=[20, 0], 4 field, 6 c-node)
- [ ] **EoIP Tunnel** (type=map, path=-, 22 field, 32 c-node)
- [ ] **IP Tunnel** (type=map, path=-, 14 field, 21 c-node)
- [ ] **GRE Tunnel** (type=map, path=-, 14 field, 22 c-node)
- [ ] **VLAN** (type=map, path=-, 11 field, 15 c-node)
- [ ] **VRRP** (type=map, path=-, 16 field, 23 c-node)
- [ ] **Bonding** (type=map, path=-, 24 field, 35 c-node)
- [ ] **Monitor Slaves** (type=query, path=[20, 93], 11 field, 9 c-node)
- [ ] **LTE** (type=map, path=-, 42 field, 115 c-node)
- [ ] **LTE Cell Monitor** (type=query, path=[20, 61], 12 field, 10 c-node)
- [ ] **LTE APNs** (type=map, path=[20, 92], 14 field, 23 c-node)
- [ ] **LTE Scanner** (type=query, path=[20, 61], 8 field, 7 c-node)
- [ ] **LTE Bands** (type=map, path=[20, 85], 1 field, 1 c-node)
- [ ] **PWR Configure** (type=doit, path=[20, 0], 6 field, 7 c-node)

#### (top-level, tanpa group) > Bridge  (`roteros.jg`, 16 form)

- [ ] **Bridge** (type=map, path=-, 53 field, 60 c-node)
- [ ] **Settings** (type=item, path=[20, 17], 9 field, 13 c-node)
- [ ] **Ports** (type=map, path=[16, 2], 48 field, 49 c-node)
- [ ] **Port Extensions** (type=map, path=-, 12 field, 18 c-node)
- [ ] **Port Extender** (type=item, path=[16, 20], 3 field, 6 c-node)
- [ ] **Port Controller** (type=item, path=[16, 30], 3 field, 5 c-node)
- [ ] **PE Devices** (type=map, path=[16, 31], 10 field, 14 c-node)
- [ ] **VLANs** (type=map, path=[16, 13], 6 field, 16 c-node)
- [ ] **MSTIs** (type=map, path=[16, 11], 14 field, 23 c-node)
- [ ] **Port MST Overrides** (type=map, path=[16, 12], 15 field, 22 c-node)
- [ ] **Filters** (type=map, path=[20, 31], 161 field, 187 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 30], 1 field, 1 c-node)
- [ ] **NAT** (type=map, path=[20, 29], 161 field, 187 c-node)
- [ ] **(tanpa judul)** (type=map, path=[20, 28], 1 field, 1 c-node)
- [ ] **Hosts** (type=map, path=[16, 3], 9 field, 12 c-node)
- [ ] **MDB** (type=map, path=[16, 9], 5 field, 7 c-node)

#### (top-level, tanpa group) > Switch  (`roteros.jg`, 6 form)

- [ ] **Switch** (type=map, path=[20, 51], 5 field, 7 c-node)
- [ ] **Port** (type=map, path=[20, 55], 13 field, 20 c-node)
- [ ] **Port Isolation** (type=map, path=[20, 55], 4 field, 9 c-node)
- [ ] **Host** (type=map, path=[20, 52], 10 field, 15 c-node)
- [ ] **VLAN** (type=map, path=[20, 53], 4 field, 8 c-node)
- [ ] **Rule** (type=map, path=[20, 54], 47 field, 65 c-node)

#### (top-level, tanpa group) > Mesh  (`roteros.jg`, 4 form)

- [ ] **Mesh** (type=map, path=-, 17 field, 21 c-node)
- [ ] **Mesh Traceroute** (type=query, path=[16, 8], 6 field, 3 c-node)
- [ ] **Ports** (type=map, path=[16, 6], 8 field, 14 c-node)
- [ ] **FDB** (type=map, path=[16, 7], 10 field, 11 c-node)

#### (top-level, tanpa group) > Marks  (`roteros.jg`, 4 form)

- [ ] **Flow Mark** (type=map, path=[20, 13], 1 field, 1 c-node)
- [ ] **Conn Mark** (type=map, path=[20, 14], 1 field, 1 c-node)
- [ ] **Route Mark** (type=map, path=[44, 11], 1 field, 1 c-node)
- [ ] **Route Mark** (type=map, path=[20, 36], 1 field, 1 c-node)

#### (top-level, tanpa group) > Dot1X  (`roteros.jg`, 4 form)

- [ ] **Client** (type=map, path=[130, 4], 7 field, 12 c-node)
- [ ] **Server** (type=map, path=[130, 2], 10 field, 19 c-node)
- [ ] **State** (type=map, path=[130, 1], 2 field, 2 c-node)
- [ ] **Active** (type=map, path=[130, 3], 6 field, 6 c-node)

#### (top-level, tanpa group) > Queues  (`roteros.jg`, 4 form)

- [ ] **Simple Queues** (type=map, path=[20, 9], 65 field, 136 c-node)
- [ ] **Interface Queues** (type=map, path=[20, 0], 4 field, 4 c-node)
- [ ] **Queue Tree** (type=map, path=[20, 12], 22 field, 37 c-node)
- [ ] **Queue Types** (type=map, path=[20, 10], 23 field, 5 c-node)

#### (top-level, tanpa group) > Files  (`roteros.jg`, 14 form)

- [ ] **File** (type=map, path=[72], 10 field, 19 c-node)
- [ ] **Backup** (type=doit, path=[67], 4 field, 6 c-node)
- [ ] **Restore** (type=doit, path=[67], 2 field, 2 c-node)
- [ ] **Cloud Backup** (type=map, path=[123, 2], 6 field, 8 c-node)
- [ ] **Upload Backup** (type=action, path=[123, 2], 6 field, 2 c-node)
- [ ] **Download Backup** (type=action, path=[123, 2], 5 field, 2 c-node)
- [ ] **Remove Backup** (type=action, path=[123, 2], 2 field, 1 c-node)
- [ ] **Directory** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Store** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Package** (type=map, path=-, 3 field, 3 c-node)
- [ ] **Backup** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Script** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Support Info** (type=map, path=-, 0 field, 0 c-node)
- [ ] **SSH Key** (type=map, path=-, 0 field, 0 c-node)

#### (top-level, tanpa group) > Log  (`roteros.jg`, 1 form)

- [ ] **Log** (type=map, path=[3, 4], 4 field, 10 c-node)

#### (top-level, tanpa group) > RADIUS  (`roteros.jg`, 2 form)

- [ ] **RADIUS** (type=map, path=[5, 1], 24 field, 38 c-node)
- [ ] **Incoming** (type=item, path=[5, 3], 6 field, 9 c-node)

#### (top-level, tanpa group) > LCD  (`roteros.jg`, 5 form)

- [ ] **LCD** (type=item, path=[124, 1], 9 field, 15 c-node)
- [ ] **Pin** (type=item, path=[124, 1], 2 field, 2 c-node)
- [ ] **LCD Screen List** (type=map, path=[124, 2], 2 field, 4 c-node)
- [ ] **LCD Interface List** (type=map, path=[124, 3], 4 field, 9 c-node)
- [ ] **LCD Page List** (type=map, path=[124, 4], 1 field, 3 c-node)

#### (top-level, tanpa group) > New Terminal  (`roteros.jg`, 1 form)

- [ ] **Terminal** (type=alias, path=-, 0 field, 0 c-node)

#### (top-level, tanpa group) > MetaROUTER  (`roteros.jg`, 4 form)

- [ ] **MetaROUTERs** (type=map, path=[109, 1], 7 field, 14 c-node)
- [ ] **Import Image** (type=action, path=[109, 1], 4 field, 1 c-node)
- [ ] **Interfaces** (type=map, path=[109, 3], 6 field, 6 c-node)
- [ ] **Virtual Ethernet** (type=map, path=-, 4 field, 5 c-node)

#### (top-level, tanpa group) > Partition  (`roteros.jg`, 5 form)

- [ ] **Partitions** (type=map, path=[92, 1], 6 field, 9 c-node)
- [ ] **Repartition** (type=doit, path=[92, 1], 1 field, 1 c-node)
- [ ] **Copy To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Save Config To** (type=action, path=[92, 1], 2 field, 1 c-node)
- [ ] **Restore Config From** (type=action, path=[92, 1], 2 field, 1 c-node)

#### (top-level, tanpa group) > Make Supout.rif  (`roteros.jg`, 1 form)

- [ ] **Make it!** (type=action, path=[24, 25], 2 field, 1 c-node)

#### (top-level, tanpa group) > Wireless  (`wlan6.jg`, 48 form)

- [ ] **WiFi Interfaces** (type=map, path=-, 16 field, 30 c-node)
- [ ] **CAP** (type=item, path=[88, 24], 12 field, 20 c-node)
- [ ] **Wireless** (type=map, path=-, 4 field, 9 c-node)
- [ ] **Wireless (Hardware)** (type=map, path=-, 149 field, 218 c-node)
- [ ] **Wireless (Atheros AR5212)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5211)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Prism)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5213)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR5413)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros 11N)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9271)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9300)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR92xx)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (Atheros AR9888)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (IPQ4019)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (QCA9984)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless (QCA9888)** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Virtual** (type=map, path=-, 56 field, 48 c-node)
- [ ] **WDS** (type=map, path=-, 4 field, 5 c-node)
- [ ] **WPS Client** (type=action, path=[88, 30], 10 field, 9 c-node)
- [ ] **Setup Repeater** (type=action, path=[88, 30], 5 field, 3 c-node)
- [ ] **Scanner** (type=query, path=[88, 6], 18 field, 17 c-node)
- [ ] **Freq. Usage** (type=query, path=[88, 8], 4 field, 3 c-node)
- [ ] **Alignment** (type=query, path=[88, 5], 11 field, 10 c-node)
- [ ] **Wireless Alignment Settings** (type=item, path=[88, 5], 9 field, 10 c-node)
- [ ] **Wireless Sniffer** (type=action, path=[88, 9], 13 field, 18 c-node)
- [ ] **Wireless Sniffer Settings** (type=item, path=[88, 9], 10 field, 15 c-node)
- [ ] **Wireless Sniffed Packets** (type=map, path=[88, 9], 9 field, 9 c-node)
- [ ] **Wireless Snooper** (type=query, path=[88, 10], 12 field, 24 c-node)
- [ ] **Wireless Frequency** (type=map, path=-, 0 field, 0 c-node)
- [ ] **Wireless Network** (type=map, path=-, 24 field, 29 c-node)
- [ ] **Wireless Station** (type=map, path=-, 29 field, 36 c-node)
- [ ] **Wireless Snooper Settings** (type=item, path=[88, 10], 3 field, 4 c-node)
- [ ] **W60G** (type=map, path=-, 23 field, 41 c-node)
- [ ] **W60G Scanner** (type=query, path=[88, 33], 7 field, 6 c-node)
- [ ] **W60G Station** (type=map, path=-, 9 field, 14 c-node)
- [ ] **Nstreme Dual** (type=map, path=-, 40 field, 54 c-node)
- [ ] **Access List** (type=map, path=[88, 2], 18 field, 26 c-node)
- [ ] **Registration** (type=map, path=[88, 1], 57 field, 90 c-node)
- [ ] **Connect List** (type=map, path=[88, 15], 9 field, 13 c-node)
- [ ] **Security Profiles** (type=map, path=[88, 14], 36 field, 75 c-node)
- [ ] **Channels** (type=map, path=[88, 22], 6 field, 9 c-node)
- [ ] **Interworking Profiles** (type=map, path=[88, 25], 44 field, 61 c-node)
- [ ] **Channel Lists** (type=map, path=[88, 23], 1 field, 1 c-node)
- [ ] **Countries** (type=map, path=[88, 27], 1 field, 1 c-node)
- [ ] **All Countries** (type=map, path=[88, 35], 1 field, 1 c-node)
- [ ] **Freq. Modes** (type=map, path=[88, 28], 1 field, 1 c-node)
- [ ] **Connect** (type=doit, path=[88, 6], 2 field, 2 c-node)

#### (top-level, tanpa group) > CAPsMAN  (`wlan6.jg`, 17 form)

- [ ] **CAP Interface** (type=map, path=-, 73 field, 161 c-node)
- [ ] **Manager** (type=item, path=[88, 155], 8 field, 11 c-node)
- [ ] **AAA** (type=item, path=[88, 162], 5 field, 5 c-node)
- [ ] **Provisioning** (type=map, path=[88, 154], 10 field, 17 c-node)
- [ ] **Configurations** (type=map, path=[88, 152], 59 field, 140 c-node)
- [ ] **Channels** (type=map, path=[88, 157], 10 field, 21 c-node)
- [ ] **Datapaths** (type=map, path=[88, 160], 13 field, 32 c-node)
- [ ] **Security Cfg.** (type=map, path=[88, 150], 11 field, 22 c-node)
- [ ] **Access List** (type=map, path=[88, 161], 17 field, 38 c-node)
- [ ] **Rates** (type=map, path=[88, 164], 7 field, 16 c-node)
- [ ] **Remote CAP** (type=map, path=[88, 158], 11 field, 16 c-node)
- [ ] **Set Identity** (type=doit, path=[88, 158], 2 field, 2 c-node)
- [ ] **Radio** (type=map, path=[88, 159], 6 field, 7 c-node)
- [ ] **Registration Table** (type=map, path=[88, 156], 14 field, 22 c-node)
- [ ] **Load Balancing Group** (type=map, path=[88, 163], 1 field, 1 c-node)
- [ ] **CAPs Manager Interfaces** (type=map, path=[88, 165], 2 field, 4 c-node)
- [ ] **CAPs Scanner** (type=query, path=[88, 153], 16 field, 15 c-node)

## Perbandingan 7.25.2 vs 6.49.23

[TEROBSERVASI] Set file .jg antar versi tidak sama (paket yang tersedia beda), jadi selisih menu sebagian berasal dari paket tambahan, bukan semata evolusi RouterOS. Kunci menu = group>name; varian menu se-nama beda pred syscap terhitung satu kunci di perbandingan ini.

**Menu:** sama 102; hanya di 7.25.2 81; hanya di 6.49.23 14.

Menu baru di 7.25.2 (vs 6.49.23):

- (top-level, tanpa group) > 6to4
- (top-level, tanpa group) > About
- (top-level, tanpa group) > App
- (top-level, tanpa group) > BTRFS
- (top-level, tanpa group) > Container
- (top-level, tanpa group) > LTE eSIM
- (top-level, tanpa group) > OpenFlow
- (top-level, tanpa group) > TR069
- (top-level, tanpa group) > User Manager
- (top-level, tanpa group) > WiFi
- (top-level, tanpa group) > WireGuard
- (top-level, tanpa group) > ZeroTier
- (top-level, tanpa group) > gre6
- Dude > Charts
- Dude > Devices
- Dude > Files
- Dude > Functions
- Dude > Links
- Dude > Mibs
- Dude > Network Maps
- Dude > Networks
- Dude > Notifications
- Dude > Probes
- Dude > RouterOS Info
- Dude > SNMP Profiles
- Dude > Server Config
- Dude > Services
- Dude > Settings
- Dude > Syslog Rules
- Dude > Tools
- Dude > Versions
- IP > Media
- IP > NAT PMP
- IP > Reverse Proxy
- IP > Socksify
- IP > VRF
- IPv6 > Addresses
- IPv6 > DHCPv6 Client
- IPv6 > DHCPv6 Relay
- IPv6 > DHCPv6 Server
- IPv6 > Firewall
- IPv6 > ND
- IPv6 > Neighbors
- IPv6 > Pool
- IPv6 > Routes
- IPv6 > Settings
- IoT > Bluetooth
- IoT > GPIO
- IoT > LoRa
- IoT > MQTT
- IoT > Modbus
- IoT > Wiliot
- MPLS > Settings
- Routing > GMP
- Routing > IGMP Proxy
- Routing > ISIS
- Routing > Nexthops
- Routing > PIM SM
- Routing > RPKI
- Routing > Router ID
- Routing > Rules
- Routing > Settings
- Routing > Tables
- Switch > Host
- Switch > L3HW
- Switch > Port Isolation
- Switch > Rule
- System > CMR Client
- System > Device Mode
- System > Figman
- System > GPS
- System > Keymat Provider
- System > NTP Client
- System > NTP Server
- System > Regulatory
- System > UPS
- Tools > Apptraffic
- Tools > Netinstall
- Tools > Speed Test
- Wireless > CAPsMAN
- Wireless > Wireless

Menu hanya di 6.49.23 (hilang/berubah nama di 7.25.2):

- (top-level, tanpa group) > CAPsMAN
- (top-level, tanpa group) > MetaROUTER
- (top-level, tanpa group) > Switch
- (top-level, tanpa group) > Wireless
- IP > Accounting
- IPv6 > DHCP Client
- IPv6 > DHCP Relay
- IPv6 > DHCP Server
- Routing > MME
- Routing > OSPFv3
- Routing > Prefix Lists
- Routing > RIPng
- System > Auto Upgrade
- System > SNTP Client

**Form (kunci menu+title+type+path):** sama 407; hanya di 7.25.2 421; hanya di 6.49.23 132.

**Tipe node:** sama 126; baru di 7.25.2: `addr`, `bigfixedpoint`, `biginterval`, `bignumberrange`, `enmbools`, `hyperlink`, `lookup`, `message`, `networkmap`, `numbar`, `raw`, `supportmsgid`, `syscap`, `tag`, `tags`; hanya di 6.49.23: `date`, `daughterboard`, `grid`, `numberlist`.

**Tipe field:** sama 65; baru di 7.25.2: `addr`, `bigfixedpoint`, `biginterval`, `bignumberrange`, `hyperlink`, `message`, `numbar`, `object`, `raw`, `tags`; hanya di 6.49.23: `date`, `numberlist`, `union`.

**Tipe form:** sama 8; baru di 7.25.2: (tidak ada); hanya di 6.49.23: (tidak ada).

**File .jg:** sama 7; baru di 7.25.2: `container.jg`, `dude.jg`, `gps.jg`, `iot.jg`, `ipv6.jg`, `netinstaller.jg`, `oflow.jg`, `storage.jg`, `tr069.jg`, `ups.jg`, `userman5.jg`, `wave2.jg`, `zerotier.jg`; hanya di 6.49.23: `mpls.jg`, `roting4.jg`.

## Perbandingan 7.25.2 vs 7.19.6

[TEROBSERVASI] Set file .jg antar versi tidak sama (paket yang tersedia beda), jadi selisih menu sebagian berasal dari paket tambahan, bukan semata evolusi RouterOS. Kunci menu = group>name; varian menu se-nama beda pred syscap terhitung satu kunci di perbandingan ini.

**Menu:** sama 136; hanya di 7.25.2 47; hanya di 7.19.6 4.

Menu baru di 7.25.2 (vs 7.19.6):

- (top-level, tanpa group) > App
- (top-level, tanpa group) > BTRFS
- (top-level, tanpa group) > Container
- (top-level, tanpa group) > OpenFlow
- (top-level, tanpa group) > TR069
- (top-level, tanpa group) > User Manager
- Dude > Charts
- Dude > Devices
- Dude > Files
- Dude > Functions
- Dude > Links
- Dude > Mibs
- Dude > Network Maps
- Dude > Networks
- Dude > Notifications
- Dude > Probes
- Dude > RouterOS Info
- Dude > SNMP Profiles
- Dude > Server Config
- Dude > Services
- Dude > Settings
- Dude > Syslog Rules
- Dude > Tools
- Dude > Versions
- IP > Reverse Proxy
- IP > Socksify
- IPv6 > DHCPv6 Client
- IPv6 > DHCPv6 Relay
- IPv6 > DHCPv6 Server
- IoT > Bluetooth
- IoT > GPIO
- IoT > LoRa
- IoT > MQTT
- IoT > Modbus
- IoT > Wiliot
- Routing > ISIS
- System > CMR Client
- System > Device Mode
- System > Figman
- System > GPS
- System > Keymat Provider
- System > Regulatory
- System > UPS
- Tools > Apptraffic
- Tools > Netinstall
- Wireless > CAPsMAN
- Wireless > Wireless

Menu hanya di 7.19.6 (hilang/berubah nama di 7.25.2):

- (top-level, tanpa group) > Disk BTRFS
- IPv6 > DHCP Client
- IPv6 > DHCP Relay
- IPv6 > DHCP Server

**Form (kunci menu+title+type+path):** sama 563; hanya di 7.25.2 265; hanya di 7.19.6 26.

**Tipe node:** sama 125; baru di 7.25.2: `bigfixedpoint`, `biginterval`, `bignumberrange`, `community`, `enmbools`, `gridmultinumber`, `integerrange`, `message`, `networkmap`, `numbertable`, `prefix`, `remapenum`, `slotenum`, `supportmsgid`, `tag`, `tags`; hanya di 7.19.6: `daughterboard`.

**Tipe field:** sama 65; baru di 7.25.2: `bigfixedpoint`, `biginterval`, `bignumberrange`, `buttonsep`, `gridmultinumber`, `integerrange`, `message`, `numbertable`, `object`, `tags`; hanya di 7.19.6: (tidak ada).

**Tipe form:** sama 8; baru di 7.25.2: (tidak ada); hanya di 7.19.6: (tidak ada).

**File .jg:** sama 9; baru di 7.25.2: `container.jg`, `dude.jg`, `gps.jg`, `iot.jg`, `netinstaller.jg`, `oflow.jg`, `storage.jg`, `tr069.jg`, `ups.jg`, `userman5.jg`, `wlan6.jg`; hanya di 7.19.6: (tidak ada).

## Perbandingan 7.19.6 vs 6.49.23

[TEROBSERVASI] Set file .jg antar versi tidak sama (paket yang tersedia beda), jadi selisih menu sebagian berasal dari paket tambahan, bukan semata evolusi RouterOS. Kunci menu = group>name; varian menu se-nama beda pred syscap terhitung satu kunci di perbandingan ini.

**Menu:** sama 105; hanya di 7.19.6 35; hanya di 6.49.23 11.

Menu baru di 7.19.6 (vs 6.49.23):

- (top-level, tanpa group) > 6to4
- (top-level, tanpa group) > About
- (top-level, tanpa group) > Disk BTRFS
- (top-level, tanpa group) > LTE eSIM
- (top-level, tanpa group) > WiFi
- (top-level, tanpa group) > WireGuard
- (top-level, tanpa group) > ZeroTier
- (top-level, tanpa group) > gre6
- IP > Media
- IP > NAT PMP
- IP > VRF
- IPv6 > Addresses
- IPv6 > Firewall
- IPv6 > ND
- IPv6 > Neighbors
- IPv6 > Pool
- IPv6 > Routes
- IPv6 > Settings
- MPLS > Settings
- Routing > GMP
- Routing > IGMP Proxy
- Routing > Nexthops
- Routing > PIM SM
- Routing > RPKI
- Routing > Router ID
- Routing > Rules
- Routing > Settings
- Routing > Tables
- Switch > Host
- Switch > L3HW
- Switch > Port Isolation
- Switch > Rule
- System > NTP Client
- System > NTP Server
- Tools > Speed Test

Menu hanya di 6.49.23 (hilang/berubah nama di 7.19.6):

- (top-level, tanpa group) > CAPsMAN
- (top-level, tanpa group) > MetaROUTER
- (top-level, tanpa group) > Switch
- (top-level, tanpa group) > Wireless
- IP > Accounting
- Routing > MME
- Routing > OSPFv3
- Routing > Prefix Lists
- Routing > RIPng
- System > Auto Upgrade
- System > SNTP Client

**Form (kunci menu+title+type+path):** sama 353; hanya di 7.19.6 236; hanya di 6.49.23 186.

**Tipe node:** sama 120; baru di 7.19.6: `addr`, `hyperlink`, `lookup`, `numbar`, `raw`, `syscap`; hanya di 6.49.23: `community`, `date`, `grid`, `gridmultinumber`, `integerrange`, `numberlist`, `numbertable`, `prefix`, `remapenum`, `slotenum`.

**Tipe field:** sama 61; baru di 7.19.6: `addr`, `hyperlink`, `numbar`, `raw`; hanya di 6.49.23: `buttonsep`, `date`, `gridmultinumber`, `integerrange`, `numberlist`, `numbertable`, `union`.

**Tipe form:** sama 8; baru di 7.19.6: (tidak ada); hanya di 6.49.23: (tidak ada).

**File .jg:** sama 6; baru di 7.19.6: `ipv6.jg`, `wave2.jg`, `zerotier.jg`; hanya di 6.49.23: `mpls.jg`, `roting4.jg`, `wlan6.jg`.

## Error parse

- Tidak ada: semua file .jg berhasil di-parse.
