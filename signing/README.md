# Signing Rilis — SMI WinBox Rust

Pipeline tanda tangan digital siap-colok untuk exe/installer
**SMI WinBox Rust** (settingmikrotikindonesia.com), sesuai BLUEPRINT.md §8
dan SPEC-SMI-WINBOX-RUST.md: setiap rilis wajib Authenticode-signed +
timestamp RFC3161, QC memverifikasi `Get-AuthenticodeSignature` = **Valid**
+ timestamp ada sebelum publikasi.

Status sekarang: **pipeline siap, sertifikat belum dibeli.** Pembelian
sertifikat adalah keputusan Del. Folder ini tidak berisi sertifikat,
password, atau self-signed apa pun — dan tidak akan pernah: sertifikat
self-signed tidak cukup untuk rilis publik (SmartScreen/Defender tetap
protes, pengguna tidak bisa membedakan kita dari peniru).

## Isi folder

| File | Fungsi |
|---|---|
| `sign-release.ps1` | Sign exe/.msi pakai signtool + timestamp RFC3161, lalu verifikasi keras. Gagal = exit 1, tidak ada mode lanjut-walau-invalid. |
| `README.md` | Dokumen ini: jalur sertifikat, cara colok, reputasi SmartScreen, QC checklist. |
| `.gitignore` | Pagar agar `*.pfx`/`*.p12`/file password tidak pernah ikut commit. |

## Jalur sertifikat: OV CA worldwide

Yang dibutuhkan: **OV (Organization Validation) code-signing certificate**
dari CA yang diakui Windows di seluruh dunia, atas nama
**PT Cipta Kurnia Mediaprima / SMI** (nama publisher yang tampil di dialog
UAC/SmartScreen berasal dari sertifikat ini — pilih nama yang mau Del
pertahankan bertahun-tahun, karena reputasi menempel ke publisher itu).

Kenapa bukan Azure Artifact Signing: layanan Microsoft itu memang murah,
tetapi untuk **individu hanya eligible US/Kanada** — dari Indonesia tidak
bisa. Jalur organisasi Azure pun terikat verifikasi entitas + wilayah
tertentu; jangan jadikan rencana utama. [Sesuai BLUEPRINT §8]

Pilihan realistis (harga berubah-ubah, cek saat beli; ini bukan rekomendasi
vendor tertentu):

- OV code-signing dari CA worldwide (mis. DigiCert, Sectigo, SSL.com,
  GlobalSign) — biasanya lewat reseller lebih murah. Masa berlaku umum
  1–3 tahun.
- Sejak Juni 2023, standar CA/Browser Forum mewajibkan kunci privat
  sertifikat code-signing disimpan di **hardware token (USB HSM) atau
  cloud HSM** — PFX file polos yang bisa diunduh bebas sudah tidak
  diterbitkan lagi untuk sertifikat baru. Artinya: beli sekalian token
  fisik yang dikirim CA, atau layanan cloud signing dari CA itu.
  Pipeline ini mendukung keduanya (lihat "Cara colok").
- **EV tidak lagi bypass SmartScreen instan sejak 2024.** EV lebih mahal
  dan verifikasinya lebih ketat, tetapi reputasi tetap dibangun bertahap
  sama seperti OV. Untuk SMI, OV konsisten adalah pilihan masuk akal;
  uang selisihnya lebih berguna untuk masa berlaku lebih panjang.

Syarat OV yang perlu disiapkan Del saat membeli: dokumen legal perusahaan
(PT Cipta Kurnia Mediaprima — akta/NIB/NPWP sesuai permintaan CA),
domain settingmikrotikindonesia.com yang bisa diverifikasi, nomor telepon
perusahaan yang bisa ditelepon CA untuk callback verifikasi. Proses
validasi biasanya beberapa hari kerja.

## Reputasi SmartScreen tumbuh bertahap — sampaikan jujur

Ditandatangani ≠ langsung mulus di semua PC:

1. Rilis pertama bertanda tangan tetap bisa memunculkan SmartScreen
   "Windows protected your PC" (klik *More info → Run anyway*), karena
   reputasi publisher + hash file masih nol.
2. Reputasi tumbuh dari unduhan/instalasi bersih yang konsisten di bawah
   **publisher yang sama**. Setiap rilis baru: hash baru mulai dari
   reputasi file yang lebih rendah, tetapi reputasi publisher yang sudah
   terbentuk mempercepatnya. Ganti nama publisher/sertifikat di tengah
   jalan = reputasi mulai lagi dari nol. Karena itu: satu sertifikat,
   satu nama, dipakai konsisten, diperpanjang sebelum kedaluwarsa.
3. Timestamp RFC3161 membuat signature tetap diakui valid **sesudah**
   sertifikat kedaluwarsa (bukti file ditandatangani saat sertifikat
   masih hidup). Tanpa timestamp, semua rilis lama ikut jadi "tidak
   dikenal" begitu sertifikat mati. Makanya script ini menolak rilis
   tanpa timestamp.
4. Ke pengguna awal sampaikan apa adanya: aplikasi baru, bertanda tangan
   resmi atas nama PT Cipta Kurnia Mediaprima, SHA-256 dipublikasikan di
   settingmikrotikindonesia.com untuk dicocokkan, peringatan SmartScreen
   akan hilang seiring reputasi. Jangan pernah menyuruh pengguna mematikan
   SmartScreen/Defender secara permanen.

## Cara colok sertifikat nanti

