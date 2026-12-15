//! Frame transport WinBox: chunking 255 byte + (terenkripsi AES-128-CBC
//! dengan HMAC-SHA1 dan padding khas WinBox) atau plaintext legacy.

use aes::Aes128;
use cbc::{Decryptor, Encryptor};
use cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use hmac::{Hmac, Mac};
use sha1::Sha1;

type HmacSha1 = Hmac<Sha1>;
type Aes128CbcEnc = Encryptor<Aes128>;
type Aes128CbcDec = Decryptor<Aes128>;

pub const TAG_PLAIN: u8 = 0x01;
pub const TAG_ENCRYPTED: u8 = 0x06;
pub const TAG_CONT: u8 = 0xFF;

fn chunk(tag: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut first = true;
    let mut rest = payload;
    loop {
        let take = rest.len().min(0xFF);
        out.push(take as u8);
        out.push(if first { tag } else { TAG_CONT });
        out.extend_from_slice(&rest[..take]);
        rest = &rest[take..];
        first = false;
        if rest.is_empty() {
            break;
        }
    }
    out
}

/// Baca satu frame utuh dari stream byte (mengembalikan sisa byte).
/// None bila data belum lengkap — pemanggil menunggu data berikutnya,
/// tidak pernah panik pada input terpotong/asing.
pub fn read_frame(buf: &[u8]) -> Option<(u8, Vec<u8>, usize)> {
    let mut pos = 0usize;
    let mut tag = 0u8;
    let mut payload = Vec::new();
    loop {
        if pos + 2 > buf.len() {
            return None;
        }
        let len = buf[pos] as usize;
        let t = buf[pos + 1];
        if payload.is_empty() && pos == 0 {
            tag = t;
        }
        if pos + 2 + len > buf.len() {
            return None;
        }
        payload.extend_from_slice(&buf[pos + 2..pos + 2 + len]);
        pos += 2 + len;
        if len < 0xFF {
            break;
        }
    }
    Some((tag, payload, pos))
}

pub fn encode_plain_frame(m2_body: &[u8]) -> Vec<u8> {
    let mut payload = (m2_body.len() as u16).to_be_bytes().to_vec();
    payload.extend_from_slice(m2_body);
    chunk(TAG_PLAIN, &payload)
}

pub fn decode_plain_payload(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 2 {
        return None;
    }
    let len = u16::from_be_bytes([payload[0], payload[1]]) as usize;
    if payload.len() < 2 + len {
        return None;
    }
    Some(payload[2..2 + len].to_vec())
}

fn hmac_sha1(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha1::new_from_slice(key).unwrap();
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub fn encode_encrypted_frame(
    m2_body: &[u8],
    aes_key: &[u8; 16],
    hmac_key: &[u8],
    iv: &[u8; 16],
) -> Vec<u8> {
    let mut plain = m2_body.to_vec();
    plain.extend_from_slice(&hmac_sha1(hmac_key, m2_body));
    // Padding khas WinBox (bukan PKCS7): pad_byte = 0x0F - (len % 0x10),
    // tambahkan pad_byte+1 byte bernilai pad_byte.
    let pad_byte = (0x0F - (plain.len() % 0x10)) as u8;
    for _ in 0..=pad_byte {
        plain.push(pad_byte);
    }
    let cipher = Aes128CbcEnc::new(aes_key.into(), iv.into());
    let mut buf = plain.clone();
    let ct = cipher
        .encrypt_padded_mut::<cipher::block_padding::NoPadding>(&mut buf, plain.len())
        .expect("panjang plaintext sudah kelipatan blok")
        .to_vec();
    let mut payload = ((16 + ct.len()) as u16).to_be_bytes().to_vec();
    payload.extend_from_slice(iv);
    payload.extend_from_slice(&ct);
    chunk(TAG_ENCRYPTED, &payload)
}

/// Dekripsi payload frame terenkripsi; verifikasi HMAC. None = tolak anggun.
pub fn decode_encrypted_payload(
    payload: &[u8],
    aes_key: &[u8; 16],
    hmac_key: &[u8],
) -> Option<Vec<u8>> {
    if payload.len() < 2 + 16 + 16 {
        return None;
    }
    let enc_len = u16::from_be_bytes([payload[0], payload[1]]) as usize;
    if payload.len() < 2 + enc_len || enc_len < 16 {
        return None;
    }
    let iv: [u8; 16] = payload[2..18].try_into().ok()?;
    let ct = &payload[18..2 + enc_len];
    if ct.is_empty() || ct.len() % 16 != 0 {
        return None;
    }
    let cipher = Aes128CbcDec::new(aes_key.into(), (&iv).into());
    let mut buf = ct.to_vec();
    let plain = cipher
        .decrypt_padded_mut::<cipher::block_padding::NoPadding>(&mut buf)
        .ok()?
        .to_vec();
    if plain.is_empty() {
        return None;
    }
    // Lepas padding khas WinBox.
    let last = *plain.last()?;
    let strip = if last == 0 { 1 } else { last as usize + 1 };
    if strip > plain.len() {
        return None;
    }
    let body = &plain[..plain.len() - strip];
    if body.len() < 20 {
        return None;
    }
    let (msg, mac) = body.split_at(body.len() - 20);
    if hmac_sha1(hmac_key, msg) != mac {
        return None;
    }
    Some(msg.to_vec())
}
