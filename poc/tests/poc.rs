use smi_winbox_poc::curve::*;
use smi_winbox_poc::frame::*;
use smi_winbox_poc::jg::*;
use smi_winbox_poc::m2::*;
use smi_winbox_poc::srp::*;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn e(key: u32, value: Value) -> Entry {
    Entry { key, value }
}

#[test]
fn m2_round_trip_semua_tipe() {
    let entries = vec![
        e(SYS_TO, Value::U32Array(vec![13, 4])),
        e(SYS_FROM, Value::U32Array(vec![0, 1])),
        e(SYS_REQUEST, Value::Bool(true)),
        e(SYS_REQID, Value::U8(0)),
        e(SYS_CMD, Value::U8(7)),
        e(user_key(1), Value::Str("list".into())),
        e(user_key(2), Value::Raw(vec![0xDE, 0xAD, 0xBE, 0xEF])),
        e(user_key(3), Value::U32(655463)),
        e(user_key(4), Value::U64(0x1122334455667788)),
        e(user_key(5), Value::Bool(false)),
        e(user_key(6), Value::Str("x".repeat(300))), // string_l
        e(user_key(7), Value::Raw(vec![7u8; 300])),  // raw_l
        e(
            0xFF001C,
            Value::StrArray(vec!["msg-proxy-7.25.2".into(), "arm64".into()]),
        ),
        e(
            user_key(11),
            Value::Msg(vec![e(user_key(1), Value::U8(0))]),
        ),
        e(
            user_key(12),
            Value::MsgArray(vec![
                vec![e(user_key(1), Value::Str("a".into()))],
                vec![e(user_key(1), Value::Str("b".into()))],
            ]),
        ),
    ];
    let bytes = encode_message(&entries);
    let parsed = parse_message(&bytes);
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
    assert_eq!(parsed.entries, entries);
}

#[test]
fn m2_vektor_byte_dari_spesifikasi() {
    // Initial Request persis contoh hex PROTOCOL.md bagian 6.
    let entries = vec![
        e(SYS_TO, Value::U32Array(vec![13, 4])),
        e(SYS_FROM, Value::U32Array(vec![0, 1])),
        e(SYS_REQUEST, Value::Bool(true)),
        e(SYS_REQID, Value::U8(0)),
        e(SYS_CMD, Value::U8(7)),
    ];
    let expected: Vec<u8> = vec![
        0x4d, 0x32, 0x01, 0x00, 0xff, 0x88, 0x02, 0x00, 0x0d, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00,
        0x00, 0x02, 0x00, 0xff, 0x88, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x05, 0x00, 0xff, 0x01, 0x06, 0x00, 0xff, 0x09, 0x00, 0x07, 0x00, 0xff, 0x09, 0x07,
    ];
    assert_eq!(encode_message(&entries), expected);
}

#[test]
fn m2_tipe_masa_depan_tidak_crash() {
    let mut bytes = encode_message(&[e(SYS_CMD, Value::U8(7))]);
    // Suntik entri tipe asing 0x77 (belum dikenal di era mana pun).
    bytes.extend_from_slice(&[0x09, 0x00, 0x00, 0x77, 1, 2, 3]);
    let parsed = parse_message(&bytes);
    assert_eq!(parsed.entries.len(), 1);
    assert_eq!(parsed.warnings.len(), 1);
    // Input sampah/terpotong tidak panic.
    for junk in [&b""[..], b"M", b"M2\x01", b"XXXX", &[0xFFu8; 64][..]] {
        let _ = parse_message(junk);
    }
}

#[test]
fn kurva_generator_dan_lift_konsisten() {
    let g = generator();
    let (x, parity) = g.to_montgomery();
    assert_eq!(x[31], 9, "x Montgomery generator harus 9");
    assert_eq!(parity, 0);
    let g2 = lift_x(&num_bigint_dig::BigUint::from(9u32), 0).unwrap();
    assert_eq!(g, g2);
    // r * G = tak hingga
    assert_eq!(g.mul(&r_order()), Point::infinity());
}

