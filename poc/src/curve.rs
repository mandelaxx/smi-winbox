//! Aritmetika kurva EC-SRP5 WinBox: Curve25519 bentuk Weierstrass.
//! Parameter dari spesifikasi terbuka PROTOCOL.md (MIT) — bukan kode MikroTik.

use num_bigint_dig::BigUint;
use num_traits::{One, Zero};
use sha2::{Digest, Sha256};

fn bu(hex: &str) -> BigUint {
    BigUint::parse_bytes(hex.as_bytes(), 16).unwrap()
}

pub fn p() -> BigUint {
    bu("7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffed")
}
pub fn r_order() -> BigUint {
    bu("1000000000000000000000000000000014def9dea2f79cd65812631a5cf5d3ed")
}
fn a_coef() -> BigUint {
    bu("2aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa984914a144")
}
fn mont_a() -> BigUint {
    BigUint::from(486662u32)
}
fn conv_from_m() -> BigUint {
    // A * inv(3) mod p
    let p = p();
    (mont_a() * modinv(&BigUint::from(3u32), &p)) % &p
}
fn conv_to_m() -> BigUint {
    let p = p();
    (&p - conv_from_m()) % &p
}

pub fn modinv(a: &BigUint, m: &BigUint) -> BigUint {
    // Fermat: a^(m-2) mod m (m prima)
    a.modpow(&(m - BigUint::from(2u32)), m)
}

fn fadd(a: &BigUint, b: &BigUint) -> BigUint {
    (a + b) % p()
}
fn fsub(a: &BigUint, b: &BigUint) -> BigUint {
    let p = p();
    (a + &p - (b % &p)) % &p
}
fn fmul(a: &BigUint, b: &BigUint) -> BigUint {
    (a * b) % p()
}

/// Titik affine; None = titik tak hingga.
#[derive(Debug, Clone, PartialEq)]
pub struct Point(pub Option<(BigUint, BigUint)>);

impl Point {
    pub fn infinity() -> Self {
        Point(None)
    }
    pub fn neg(&self) -> Self {
        match &self.0 {
            None => Point(None),
            Some((x, y)) => Point(Some((x.clone(), fsub(&BigUint::zero(), y)))),
        }
    }
    pub fn add(&self, other: &Point) -> Point {
        let (x1, y1) = match &self.0 {
            None => return other.clone(),
            Some(v) => v,
        };
        let (x2, y2) = match &other.0 {
            None => return self.clone(),
            Some(v) => v,
        };
        let p = p();
        if x1 == x2 && fadd(y1, y2).is_zero() {
            return Point::infinity();
        }
        let lambda = if x1 == x2 && y1 == y2 {
            // (3x^2 + a) / 2y
            let num = fadd(&fmul(&BigUint::from(3u32), &fmul(x1, x1)), &a_coef());
            let den = fmul(&BigUint::from(2u32), y1);
            fmul(&num, &modinv(&den, &p))
        } else {
            let num = fsub(y2, y1);
            let den = fsub(x2, x1);
            fmul(&num, &modinv(&den, &p))
        };
        let x3 = fsub(&fsub(&fmul(&lambda, &lambda), x1), x2);
        let y3 = fsub(&fmul(&lambda, &fsub(x1, &x3)), y1);
        Point(Some((x3, y3)))
    }
    pub fn mul(&self, k: &BigUint) -> Point {
        let mut result = Point::infinity();
        let mut addend = self.clone();
        let mut k = k.clone();
        while !k.is_zero() {
            if (&k & BigUint::one()) == BigUint::one() {
                result = result.add(&addend);
            }
            addend = addend.add(&addend);
            k >>= 1;
        }
        result
    }
    /// (x Montgomery 32 byte BE, paritas y) — bentuk wire pubkey.
    pub fn to_montgomery(&self) -> ([u8; 32], u8) {
        let (x, y) = self.0.as_ref().expect("titik tak hingga");
        let xm = fadd(x, &conv_to_m());
        (to32(&xm), if (y & BigUint::one()) == BigUint::one() { 1 } else { 0 })
    }
    /// x Montgomery minimal-length BE (tanpa padding 32 byte).
    /// Inilah encoding `z` RouterOS (libucrypto bin(), terbukti live m2ir:
    /// 11/900 login divergen leading-zero diterima server). Padded-32
    /// divergen ~1/256 login dan akan gagal.
    pub fn montgomery_x_minimal(&self) -> Vec<u8> {
        let (x, _) = self.0.as_ref().expect("titik tak hingga");
        minimal_be(&fadd(x, &conv_to_m()))
    }
}

