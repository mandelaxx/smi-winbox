//! Autentikasi EC-SRP5 (ROS >= 6.43), legacy MD5 (ROS < 6.43, era 3.xx–6.42),
//! derivasi kunci sesi, dan frame terenkripsi AES-128-CBC + HMAC-SHA1.
//! Clean-room dari spesifikasi terbuka PROTOCOL.md (MIT).

use crate::curve::*;
use hmac::{Hmac, Mac};
use num_bigint_dig::BigUint;
use sha1::Sha1;
use sha2::{Digest, Sha256};

type HmacSha1 = Hmac<Sha1>;

pub fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

fn hkdf_custom(message: &[u8]) -> Vec<u8> {
    // HKDF varian referensi: PRK = HMAC-SHA1(key=64 byte nol, msg)
    let mut mac = HmacSha1::new_from_slice(&[0u8; 64]).unwrap();
    mac.update(message);
    let h1 = mac.finalize().into_bytes();
    let mut h2: Vec<u8> = Vec::new();
    let mut res = Vec::new();
    for i in 1..=2u8 {
        let mut mac = HmacSha1::new_from_slice(&h1).unwrap();
        mac.update(&h2);
        mac.update(&[i]);
        h2 = mac.finalize().into_bytes().to_vec();
        res.extend_from_slice(&h2);
    }
    res.truncate(0x24);
    res
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionKeys {
    pub send_aes: [u8; 16],
    pub recv_aes: [u8; 16],
    pub send_hmac: Vec<u8>,
    pub recv_hmac: Vec<u8>,
}

pub fn gen_stream_keys(server: bool, z_secret: &[u8; 32]) -> SessionKeys {
    let magic_send: &[u8] =
        b"On the client side, this is the send key; on the server side, it is the receive key.";
    let magic_recv: &[u8] =
        b"On the client side, this is the receive key; on the server side, it is the send key.";
    let (tx_magic, rx_magic) = if server {
        (magic_recv, magic_send)
    } else {
        (magic_send, magic_recv)
    };
    let derive = |magic: &[u8]| -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(z_secret);
        buf.extend_from_slice(&[0u8; 40]);
        buf.extend_from_slice(magic);
        buf.extend_from_slice(&[0xF2u8; 40]);
        let digest = Sha1::digest(&buf);
        hkdf_custom(&digest[..16])
    };
    let send = derive(tx_magic);
    let recv = derive(rx_magic);
    SessionKeys {
        send_aes: send[..16].try_into().unwrap(),
        recv_aes: recv[..16].try_into().unwrap(),
        send_hmac: send[16..].to_vec(),
        recv_hmac: recv[16..].to_vec(),
    }
}

/// Sisi klien EC-SRP5.
pub struct ClientAuth {
    pub priv_a: [u8; 32],
    pub pub_a: [u8; 32],
    pub pub_a_parity: u8,
}

impl ClientAuth {
    pub fn new(priv_a: [u8; 32]) -> Self {
        let (pub_a, pub_a_parity) = gen_public_key(&priv_a);
        Self { priv_a, pub_a, pub_a_parity }
    }
    /// Pesan pertama: [len][0x06][username\0][pub 32][parity]
    pub fn hello(&self, username: &str) -> Vec<u8> {
        let mut msg = username.as_bytes().to_vec();
        msg.push(0);
        msg.extend_from_slice(&self.pub_a);
        msg.push(self.pub_a_parity);
        let mut out = vec![msg.len() as u8, 0x06];
        out.extend_from_slice(&msg);
        out
    }
    /// Proses challenge server (pub_b 32 + parity + salt 16).
    /// Mengembalikan (konfirmasi klien 32 byte, kunci sesi, konfirmasi server yang diharapkan).
    pub fn respond(
        &self,
        username: &str,
        password: &str,
        pub_b: &[u8; 32],
        pub_b_parity: u8,
        salt: &[u8],
    ) -> Option<([u8; 32], SessionKeys, [u8; 32])> {
        let i = password_validator_priv(username, password, salt);
        let (x_gamma, _) = gen_public_key(&i);
        let v = redp1(&x_gamma, 1);
        let w_b = lift_x(&BigUint::from_bytes_be(pub_b), pub_b_parity)?.add(&v);
        let mut j_in = self.pub_a.to_vec();
        j_in.extend_from_slice(pub_b);
        let j = sha256(&j_in);
        let pt_scalar = (BigUint::from_bytes_be(&i) * BigUint::from_bytes_be(&j)
            + BigUint::from_bytes_be(&self.priv_a))
            % r_order();
        let z_pt = w_b.mul(&pt_scalar);
        // z = minimal-length MontX(Z), bukan padded 32 byte (m2ir terbukti live).
        let z = z_pt.montgomery_x_minimal();
        let secret = sha256(&z);
        let mut cc_in = j.to_vec();
        cc_in.extend_from_slice(&z);
        let client_cc = sha256(&cc_in);
        let mut sc_in = j.to_vec();
        sc_in.extend_from_slice(&client_cc);
        sc_in.extend_from_slice(&z);
        let server_cc = sha256(&sc_in);
        Some((client_cc, gen_stream_keys(false, &secret), server_cc))
    }
}