#[test]
fn ec_srp5_klien_server_sepakat() {
    let client = ClientAuth::new([0x11; 32]);
    let server = ServerAuth::new("admin", "rahasia-uji", [0x22; 32], [0x33; 16]);
    let (pub_b, parity_b, salt) = server.challenge();
    let (client_cc, client_keys, expected_server_cc) =
        client.respond("admin", "rahasia-uji", &pub_b, parity_b, &salt).unwrap();
    let (server_cc, server_keys) = server.verify(&client.pub_a, client.pub_a_parity, &client_cc).unwrap();
    assert_eq!(server_cc, expected_server_cc);
    // Kunci kirim klien = kunci terima server dan sebaliknya.
    assert_eq!(client_keys.send_aes, server_keys.recv_aes);
    assert_eq!(client_keys.recv_aes, server_keys.send_aes);
    assert_eq!(client_keys.send_hmac, server_keys.recv_hmac);
    assert_eq!(client_keys.recv_hmac, server_keys.send_hmac);
}

#[test]
fn ec_srp5_password_salah_ditolak() {
    let client = ClientAuth::new([0x44; 32]);
    let server = ServerAuth::new("admin", "benar", [0x55; 32], [0x66; 16]);
    let (pub_b, parity_b, salt) = server.challenge();
    let (client_cc, _, _) = client.respond("admin", "salah", &pub_b, parity_b, &salt).unwrap();
    assert!(server.verify(&client.pub_a, client.pub_a_parity, &client_cc).is_none());
}

#[test]
fn legacy_md5_vektor() {
    // MD5("\0" + "password" + salt16) dihitung independen.
    let salt = [0u8; 16];
    let h = legacy_md5_login_hash("password", &salt);
    assert_eq!(h.len(), 17);
    assert_eq!(h[0], 0);
    // Nilai acuan dari perhitungan MD5 standar atas byte yang sama.
    use md5::Digest as _;
    let mut expect = vec![0u8];
    let mut m = md5::Md5::new();
    m.update([0u8]);
    m.update(b"password");
    m.update(salt);
    expect.extend_from_slice(&m.finalize());
    assert_eq!(h, expect);
}

#[test]
fn era_protokol_lintas_versi() {
    assert_eq!(ProtocolEra::from_ros_version(3, 30), ProtocolEra::LegacyMd5);
    assert_eq!(ProtocolEra::from_ros_version(6, 42), ProtocolEra::LegacyMd5);
    assert_eq!(ProtocolEra::from_ros_version(6, 43), ProtocolEra::EcSrp5);
    assert_eq!(ProtocolEra::from_ros_version(6, 49), ProtocolEra::EcSrp5);
    assert_eq!(ProtocolEra::from_ros_version(7, 19), ProtocolEra::EcSrp5);
    assert_eq!(ProtocolEra::from_ros_version(7, 24), ProtocolEra::EcSrp5);
    assert_eq!(ProtocolEra::from_ros_version(7, 25), ProtocolEra::EcSrp5Future);
    assert_eq!(ProtocolEra::from_ros_version(9, 99), ProtocolEra::EcSrp5Future);
}

#[test]
fn frame_terenkripsi_round_trip_dan_chunking() {
    let keys = gen_stream_keys(false, &[0x77; 32]);
    let body = encode_message(&[e(user_key(2), Value::Raw(vec![0xAB; 2000]))]);
    let wire = encode_encrypted_frame(&body, &keys.send_aes, &keys.send_hmac, &[0x01; 16]);
    let (tag, payload, consumed) = read_frame(&wire).unwrap();
    assert_eq!(tag, TAG_ENCRYPTED);
    assert_eq!(consumed, wire.len());
    let plain = decode_encrypted_payload(&payload, &keys.send_aes, &keys.send_hmac).unwrap();
    assert_eq!(plain, body);
    // HMAC salah -> tolak anggun, bukan crash.
    assert!(decode_encrypted_payload(&payload, &keys.send_aes, b"kunci-salah").is_none());
    // Frame plaintext legacy.
    let wire2 = encode_plain_frame(&body);
    let (tag2, payload2, _) = read_frame(&wire2).unwrap();
    assert_eq!(tag2, TAG_PLAIN);
    assert_eq!(decode_plain_payload(&payload2).unwrap(), body);
    // Terpotong -> None (tunggu data), bukan panic.
    assert!(read_frame(&wire[..5]).is_none());
}

