<#
.SYNOPSIS
    Pipeline signing rilis SMI WinBox Rust (settingmikrotikindonesia.com).

.DESCRIPTION
    Authenticode-sign exe/installer dengan signtool.exe (Windows SDK) +
    timestamp RFC3161, lalu memverifikasi keras:
      - signtool verify /pa lolos
      - Get-AuthenticodeSignature Status = Valid
      - TimeStamperCertificate ada (bukti countersignature timestamp RFC3161)
      - SignerCertificate punya EKU Code Signing (1.3.6.1.5.5.7.3.3)
      - (opsional) Subject signer cocok -ExpectedPublisher
    Satu saja gagal = script berhenti dengan exit code 1. Tidak ada mode
    "lanjut walau tidak valid" dan tidak ada pembuatan sertifikat
    self-signed di script ini: sertifikat rilis wajib OV dari CA worldwide
    (keputusan pembelian Del; lihat README.md di folder ini).

    Sumber sertifikat, pilih SATU:
      1. PFX file  : -PfxPath atau env SMI_SIGN_PFX.
                     Password HANYA dari environment variable
                     (default SMI_SIGN_PFX_PASSWORD, ganti nama var-nya
                     lewat -PasswordEnvVar). Password tidak pernah ditulis
                     ke file dan tidak diterima sebagai argumen command line
                     script ini. Isi env dari Secure Vault / secret manager
                     sesaat sebelum jalan, hapus sesudahnya.
      2. Cert store: -CertThumbprint untuk sertifikat yang kuncinya di
                     hardware token / cloud HSM dan terpasang di
                     Cert:\CurrentUser\My (atau LocalMachine\My dengan
                     -CertStoreLocation LocalMachine). Ini jalur yang
                     dianjurkan SPEC: kunci privat tidak pernah jadi file.

    Urutan rilis yang benar:
      1. Sign exe aplikasi.
      2. Bangun installer dari exe yang SUDAH ter-sign.
      3. Sign installer.
      4. Jalankan script ini lagi dengan -VerifyOnly atas keduanya (QC).
    File yang sudah Valid + bertimestamp dilewati (tidak di-sign ulang,
    supaya hash yang sudah dipublikasikan tidak berubah), kecuali -Force.

.PARAMETER Files
    Satu atau lebih file .exe / .msi yang akan di-sign / diverifikasi.

.PARAMETER PfxPath
    Path file .pfx. Default: env SMI_SIGN_PFX.

.PARAMETER PasswordEnvVar
    NAMA environment variable berisi password PFX (bukan password-nya).
    Default: SMI_SIGN_PFX_PASSWORD.

.PARAMETER CertThumbprint
    Thumbprint sertifikat di cert store (mode token/HSM). Mengalahkan PFX.

.PARAMETER CertStoreLocation
    CurrentUser (default) atau LocalMachine. Hanya untuk mode thumbprint.

.PARAMETER TimestampUrl
    URL TSA RFC3161. Default DigiCert. Ganti sesuai CA penerbit bila perlu,
    mis. http://timestamp.sectigo.com atau http://ts.ssl.com.

.PARAMETER Description
    Deskripsi yang tertanam di signature (/d signtool).

.PARAMETER DescriptionUrl
    URL yang tertanam di signature (/du signtool).

.PARAMETER ExpectedPublisher
    Regex yang harus cocok dengan Subject sertifikat signer, mis.
    'PT Cipta Kurnia Mediaprima'. Sangat dianjurkan di pipeline rilis:
    menangkap salah-colok sertifikat sebelum publikasi.

.PARAMETER SignToolPath
    Path signtool.exe bila tidak ada di Windows Kits standar / PATH.

.PARAMETER VerifyOnly
    Hanya verifikasi (QC), tanpa signing. Tidak butuh PFX/password.

.PARAMETER Force
    Sign ulang walau file sudah Valid + bertimestamp.

.EXAMPLE
    # Mode PFX (password sudah diisi ke env dari vault oleh operator/CI)
    $env:SMI_SIGN_PFX = 'D:\vault-sementara\smi-codesign.pfx'
    .\sign-release.ps1 -Files .\dist\smi-winbox.exe `
        -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'

.EXAMPLE
    # Mode hardware token / HSM (sertifikat di CurrentUser\My)
    .\sign-release.ps1 -Files .\dist\smi-winbox.exe, .\dist\smi-winbox-setup.exe `
        -CertThumbprint 'A1B2C3...' -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'

