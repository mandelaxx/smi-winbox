# Arsitektur SMI WinBox

SMI WinBox adalah client manajemen MikroTik RouterOS clean-room murni
Rust, dibuat oleh Muhammad Mandela ([settingmikrotikindonesia.com](https://settingmikrotikindonesia.com)).
Dokumen ini menjelaskan arsitektur teknisnya.

## Lapisan

```
GUI Rust (egui) — splash, address book, menu tree, tabel/form, terminal
Renderer generik descriptor router (tanpa menu/field hardcode)
Sesi ringan per router + auto-reconnect + cache descriptor tervalidasi
Adapter protokol per era RouterOS + codec M2 toleran
Fallback: GUI native -> terminal -> API/REST
```

## Renderer generik

RouterOS mengirim skema antarmukanya sendiri sebagai descriptor per
paket dan per versi. SMI WinBox merender menu, tabel, form, dan field
langsung dari descriptor itu: menu atau field baru di RouterOS masa
depan tampil otomatis tanpa update aplikasi. Tipe yang belum dikenal
di-skip dan dicatat, tidak menjatuhkan sesi.

Inventaris descriptor RouterOS 7.25.2 mencatat 187 menu, 838 form, dan
13.256 field; angka itu menjadi checklist paritas proyek.

## Protokol

- Transport M2 (TLV) di TCP 8291.
- Autentikasi EC-SRP5 (Curve25519) untuk RouterOS 6.43+, legacy MD5
  untuk RouterOS yang lebih lama, dengan negosiasi versi saat handshake.
- Encoding nilai bersama mengikuti perilaku RouterOS: preimage REDP-1
  dan nilai `z` memakai bentuk big-endian minimal-length.
- Sesi terenkripsi AES-128-CBC + HMAC-SHA1 dengan chunking frame.
- Versi RouterOS yang belum dikenal tidak ditolak; diperlakukan sebagai
  era terbaru dengan parser toleran.

## Anti-relog

- State jendela disimpan ringan per router dengan batas ukuran dan
  validasi skema; state rusak diganti sesi bersih.
- Cache descriptor diikat ke versi RouterOS dan hash isinya.
- Koneksi putus disambung ulang otomatis dengan backoff.

## Keamanan

- Tanpa telemetri; kredensial hanya dikirim ke router tujuan.
- Password address book tidak disimpan; bila pengguna memilih
  menyimpannya, password dienkripsi lokal (AES + HMAC).
- Rilis ditandatangani Authenticode dengan timestamp RFC3161 dan hash
  SHA-256 dipublikasikan.

## Referensi riset terbuka

- [winbox-terminal-protocol](https://github.com/subixonfire/winbox-terminal-protocol) (MIT)
- [tikoci/m2ir](https://github.com/tikoci/m2ir) (CC0)

*WinBox dan MikroTik adalah merek dagang MikroTik. Proyek ini adalah
implementasi clean-room independen dan tidak berafiliasi dengan MikroTik.*
