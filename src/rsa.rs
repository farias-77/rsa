use crate::math::{Int, gcd, is_prime, mod_inv, mod_pow};

#[derive(Debug, Clone, Copy)]
pub struct PublicKey {
    pub n: Int,
    pub e: Int,
}

#[derive(Debug, Clone, Copy)]
pub struct PrivateKey {
    pub n: Int,
    pub d: Int,
}

pub fn generate_keys(p: Int, q: Int, e: Int) -> Result<(PublicKey, PrivateKey), String> {
    if !is_prime(p) {
        return Err("p is not prime".to_string());
    }
    if !is_prime(q) {
        return Err("q is not prime".to_string());
    }
    if p == q {
        return Err("p and q must be different".to_string());
    }

    let n = p * q;
    let phi = (p - 1) * (q - 1);

    if e <= 1 || e >= phi {
        return Err("e must be between 1 and phi (exclusive)".to_string());
    }

    if gcd(e, phi) != 1 {
        return Err("gcd(e, phi) != 1, choose a different e".to_string());
    }

    let d = match mod_inv(e, phi) {
        Some(val) => val,
        None => {
            return Err(
                "could not compute the modular inverse of e mod phi".to_string(),
            )
        }
    };

    let public = PublicKey { n, e };
    let private = PrivateKey { n, d };

    Ok((public, private))
}

pub fn generate_keys_with_default_e(p: Int, q: Int) -> Result<(PublicKey, PrivateKey), String> {
    let e: Int = 17;
    generate_keys(p, q, e)
}

pub fn encrypt(m: Int, pk: &PublicKey) -> Result<Int, String> {
    if m < 0 {
        return Err("message m must not be negative".to_string());
    }
    if m >= pk.n {
        return Err("message m must be less than n".to_string());
    }

    let c = mod_pow(m, pk.e, pk.n);
    Ok(c)
}

pub fn decrypt(c: Int, sk: &PrivateKey) -> Result<Int, String> {
    if c < 0 {
        return Err("ciphertext c must not be negative".to_string());
    }
    if c >= sk.n {
        return Err("ciphertext c must be less than n".to_string());
    }

    let m = mod_pow(c, sk.d, sk.n);
    Ok(m)
}

pub fn encrypt_bytes(bytes: &[u8], pk: &PublicKey) -> Result<Vec<Int>, String> {
    let mut blocks = Vec::with_capacity(bytes.len());

    for &b in bytes {
        let m: Int = b.into();
        let c = encrypt(m, pk)?;
        blocks.push(c);
    }

    Ok(blocks)
}

pub fn decrypt_bytes(blocks: &[Int], sk: &PrivateKey) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::with_capacity(blocks.len());

    for &c in blocks {
        let m = decrypt(c, sk)?;
        if m < 0 || m > 255 {
            return Err(
                "decrypted value is outside valid byte range (0–255)".to_string(),
            );
        }
        bytes.push(m as u8);
    }

    Ok(bytes)
}
