//! Binari demo PoC: parse descriptor .jg dari argumen file dan cetak statistik.
use smi_winbox_poc::jg::{analyze, parse_jg};

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "fixtures/gps-7.25.2.jg".into());
    let text = std::fs::read_to_string(&path).expect("baca descriptor");
    match parse_jg(&text) {
        Ok(root) => {
            let st = analyze(&root);
            println!("SMI WinBox Rust PoC — settingmikrotikindonesia.com");
            println!("file={path} menu={} form={} field={}", st.menus, st.forms, st.fields);
            println!("tipe dikenal={:?}", st.types_seen);
            println!("tipe asing di-skip={:?}", st.unknown_types);
        }
        Err(e) => {
            eprintln!("descriptor ditolak anggun: {e}");
            std::process::exit(2);
        }
    }
}
