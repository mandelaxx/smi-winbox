fn b64_decode(input: &str) -> Vec<u8> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for &c in input.as_bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = table[c as usize];
        if v == 255 {
            continue;
        }
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn main() {
    // Tanam ikon brand SMI + metadata versi ke exe Windows.
    // Ikon disimpan base64 teks agar repo publik tetap bisa di-build.
    #[cfg(windows)]
    {
        let ico = b64_decode(include_str!("assets/icon.ico.b64"));
        let out_dir = std::env::var("OUT_DIR").unwrap_or_else(|_| ".".into());
        let ico_path = std::path::Path::new(&out_dir).join("icon.ico");
        let _ = std::fs::write(&ico_path, &ico);
        let mut res = winres::WindowsResource::new();
        res.set_icon(&ico_path.to_string_lossy());
        res.set("ProductName", "SMI WinBox");
        res.set("FileDescription", "SMI WinBox - settingmikrotikindonesia.com");
        res.set("CompanyName", "Muhammad Mandela");
        res.set("LegalCopyright", "Muhammad Mandela - settingmikrotikindonesia.com");
        if let Err(e) = res.compile() {
            eprintln!("peringatan: resource Windows gagal: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico.b64");
}