/// Sisi server EC-SRP5 (untuk mock router uji lokal saja).
pub struct ServerAuth {
    pub priv_b: [u8; 32],
    pub salt: [u8; 16],
    username: String,
    password: String,
}

impl ServerAuth {
    pub fn new(username: &str, password: &str, priv_b: [u8; 32], salt: [u8; 16]) -> Self {
        Self { priv_b, salt, username: username.into(), password: password.into() }
    }
    fn verifier_point(&self) -> (Point, [u8; 32]) {
        let i = password_validator_priv(&self.username, &self.password, &self.salt);
        let (x_gamma, _) = gen_public_key(&i);
        (redp1(&x_gamma, 1), i)
    }
    /// Challenge: pub_b = priv_b*G - V, beserta salt.
    pub fn challenge(&self) -> ([u8; 32], u8, [u8; 16]) {
        let (v, _) = self.verifier_point();
        let wb = generator()
            .mul(&BigUint::from_bytes_be(&self.priv_b))
            .add(&v.neg());
        let (x, parity) = wb.to_montgomery();
        (x, parity, self.salt)
    }
    /// Verifikasi konfirmasi klien; kembalikan (konfirmasi server, kunci sesi server).
    pub fn verify(
        &self,
        pub_a: &[u8; 32],
        pub_a_parity: u8,
        client_cc: &[u8; 32],
    ) -> Option<([u8; 32], SessionKeys)> {
        let (pub_b, _, _) = self.challenge();
        let (_, i) = self.verifier_point();
        let gamma = generator().mul(&BigUint::from_bytes_be(&i));
        let a_pt = lift_x(&BigUint::from_bytes_be(pub_a), pub_a_parity)?;
        let mut j_in = pub_a.to_vec();
        j_in.extend_from_slice(&pub_b);
        let j = sha256(&j_in);
        let inner = a_pt.add(&gamma.mul(&BigUint::from_bytes_be(&j)));
        let z_pt = inner.mul(&BigUint::from_bytes_be(&self.priv_b));
        let z = z_pt.montgomery_x_minimal();
        let mut cc_in = j.to_vec();
        cc_in.extend_from_slice(&z);
        if sha256(&cc_in) != *client_cc {
            return None;
        }
        let mut sc_in = j.to_vec();
        sc_in.extend_from_slice(client_cc);
        sc_in.extend_from_slice(&z);
        let secret = sha256(&z);
        Some((sha256(&sc_in), gen_stream_keys(true, &secret)))
    }
}

/// Legacy MD5 (ROS < 6.43): 0x00 || MD5(0x00 || password || salt)
pub fn legacy_md5_login_hash(password: &str, salt: &[u8]) -> Vec<u8> {
    use md5::Digest as _;
    let mut h = md5::Md5::new();
    h.update([0u8]);
    h.update(password.as_bytes());
    h.update(salt);
    let mut out = vec![0u8];
    out.extend_from_slice(&h.finalize());
    out
}

/// Era protokol hasil negosiasi/capability detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolEra {
    /// ROS 3.xx – 6.42: MD5 challenge, frame plaintext tag 0x01.
    LegacyMd5,
    /// ROS 6.43 – 7.24: EC-SRP5 + AES/HMAC tag 0x06.
    EcSrp5,
    /// ROS 7.25+ dan masa depan: EC-SRP5, descriptor/tipe baru ditoleransi.
    EcSrp5Future,
}

impl ProtocolEra {
    /// Klasifikasi dari versi RouterOS yang dilaporkan router (capability
    /// detection saat handshake). Versi tak dikenal di masa depan TIDAK
    /// ditolak — diperlakukan sebagai era terbaru dengan parser toleran.
    pub fn from_ros_version(major: u32, minor: u32) -> Self {
        match (major, minor) {
            (0..=5, _) => ProtocolEra::LegacyMd5,
            (6, 0..=42) => ProtocolEra::LegacyMd5,
            (6, _) => ProtocolEra::EcSrp5,
            (7, 0..=24) => ProtocolEra::EcSrp5,
            _ => ProtocolEra::EcSrp5Future,
        }
    }
}