.EXAMPLE
    # QC sebelum publikasi
    .\sign-release.ps1 -Files .\dist\smi-winbox.exe, .\dist\smi-winbox-setup.exe `
        -VerifyOnly -ExpectedPublisher 'PT Cipta Kurnia Mediaprima'

.NOTES
    - Jalankan di mesin build Windows yang terisolasi. Mode PFX meneruskan
      password ke signtool lewat argumen /p (keterbatasan signtool; terlihat
      sesaat oleh proses lain di mesin yang sama). Mode token/HSM tidak
      punya masalah ini.
    - Hapus file PFX sementara + env password segera sesudah signing.
    - Script ini tidak membeli, membuat, atau mengimpor sertifikat apa pun.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string[]]$Files,

    [string]$PfxPath = $env:SMI_SIGN_PFX,

    [string]$PasswordEnvVar = 'SMI_SIGN_PFX_PASSWORD',

    [string]$CertThumbprint,

    [ValidateSet('CurrentUser', 'LocalMachine')]
    [string]$CertStoreLocation = 'CurrentUser',

    [string]$TimestampUrl = 'http://timestamp.digicert.com',

    [string]$Description = 'SMI WinBox Rust - settingmikrotikindonesia.com',

    [string]$DescriptionUrl = 'https://settingmikrotikindonesia.com',

    [string]$ExpectedPublisher,

    [string]$SignToolPath,

    [switch]$VerifyOnly,

    [switch]$Force
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$script:CodeSigningEku = '1.3.6.1.5.5.7.3.3'

function Fail([string]$Message) {
    Write-Host "[GAGAL] $Message" -ForegroundColor Red
    exit 1
}

function Find-SignTool {
    if ($SignToolPath) {
        if (-not (Test-Path -LiteralPath $SignToolPath -PathType Leaf)) {
            Fail "signtool tidak ditemukan di -SignToolPath: $SignToolPath"
        }
        return (Resolve-Path -LiteralPath $SignToolPath).Path
    }
    $cmd = Get-Command 'signtool.exe' -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    # Windows SDK standar: ambil versi tertinggi, x64.
    $roots = @(
        "${env:ProgramFiles(x86)}\Windows Kits\10\bin",
        "$env:ProgramFiles\Windows Kits\10\bin"
    )
    foreach ($root in $roots) {
        if (Test-Path -LiteralPath $root) {
            $candidate = Get-ChildItem -LiteralPath $root -Directory |
                Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
                Sort-Object { [version]$_.Name } -Descending |
                ForEach-Object { Join-Path $_.FullName 'x64\signtool.exe' } |
                Where-Object { Test-Path -LiteralPath $_ } |
                Select-Object -First 1
            if ($candidate) { return $candidate }
        }
    }
    Fail 'signtool.exe tidak ditemukan. Pasang Windows SDK (komponen Windows SDK Signing Tools) atau beri -SignToolPath.'
}

function Test-Signature {
    # Mengembalikan $true bila file Valid + bertimestamp (+ publisher cocok).
    # Mencetak rincian; alasan kegagalan dicetak sebagai [QC] dan $false.
    param([Parameter(Mandatory = $true)][string]$Path)

    $sig = Get-AuthenticodeSignature -LiteralPath $Path
    Write-Host "  Status            : $($sig.Status) ($($sig.StatusMessage))"
    if ($sig.Status -ne 'Valid') {
        Write-Host '  [QC] Status bukan Valid.' -ForegroundColor Red
        return $false
    }
    if (-not $sig.SignerCertificate) {
        Write-Host '  [QC] SignerCertificate kosong.' -ForegroundColor Red
        return $false
    }
    $signer = $sig.SignerCertificate
    Write-Host "  Publisher (Subject): $($signer.Subject)"
    Write-Host "  Issuer             : $($signer.Issuer)"
    Write-Host "  Thumbprint         : $($signer.Thumbprint)"
    Write-Host "  Berlaku            : $($signer.NotBefore) s.d. $($signer.NotAfter)"

    $ekuOids = @($signer.EnhancedKeyUsageList | ForEach-Object { $_.ObjectId })
    if ($ekuOids -notcontains $script:CodeSigningEku) {
        Write-Host "  [QC] Sertifikat signer tidak punya EKU Code Signing ($script:CodeSigningEku). EKU ada: $($ekuOids -join ', ')" -ForegroundColor Red
        return $false
    }
    if (-not $sig.TimeStamperCertificate) {
        Write-Host '  [QC] Tidak ada timestamp countersignature (TimeStamperCertificate kosong). Rilis wajib RFC3161 timestamp.' -ForegroundColor Red
        return $false
    }
    Write-Host "  Timestamp signer   : $($sig.TimeStamperCertificate.Subject)"
    Write-Host "  Timestamp issuer   : $($sig.TimeStamperCertificate.Issuer)"

    if ($ExpectedPublisher -and $signer.Subject -notmatch $ExpectedPublisher) {
        Write-Host "  [QC] Subject tidak cocok -ExpectedPublisher '$ExpectedPublisher'." -ForegroundColor Red
        return $false
    }
    return $true
}

# --- Validasi file target ---------------------------------------------------
$targets = @()
foreach ($f in $Files) {
    if (-not (Test-Path -LiteralPath $f -PathType Leaf)) {
        Fail "File tidak ditemukan: $f"
    }
    $ext = [System.IO.Path]::GetExtension($f).ToLowerInvariant()
    if ($ext -notin @('.exe', '.msi')) {
        Fail "Ekstensi tidak didukung pipeline rilis ini ($ext): $f (hanya .exe/.msi)"
    }
    $targets += (Resolve-Path -LiteralPath $f).Path
}
if ($targets.Count -eq 0) { Fail 'Tidak ada file target.' }

$signtool = Find-SignTool
Write-Host "signtool : $signtool"
Write-Host "Mode     : $(if ($VerifyOnly) { 'VerifyOnly (QC)' } elseif ($CertThumbprint) { 'Sign via cert store (token/HSM)' } else { 'Sign via PFX' })"

# --- Siapkan argumen sumber sertifikat (mode sign saja) ---------------------
$certArgs = @()
if (-not $VerifyOnly) {
    if ($CertThumbprint) {
        $thumb = ($CertThumbprint -replace '[^0-9A-Fa-f]', '').ToUpperInvariant()
        if ($thumb.Length -ne 40) {
            Fail "Thumbprint harus 40 hex digit (SHA-1), dapat $($thumb.Length) digit."
        }
        $storePath = "Cert:\$CertStoreLocation\My\$thumb"
        if (-not (Test-Path -LiteralPath $storePath)) {
            Fail "Sertifikat $thumb tidak ada di Cert:\$CertStoreLocation\My. Colok token / pasang sertifikat dari CA dulu (lihat README.md), lalu cek: Get-ChildItem Cert:\$CertStoreLocation\My -CodeSigningCert"
        }
        $cert = Get-Item -LiteralPath $storePath
        if (-not $cert.HasPrivateKey) {
            Fail "Sertifikat $thumb tidak punya private key terakses (token belum dicolok / PIN belum dibuka?)."
        }
        if ($cert.NotAfter -lt (Get-Date)) {
            Fail "Sertifikat $thumb sudah kedaluwarsa $($cert.NotAfter). Perpanjang ke CA; jangan sign dengan sertifikat mati."
        }
        Write-Host "Sertifikat: $($cert.Subject) (berlaku s.d. $($cert.NotAfter))"
        $certArgs = @('/sha1', $thumb, '/s', 'My')
        if ($CertStoreLocation -eq 'LocalMachine') { $certArgs += '/sm' }
    }
    else {
        if (-not $PfxPath) {
            Fail 'PFX belum dicolok: beri -PfxPath atau set env SMI_SIGN_PFX (path file .pfx dari vault), atau pakai -CertThumbprint untuk token/HSM. Script ini tidak membuat sertifikat sendiri.'
        }
        if (-not (Test-Path -LiteralPath $PfxPath -PathType Leaf)) {
            Fail "File PFX tidak ditemukan: $PfxPath"
        }
        $pfxPassword = [System.Environment]::GetEnvironmentVariable($PasswordEnvVar)
        if ([string]::IsNullOrEmpty($pfxPassword)) {
            Fail "Env $PasswordEnvVar kosong. Isi password PFX dari Secure Vault ke env itu sesaat sebelum jalan (jangan tulis password ke file/argumen), hapus sesudahnya."
        }
        # Validasi PFX bisa dibuka + berisi sertifikat code-signing yang hidup,
        # tanpa mencetak password apa pun.
        try {
            $pfxCert = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new(
                (Resolve-Path -LiteralPath $PfxPath).Path, $pfxPassword)
        }
        catch {
            Fail "PFX tidak bisa dibuka (password salah / file rusak): $($_.Exception.Message)"
        }
        if (-not $pfxCert.HasPrivateKey) {
            Fail 'PFX tidak berisi private key; itu bukan PFX signing.'
        }
        if ($pfxCert.NotAfter -lt (Get-Date)) {
            Fail "Sertifikat di PFX sudah kedaluwarsa $($pfxCert.NotAfter). Perpanjang ke CA."
        }
        $ekuOids = @($pfxCert.EnhancedKeyUsageList | ForEach-Object { $_.ObjectId })
        if ($ekuOids -notcontains $script:CodeSigningEku) {
            Fail "Sertifikat di PFX tidak punya EKU Code Signing. Subject: $($pfxCert.Subject)"
        }
        Write-Host "Sertifikat: $($pfxCert.Subject) (berlaku s.d. $($pfxCert.NotAfter))"
        $certArgs = @('/f', (Resolve-Path -LiteralPath $PfxPath).Path, '/p', $pfxPassword)
    }
}

# --- Sign (bila perlu) + verifikasi keras per file --------------------------
$failures = @()
foreach ($target in $targets) {
    Write-Host ''
    Write-Host "== $target"

    $alreadyOk = $false
    $existing = Get-AuthenticodeSignature -LiteralPath $target
    if ($existing.Status -eq 'Valid' -and $existing.TimeStamperCertificate) {
        if (-not $ExpectedPublisher -or
            ($existing.SignerCertificate -and $existing.SignerCertificate.Subject -match $ExpectedPublisher)) {
            $alreadyOk = $true
        }
    }

    if ($VerifyOnly) {
        # QC murni: tidak menyentuh file.
    }
    elseif ($alreadyOk -and -not $Force) {
        Write-Host '  Sudah Valid + bertimestamp; dilewati (pakai -Force untuk sign ulang).'
    }
    else {
        $signArgs = @('sign', '/fd', 'SHA256',
                      '/tr', $TimestampUrl, '/td', 'SHA256',
                      '/d', $Description, '/du', $DescriptionUrl, '/v') +
                    $certArgs + @($target)
        & $signtool @signArgs
        if ($LASTEXITCODE -ne 0) {
            # Pesan signtool di atas adalah buktinya; jangan lanjut setengah rilis.
            Fail "signtool sign gagal (exit $LASTEXITCODE) untuk $target. Periksa token/PIN, koneksi ke TSA $TimestampUrl, dan masa berlaku sertifikat."
        }
    }

    # Verifikasi 1: signtool verify /pa (kebijakan Authenticode).
    & $signtool verify /pa /v $target
    if ($LASTEXITCODE -ne 0) {
        Write-Host "  [QC] signtool verify /pa gagal (exit $LASTEXITCODE)." -ForegroundColor Red
        $failures += $target
        continue
    }

    # Verifikasi 2: Get-AuthenticodeSignature = Valid + timestamp + EKU.
    if (-not (Test-Signature -Path $target)) {
        $failures += $target
        continue
    }

    $hash = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash
    Write-Host "  SHA-256            : $hash"
    Write-Host '  [OK] Valid + timestamp RFC3161.' -ForegroundColor Green
}

Write-Host ''
if ($failures.Count -gt 0) {
    Write-Host "[GAGAL] $($failures.Count) file tidak lolos QC signing; JANGAN rilis:" -ForegroundColor Red
    $failures | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
    exit 1
}
Write-Host "[OK] Semua $($targets.Count) file lolos QC signing." -ForegroundColor Green
Write-Host 'Lanjut QC rilis: submit false-positive ke Microsoft WDSI + uji VirusTotal/Defender + publikasikan SHA-256 di atas (lihat README.md).'
exit 0
