fn main() {
    // Tanam ikon brand SMI + metadata versi ke exe Windows.
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "SMI WinBox");
        res.set("FileDescription", "SMI WinBox - settingmikrotikindonesia.com");
        res.set("CompanyName", "Muhammad Mandela");
        res.set("LegalCopyright", "Muhammad Mandela - settingmikrotikindonesia.com");
        if let Err(e) = res.compile() {
            eprintln!("peringatan: resource Windows gagal: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