/// Encoding big-endian minimal-length: byte nol di depan dibuang.
/// Nol = satu byte 0x00. Dipakai preimage REDP-1 dan nilai `z`.
pub fn minimal_be(v: &BigUint) -> Vec<u8> {
    if v.is_zero() {
        return vec![0];
    }
    v.to_bytes_be()
}

pub fn to32(v: &BigUint) -> [u8; 32] {
    let b = v.to_bytes_be();
    let mut out = [0u8; 32];
    let start = 32usize.saturating_sub(b.len());
    out[start..].copy_from_slice(&b[b.len().saturating_sub(32)..]);
    out
}

/// Akar kuadrat mod p (Tonelli–Shanks; p ≡ 1 mod 4).
fn sqrt_mod(n: &BigUint) -> Option<BigUint> {
    let p = p();
    if n.is_zero() {
        return Some(BigUint::zero());
    }
    // Legendre
    let ls = n.modpow(&((&p - BigUint::one()) >> 1), &p);
    if ls != BigUint::one() {
        return None;
    }
    // p - 1 = q * 2^s, q ganjil
    let mut q = &p - BigUint::one();
    let mut s = 0u32;
    while (&q & BigUint::one()).is_zero() {
        q >>= 1;
        s += 1;
    }
    // cari non-residu z
    let mut z = BigUint::from(2u32);
    loop {
        let l = z.modpow(&((&p - BigUint::one()) >> 1), &p);
        if l == &p - BigUint::one() {
            break;
        }
        z += BigUint::one();
    }
    let mut m = s;
    let mut c = z.modpow(&q, &p);
    let mut t = n.modpow(&q, &p);
    let mut r = n.modpow(&((&q + BigUint::one()) >> 1), &p);
    loop {
        if t == BigUint::one() {
            return Some(r);
        }
        let mut i = 1u32;
        let mut t2 = fmul(&t, &t);
        while t2 != BigUint::one() {
            t2 = fmul(&t2, &t2);
            i += 1;
            if i >= m {
                return None;
            }
        }
        let b = c.modpow(&(BigUint::one() << ((m - i - 1) as usize)), &p);
        m = i;
        c = fmul(&b, &b);
        t = fmul(&t, &c);
        r = fmul(&r, &b);
    }
}

/// Angkat x Montgomery menjadi titik kurva dengan paritas y yang diminta.
pub fn lift_x(mont_x: &BigUint, parity: u8) -> Option<Point> {
    let p = p();
    let x = mont_x % &p;
    let y2 = (fmul(&fmul(&x, &x), &x) + fmul(&mont_a(), &fmul(&x, &x)) + &x) % &p;
    let y = sqrt_mod(&y2)?;
    let xw = fadd(&x, &conv_from_m());
    let y_parity = if (&y & BigUint::one()) == BigUint::one() { 1 } else { 0 };
    let y = if y_parity == parity { y } else { fsub(&BigUint::zero(), &y) };
    Some(Point(Some((xw, y))))
}

pub fn generator() -> Point {
    lift_x(&BigUint::from(9u32), 0).expect("generator")
}

pub fn gen_public_key(priv32: &[u8; 32]) -> ([u8; 32], u8) {
    let k = BigUint::from_bytes_be(priv32);
    generator().mul(&k).to_montgomery()
}

/// Preimage iterasi REDP-1: minimal-length bin(x), BUKAN padded 32 byte.
/// Seed input tetap fixed-32B (terbukti m2ir grounding §7); yang
/// minimal-length adalah preimage loop-nya.
pub fn redp1_preimage(x: &BigUint) -> Vec<u8> {
    minimal_be(x)
}

/// redp1: hash-ke-titik. x = SHA-256(seed); loop h = SHA-256(bin(x))
/// dengan bin() minimal-length, P = lift(h, parity), else x += 1.
pub fn redp1(x: &[u8; 32], parity: u8) -> Point {
    let mut cur = BigUint::from_bytes_be(&Sha256::digest(x));
    loop {
        let h: [u8; 32] = Sha256::digest(redp1_preimage(&cur)).into();
        if let Some(pt) = lift_x(&BigUint::from_bytes_be(&h), parity) {
            return pt;
        }
        cur += BigUint::one();
    }
}

pub fn password_validator_priv(username: &str, password: &str, salt: &[u8]) -> [u8; 32] {
    let inner: [u8; 32] = Sha256::digest(format!("{username}:{password}").as_bytes()).into();
    let mut h = Sha256::new();
    h.update(salt);
    h.update(inner);
    h.finalize().into()
}