#[test]
fn parser_jg_file_nyata_725() {
    let text = include_str!("../fixtures/gps-7.25.2.jg");
    let root = parse_jg(text).expect("gps.jg nyata harus terparse");
    let st = analyze(&root);
    assert_eq!(st.menus, 1);
    assert_eq!(st.forms, 1);
    assert!(st.fields >= 10, "fields={}", st.fields);
    assert!(st.types_seen.contains("fixedpoint"));
}

#[test]
fn parser_jg_tipe_asing_masa_depan_di_skip() {
    // Suntik field + menu bertipe masa depan ke descriptor nyata.
    let text = include_str!("../fixtures/gps-7.25.2.jg");
    let injected = format!(
        "[{{name:'Menu Masa Depan',group:'System',c:[{{title:'Hologram',type:'hologram2099',path:[999,1],c:[{{name:'Quantum',type:'quantumfield',id:'q1'}},{{name:'Enabled',type:'bool',id:'b1'}}]}}]}},{}]",
        text.trim().trim_start_matches('[').trim_end_matches(']')
    );
    let root = parse_jg(&injected).expect("descriptor bertipe asing tetap terparse");
    let st = analyze(&root);
    assert_eq!(st.menus, 2);
    assert!(st.unknown_types.contains("hologram2099"));
    assert!(st.unknown_types.contains("quantumfield"));
    assert!(!st.warnings.is_empty());
}

#[test]
fn parser_jg_input_rusak_tidak_panic() {
    for junk in [
        "",
        "[{name:'GPS'",
        "[{name:}]",
        "[[[[[[[[[[",
        "[{name:'a',c:[{type:'bool'",
        "\u{0}\u{1}\u{2}",
        "[{name:'x',def:1e999}]",
    ] {
        let _ = parse_jg(junk); // Err boleh, panic tidak boleh
    }
    // Nesting ekstrem ditolak anggun, bukan stack overflow.
    let deep = "[".repeat(5000);
    assert!(parse_jg(&deep).is_err());
}