Prasyarat di mesin build Windows: Windows SDK (komponen *Windows SDK
Signing Tools* — menyediakan `signtool.exe`). Script mencari signtool di
PATH lalu di `Windows Kits\10\bin\<versi>\x64\`; bila di tempat lain,
beri `-SignToolPath`.

### Jalur A — hardware token / cloud HSM (dianjurkan)

1. Colok token, pasang driver/middleware dari CA, masukkan PIN bila diminta.
2. Cek sertifikat terbaca Windows:

   ```powershell
   Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
       Format-List Subject, Issuer, Thumbprint, NotAfter
   ```

3. Sign dengan thumbprint-nya (kunci privat tidak pernah jadi file):

   ```powershell
   .\sign-release.ps1 -Files .\dist\smi-winbox.exe `
       -CertThumbprint '<thumbprint 40 hex>' `
       -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'
   ```

   Sertifikat di store mesin: tambah `-CertStoreLocation LocalMachine`.

### Jalur B — PFX dari vault (bila CA/HSM memberi ekspor PFX)

Password **tidak pernah** ditulis ke file, tidak jadi argumen script,
tidak di-commit. Alurnya: ambil PFX + password dari Secure Vault /
secret manager ke mesin build sesaat sebelum signing, isi env, sign,
lalu hapus keduanya.

```powershell
$env:SMI_SIGN_PFX = 'D:\vault-sementara\smi-codesign.pfx'
$env:SMI_SIGN_PFX_PASSWORD = '<diisi dari vault, bukan diketik ke file>'
.\sign-release.ps1 -Files .\dist\smi-winbox.exe `
    -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'
Remove-Item Env:\SMI_SIGN_PFX, Env:\SMI_SIGN_PFX_PASSWORD
# hapus file PFX sementara sesudahnya
```

Nama env password bisa diganti dengan `-PasswordEnvVar NAMA_ENV_LAIN`
(mis. nama secret yang disuntik CI). Catatan jujur: signtool menerima
password PFX lewat argumen `/p`, yang sesaat terlihat proses lain di mesin
yang sama — jalankan hanya di mesin build terisolasi. Jalur token/HSM
tidak punya kelemahan ini.

### Urutan sign yang benar

```powershell
# 1) Sign exe aplikasi dulu
.\sign-release.ps1 -Files .\dist\smi-winbox.exe -CertThumbprint '<...>' `
    -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'
# 2) Bangun installer DARI exe yang sudah ter-sign (di luar folder ini)
# 3) Sign installer
.\sign-release.ps1 -Files .\dist\smi-winbox-setup.exe -CertThumbprint '<...>' `
    -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'
# 4) QC akhir tanpa menyentuh file
.\sign-release.ps1 -Files .\dist\smi-winbox.exe, .\dist\smi-winbox-setup.exe `
    -VerifyOnly -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'
```

File yang sudah Valid + bertimestamp dilewati script (hash yang sudah
dipublikasikan tidak berubah); `-Force` hanya bila memang mau sign ulang.
TSA default `http://timestamp.digicert.com`; ganti `-TimestampUrl` sesuai
CA (mis. `http://timestamp.sectigo.com`, `http://ts.ssl.com`) bila perlu.
Signing butuh internet untuk menjangkau TSA.

## Yang diverifikasi script (gagal satu = exit 1, jangan rilis)

- File ada, ekstensi `.exe`/`.msi`.
- Sertifikat: ada, private key terakses, belum kedaluwarsa, EKU
  Code Signing (`1.3.6.1.5.5.7.3.3`).
- `signtool sign /fd SHA256 /tr <TSA> /td SHA256` sukses.
- `signtool verify /pa` lolos.
- `Get-AuthenticodeSignature`: `Status = Valid`,
  `TimeStamperCertificate` ada (timestamp RFC3161), Subject cocok
  `-ExpectedPublisher` bila diberikan.
- SHA-256 tiap file dicetak untuk dipublikasikan.

## QC checklist rilis (di luar script, wajib semua)

- [ ] Exe + installer lolos `sign-release.ps1 -VerifyOnly` di mesin bersih
      (bukan cuma mesin build) — publisher tampil PT Cipta Kurnia
      Mediaprima / SMI, bukan "Unknown publisher".
- [ ] Metadata versi/publisher exe lengkap (ProductName, CompanyName,
      FileVersion) dan konsisten dengan nama di sertifikat.
- [ ] Submit false-positive ke Microsoft WDSI sebelum publikasi
      (microsoft.com/wdsi/filesubmission) — jalur anti-hilang Defender
      sesuai SPEC; ulangi tiap rilis.
- [ ] Uji VirusTotal + Windows Defender lokal (scan file hasil akhir);
      tidak ada deteksi, atau deteksi sudah dilaporkan & bersih.
- [ ] Perilaku bersih: tanpa packer/obfuscator, tanpa injeksi proses,
      tanpa persistence tersembunyi, installer resmi ke Program Files,
      update bertanda tangan dari domain sendiri.
- [ ] SHA-256 exe + installer dipublikasikan di
      settingmikrotikindonesia.com, cocok dengan keluaran script.
- [ ] Instalasi uji di Windows bersih: catat apakah SmartScreen masih
      muncul (wajar di awal), pastikan tidak ada peringatan publisher
      tidak dikenal / signature invalid.
- [ ] Sertifikat + token: catat tanggal kedaluwarsa, pasang pengingat
      perpanjangan jauh sebelum mati; token disimpan aman, PIN tidak
      dicatat di repo/chat.
- [ ] Tidak ada `*.pfx`, password, atau PIN di repo, log CI, dan chat.
      PFX sementara + env password sudah dihapus dari mesin build.

## Rollback

Signing tidak mengubah source; binary sebelum signing adalah titik pulih.
Bila QC gagal sesudah sign (salah sertifikat, salah file), buang artefak
itu, perbaiki, sign ulang dari binary bersih — jangan publikasikan artefak
setengah lolos, dan jangan menimpa file yang hash-nya sudah dipublikasikan
tanpa nomor versi baru.
