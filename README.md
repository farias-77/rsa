# RSA

This repository contains a small, **didactic implementation of RSA**, plus an **interactive terminal CLI** to experiment with key generation, encryption, and decryption.

It is **not** intended for production use or for securing real systems. The goal is to help understand how RSA works mathematically and to provide a playful UI for trying it out.

-   The **math and core RSA logic** were written with the goal of understanding the algorithm step by step.
-   The **CLI experience** was built in a more exploratory, _vibecoding_ style together with `GPT-5.1-Codex-Max`, to turn the core into a nicer interactive tool.

---

## Project Structure

-   `src/math.rs` – basic number theory utilities:

    -   `Int = i128` type alias
    -   `gcd` – Euclidean algorithm
    -   `egcd` – extended Euclidean algorithm
    -   `mod_inv` – modular inverse using `egcd`
    -   `mod_pow` – fast modular exponentiation (binary exponentiation)
    -   `is_prime` – simple deterministic primality check by trial division

-   `src/rsa.rs` – RSA primitives:

    -   `PublicKey { n, e }`
    -   `PrivateKey { n, d }`
    -   `generate_keys(p, q, e)` – builds `(PublicKey, PrivateKey)` from two primes and a public exponent
    -   `generate_keys_with_default_e(p, q)` – same as above with fixed `e = 17`
    -   `encrypt(m, &PublicKey)` / `decrypt(c, &PrivateKey)` – numeric RSA for a single integer message
    -   `encrypt_bytes(bytes, &PublicKey)` / `decrypt_bytes(blocks, &PrivateKey)` – convenience helpers to encrypt/decrypt byte slices (used for text)

-   `src/main.rs` – interactive CLI:
    -   Menu-based interface using `dialoguer`
    -   Supports:
        -   Generating keys (with default or manual `p`, `q`, and `e`)
        -   Encrypting and decrypting **numbers**
        -   Encrypting and decrypting **text** (with a size limit)
    -   Clears the terminal and behaves like a small TUI-style app.

---

## How the RSA Implementation Works

### Key Generation

Given two primes `p` and `q` and a public exponent `e`:

1. Compute `n = p * q`.
2. Compute Euler’s totient: `phi = (p - 1) * (q - 1)`.
3. Validate `e`:
    - `1 < e < phi`
    - `gcd(e, phi) == 1`
4. Compute the private exponent `d` as the modular inverse of `e` modulo `phi`:
    - `d = e^{-1} mod phi`, using `mod_inv` from `math.rs`.
5. Build:
    - `PublicKey { n, e }`
    - `PrivateKey { n, d }`

This is done in `rsa::generate_keys` and `rsa::generate_keys_with_default_e`.

The implementation is intentionally straightforward and uses small integer types (`i128`) and naive primality checks so that it’s easier to read and reason about.

### Numeric Encryption and Decryption

For a numeric message `m` (`0 <= m < n`):

-   **Encrypt**:
    -   `c = m^e mod n` (using `mod_pow`)
    -   Implemented in `rsa::encrypt`
-   **Decrypt**:
    -   `m = c^d mod n`
    -   Implemented in `rsa::decrypt`

There are explicit checks:

-   Messages/ciphertexts must be non-negative.
-   Messages/ciphertexts must be strictly less than `n`.

If these checks fail, the functions return a descriptive `Err(String)`.

### Text Encryption and Decryption

1. **Encoding**:
    - The plaintext string is turned into UTF‑8 bytes (`String::into_bytes()`).
    - There is a hard limit `MAX_TEXT_BYTES` (currently 256 bytes) to keep things small and simple.
2. **Encrypting bytes** (`rsa::encrypt_bytes`):
    - Each byte `b` is treated as an integer message `m = b as Int`.
    - The numeric `encrypt` is applied to each byte.
    - The result is a vector of ciphertext integers.
3. **Decrypting bytes** (`rsa::decrypt_bytes`):
    - For each ciphertext block, the numeric `decrypt` is applied.
    - The result `m` must be in `[0, 255]`; otherwise an error is returned.
    - Valid bytes are collected into a `Vec<u8>`.
    - The CLI tries to decode them back into a UTF‑8 `String`.

This is absolutely **not** how you would build a secure text encryption scheme in practice, but it is easy to follow: “encrypt each byte individually with RSA”.

---

## CLI Overview

When you run the binary, you get a full-screen style menu in the terminal:

1. **Main menu**

    - `Generate keys`
    - `Encrypt`
    - `Decrypt`
    - `Exit`

2. **Generate keys**

    - Option to:
        - Use default `p = 61`, `q = 53`, and `e = 17`, or
        - Enter `p` and `q` manually (and choose `e` manually or use the default).
    - On success, it prints `n`, `e`, and `d`, and stores the keys as the “current” keys for later operations.

3. **Encrypt**

    - Submenu:
        - `Encrypt number`
        - `Encrypt text`
        - `Back to main menu`
    - In both flows you can choose:
        - Use the current public key, or
        - Enter `n` and `e` manually.
    - **Encrypt number**:
        - Prompts for `m` (integer, `0 <= m < n`).
        - Prints the ciphertext integer `c`.
    - **Encrypt text**:
        - Prompts for plaintext.
        - Enforces the text length limit.
        - Prints **space-separated ciphertext integers** (one per byte).

4. **Decrypt**
    - Submenu:
        - `Decrypt number`
        - `Decrypt text`
        - `Back to main menu`
    - In both flows you can choose:
        - Use the current private key, or
        - Enter `n` and `d` manually.
    - **Decrypt number**:
        - Prompts for a ciphertext integer `c`.
        - Prints the recovered numeric message `m`.
    - **Decrypt text**:
        - Prompts for space-separated ciphertext integers (e.g. copy-pasted from the encrypt-text step).
        - Enforces a maximum number of blocks.
        - Decrypts to bytes and tries to decode as UTF‑8.
        - On success, prints the recovered text.

Throughout the CLI, errors are reported with clear messages, and you can navigate using arrow keys and Enter.

---

## Running the Project

Requirements:

-   Rust toolchain (`cargo`, `rustc`)
-   Network access to download the `dialoguer` crate on first build

Build:

```bash
cargo build
```

Run:

```bash
cargo run
```

Then follow the interactive menus to:

-   Generate a key pair
-   Encrypt/decrypt numbers
-   Encrypt/decrypt short text messages

---

## Important Disclaimer

This project is **purely educational**:

-   Uses very small integer sizes (`i128`) and simple primes.
-   Primality testing is naive (trial division).
-   There is no padding (such as OAEP or PKCS#1).
-   Text encoding is done by encrypting individual bytes.

Do **not** use this code to secure real data or in any production system. It is designed to make RSA transparent and hackable for learning, not to be cryptographically safe.\*\*\*