/// Mock router lokal: handshake EC-SRP5 penuh + satu request M2 terenkripsi
/// [13,4] cmdGet, dibalas info versi. Ini BUKAN router produksi.
#[test]
fn mock_handshake_8291_penuh() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server_thread = std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        // 1. hello klien
        let mut buf = [0u8; 256];
        let n = sock.read(&mut buf).unwrap();
        let hello = &buf[..n];
        assert_eq!(hello[1], 0x06);
        let body = &hello[2..2 + hello[0] as usize];
        let nul = body.iter().position(|b| *b == 0).unwrap();
        let username = String::from_utf8_lossy(&body[..nul]).into_owned();
        assert_eq!(username, "admin");
        let pub_a: [u8; 32] = body[nul + 1..nul + 33].try_into().unwrap();
        let parity_a = body[nul + 33];
        // 2. challenge
        let server = ServerAuth::new("admin", "uji-lokal", [0x88; 32], [0x99; 16]);
        let (pub_b, parity_b, salt) = server.challenge();
        let mut chal = pub_b.to_vec();
        chal.push(parity_b);
        chal.extend_from_slice(&salt);
        let mut out = vec![chal.len() as u8, 0x06];
        out.extend_from_slice(&chal);
        sock.write_all(&out).unwrap();
        // 3. konfirmasi klien
        let n = sock.read(&mut buf).unwrap();
        let client_cc: [u8; 32] = buf[2..2 + 32].try_into().unwrap();
        assert_eq!(n, 34);
        let (server_cc, keys) = server.verify(&pub_a, parity_a, &client_cc).unwrap();
        let mut out = vec![32u8, 0x06];
        out.extend_from_slice(&server_cc);
        sock.write_all(&out).unwrap();
        // 4. request terenkripsi -> balas info
        let mut wire = Vec::new();
        let mut chunk = [0u8; 4096];
        let (tag, payload) = loop {
            let n = sock.read(&mut chunk).unwrap();
            wire.extend_from_slice(&chunk[..n]);
            if let Some((t, p, _)) = read_frame(&wire) {
                break (t, p);
            }
        };
        assert_eq!(tag, TAG_ENCRYPTED);
        let plain = decode_encrypted_payload(&payload, &keys.recv_aes, &keys.recv_hmac).unwrap();
        let req = parse_message(&plain);
        assert_eq!(req.get(SYS_TO), Some(&Value::U32Array(vec![13, 4])));
        assert_eq!(req.get(SYS_CMD), Some(&Value::U8(7)));
        let resp = encode_message(&[
            e(SYS_TO, Value::U32Array(vec![0, 1])),
            e(SYS_FROM, Value::U32Array(vec![13, 4])),
            e(SYS_STATUS, Value::U8(0)),
            e(0xFF001C, Value::StrArray(vec!["msg-proxy-7.25.2".into()])),
            e(user_key(1), Value::Str("7.25.2 (stable)".into())),
        ]);
        let wire = encode_encrypted_frame(&resp, &keys.send_aes, &keys.send_hmac, &[0x42; 16]);
        sock.write_all(&wire).unwrap();
    });

    // Klien
    let mut sock = TcpStream::connect(addr).unwrap();
    let client = ClientAuth::new([0xAA; 32]);
    sock.write_all(&client.hello("admin")).unwrap();
    let mut buf = [0u8; 256];
    let n = sock.read(&mut buf).unwrap();
    assert_eq!(buf[0], 49);
    assert_eq!(buf[1], 0x06);
    assert_eq!(n, 51);
    let pub_b: [u8; 32] = buf[2..34].try_into().unwrap();
    let parity_b = buf[34];
    let salt = &buf[35..51];
    let (client_cc, keys, expected_server_cc) =
        client.respond("admin", "uji-lokal", &pub_b, parity_b, salt).unwrap();
    let mut out = vec![32u8, 0x06];
    out.extend_from_slice(&client_cc);
    sock.write_all(&out).unwrap();
    let n = sock.read(&mut buf).unwrap();
    assert_eq!(&buf[2..n], &expected_server_cc);
    // Initial request [13,4] cmdGet
    let req = encode_message(&[
        e(SYS_TO, Value::U32Array(vec![13, 4])),
        e(SYS_FROM, Value::U32Array(vec![0, 1])),
        e(SYS_REQUEST, Value::Bool(true)),
        e(SYS_REQID, Value::U8(0)),
        e(SYS_CMD, Value::U8(7)),
    ]);
    sock.write_all(&encode_encrypted_frame(&req, &keys.send_aes, &keys.send_hmac, &[0x24; 16]))
        .unwrap();
    let mut wire = Vec::new();
    let mut chunk = [0u8; 4096];
    let payload = loop {
        let n = sock.read(&mut chunk).unwrap();
        wire.extend_from_slice(&chunk[..n]);
        if let Some((_, p, _)) = read_frame(&wire) {
            break p;
        }
    };
    let plain = decode_encrypted_payload(&payload, &keys.recv_aes, &keys.recv_hmac).unwrap();
    let resp = parse_message(&plain);
    assert_eq!(resp.get(SYS_STATUS), Some(&Value::U8(0)));
    assert_eq!(
        resp.get(user_key(1)),
        Some(&Value::Str("7.25.2 (stable)".into()))
    );
    server_thread.join().unwrap();
}

#[test]
fn encoding_minimal_length_leading_zero() {
    use num_bigint_dig::BigUint;
    // Vektor leading-zero: nilai 0x0000AB12 -> minimal [0xAB,0x12],
    // padded-32 berbeda (inilah divergensi ~1/256 login).
    let v = BigUint::from_bytes_be(&[0, 0, 0xAB, 0x12]);
    assert_eq!(minimal_be(&v), vec![0xAB, 0x12]);
    assert_eq!(redp1_preimage(&v), vec![0xAB, 0x12]);
    assert_ne!(sha256(&minimal_be(&v)), sha256(&to32(&v)));
    assert_eq!(minimal_be(&BigUint::from(0u32)), vec![0]);
    assert_eq!(minimal_be(&BigUint::from(9u32)), vec![9]);
    // z dari titik generator: MontX = 9 -> minimal [9], bukan 32 byte.
    assert_eq!(generator().montgomery_x_minimal(), vec![9]);
    let (padded, _) = generator().to_montgomery();
    assert_eq!(padded.len(), 32);
    assert_ne!(sha256(&[9]), sha256(&padded));
}
