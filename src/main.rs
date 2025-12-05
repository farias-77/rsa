mod math;
mod rsa;

use dialoguer::{Input, Select};

use crate::math::Int;
use crate::rsa::{PrivateKey, PublicKey};

const DEFAULT_P: Int = 61;
const DEFAULT_Q: Int = 53;
const DEFAULT_E: Int = 17;
const MAX_TEXT_BYTES: usize = 256;

struct CurrentKeys {
    public: Option<PublicKey>,
    private: Option<PrivateKey>,
}

enum MainMenuOption {
    GenerateKeys,
    Encrypt,
    Decrypt,
    Exit,
}

enum GenerateKeysOption {
    DefaultPQ,
    ManualPQ,
}

fn main() {
    let mut keys = CurrentKeys {
        public: None,
        private: None,
    };

    loop {
        match show_main_menu() {
            MainMenuOption::GenerateKeys => handle_generate_keys(&mut keys),
            MainMenuOption::Encrypt => handle_encrypt(&keys),
            MainMenuOption::Decrypt => handle_decrypt(&keys),
            MainMenuOption::Exit => break,
        }
    }
}

fn show_main_menu() -> MainMenuOption {
    clear_screen();
    println!("=== RSA CLI ===\n");

    let items = vec![
        "Generate keys",
        "Encrypt",
        "Decrypt",
        "Exit",
    ];

    let selection = Select::new()
        .with_prompt("Choose an option")
        .items(&items)
        .default(0)
        .interact()
        .unwrap_or(3);

    match selection {
        0 => MainMenuOption::GenerateKeys,
        1 => MainMenuOption::Encrypt,
        2 => MainMenuOption::Decrypt,
        _ => MainMenuOption::Exit,
    }
}

fn show_generate_keys_menu() -> GenerateKeysOption {
    let items = vec![
        "Use default p and q (61, 53)",
        "Enter p and q manually",
    ];

    let selection = Select::new()
        .with_prompt("How do you want to generate the keys?")
        .items(&items)
        .default(0)
        .interact()
        .unwrap_or(0);

    match selection {
        0 => GenerateKeysOption::DefaultPQ,
        _ => GenerateKeysOption::ManualPQ,
    }
}

fn handle_generate_keys(keys: &mut CurrentKeys) {
    clear_screen();
    println!("=== Generate RSA keys ===\n");

    let choice = show_generate_keys_menu();

    let result = match choice {
        GenerateKeysOption::DefaultPQ => {
            println!(
                "Generating keys with p = {}, q = {} and e = {}",
                DEFAULT_P, DEFAULT_Q, DEFAULT_E
            );
            rsa::generate_keys_with_default_e(DEFAULT_P, DEFAULT_Q)
        }
        GenerateKeysOption::ManualPQ => {
            let p_str: String = Input::new()
                .with_prompt("Enter p (prime)")
                .interact_text()
                .unwrap_or_else(|_| String::new());
            let q_str: String = Input::new()
                .with_prompt("Enter q (prime, different from p)")
                .interact_text()
                .unwrap_or_else(|_| String::new());

            let p: Int = match p_str.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Invalid p. Use a valid integer.");
                    wait_for_enter();
                    return;
                }
            };

            let q: Int = match q_str.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Invalid q. Use a valid integer.");
                    wait_for_enter();
                    return;
                }
            };

            let use_default_e_items = vec!["Use default e (17)", "Enter e manually"];
            let e_choice = Select::new()
                .with_prompt("How do you want to choose e?")
                .items(&use_default_e_items)
                .default(0)
                .interact()
                .unwrap_or(0);

            let e: Int = if e_choice == 0 {
                DEFAULT_E
            } else {
                let e_str: String = Input::new()
                    .with_prompt("Enter e (coprime with phi)")
                    .interact_text()
                    .unwrap_or_else(|_| String::new());
                match e_str.trim().parse() {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!("Invalid e. Use a valid integer.");
                        wait_for_enter();
                        return;
                    }
                }
            };

            rsa::generate_keys(p, q, e)
        }
    };

    match result {
        Ok((public, private)) => {
            println!("Keys generated successfully:");
            println!("  n = {}", public.n);
            println!("  e = {}", public.e);
            println!("  d = {}", private.d);

            keys.public = Some(public);
            keys.private = Some(private);
        }
        Err(err) => {
            eprintln!("Error generating keys: {}", err);
        }
    }

    wait_for_enter();
}

fn handle_encrypt(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Encrypt ===\n");

    let items = vec!["Encrypt number", "Encrypt text", "Back to main menu"];

    let selection = Select::new()
        .with_prompt("What do you want to encrypt?")
        .items(&items)
        .default(0)
        .interact()
        .unwrap_or(2);

    match selection {
        0 => handle_encrypt_number(keys),
        1 => handle_encrypt_text(keys),
        _ => {}
    }
}

fn handle_decrypt(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Decrypt ===\n");

    let items = vec!["Decrypt number", "Decrypt text", "Back to main menu"];

    let selection = Select::new()
        .with_prompt("What do you want to decrypt?")
        .items(&items)
        .default(0)
        .interact()
        .unwrap_or(2);

    match selection {
        0 => handle_decrypt_number(keys),
        1 => handle_decrypt_text(keys),
        _ => {}
    }
}

fn choose_public_key(keys: &CurrentKeys) -> PublicKey {
    if let Some(pk) = keys.public {
        let items = vec![
            format!("Use current public key (n = {}, e = {})", pk.n, pk.e),
            "Enter public key manually".to_string(),
        ];

        let choice = Select::new()
            .with_prompt("How do you want to choose the public key?")
            .items(&items)
            .default(0)
            .interact()
            .unwrap_or(0);

        if choice == 0 {
            pk
        } else {
            read_public_key_from_input()
        }
    } else {
        println!("No current public key found. Please enter n and e.");
        read_public_key_from_input()
    }
}

fn choose_private_key(keys: &CurrentKeys) -> PrivateKey {
    if let Some(sk) = keys.private {
        let items = vec![
            format!("Use current private key (n = {}, d = {})", sk.n, sk.d),
            "Enter private key manually".to_string(),
        ];

        let choice = Select::new()
            .with_prompt("How do you want to choose the private key?")
            .items(&items)
            .default(0)
            .interact()
            .unwrap_or(0);

        if choice == 0 {
            sk
        } else {
            read_private_key_from_input()
        }
    } else {
        println!("No current private key found. Please enter n and d.");
        read_private_key_from_input()
    }
}

fn handle_encrypt_number(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Encrypt number ===\n");

    let pk = choose_public_key(keys);

    let m_str: String = Input::new()
        .with_prompt("Enter numeric message m (integer >= 0 and < n)")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let m: Int = match m_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid message. Use a valid integer.");
            wait_for_enter();
            return;
        }
    };

    match rsa::encrypt(m, &pk) {
        Ok(c) => {
            println!("Ciphertext (c) = {}", c);
        }
        Err(err) => {
            eprintln!("Error encrypting: {}", err);
        }
    }

    wait_for_enter();
}

fn handle_encrypt_text(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Encrypt text ===\n");

    let pk = choose_public_key(keys);

    let plaintext: String = Input::new()
        .with_prompt("Enter plaintext")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let bytes = plaintext.into_bytes();

    if bytes.len() > MAX_TEXT_BYTES {
        eprintln!(
            "Text too long ({} bytes). Maximum allowed is {} bytes.",
            bytes.len(),
            MAX_TEXT_BYTES
        );
        wait_for_enter();
        return;
    }

    match rsa::encrypt_bytes(&bytes, &pk) {
        Ok(blocks) => {
            let ciphertext: String = blocks
                .iter()
                .map(|b| b.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            println!("Ciphertext blocks (space-separated integers):");
            println!("{}", ciphertext);
        }
        Err(err) => {
            eprintln!("Error encrypting text: {}", err);
        }
    }

    wait_for_enter();
}

fn handle_decrypt_number(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Decrypt number ===\n");

    let sk = choose_private_key(keys);

    let c_str: String = Input::new()
        .with_prompt("Enter ciphertext c (integer >= 0 and < n)")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let c: Int = match c_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid ciphertext. Use a valid integer.");
            wait_for_enter();
            return;
        }
    };

    match rsa::decrypt(c, &sk) {
        Ok(m) => {
            println!("Recovered message (m) = {}", m);
        }
        Err(err) => {
            eprintln!("Error decrypting: {}", err);
        }
    }

    wait_for_enter();
}

fn handle_decrypt_text(keys: &CurrentKeys) {
    clear_screen();
    println!("=== Decrypt text ===\n");

    let sk = choose_private_key(keys);

    let input: String = Input::new()
        .with_prompt("Enter ciphertext blocks (space-separated integers)")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let mut blocks: Vec<Int> = Vec::new();

    for token in input.split_whitespace() {
        match token.parse::<Int>() {
            Ok(value) => blocks.push(value),
            Err(_) => {
                eprintln!("Invalid ciphertext. Please enter space-separated integers.");
                wait_for_enter();
                return;
            }
        }
    }

    if blocks.is_empty() {
        eprintln!("No ciphertext blocks provided.");
        wait_for_enter();
        return;
    }

    if blocks.len() > MAX_TEXT_BYTES {
        eprintln!(
            "Too many ciphertext blocks ({}). Maximum allowed is {}.",
            blocks.len(),
            MAX_TEXT_BYTES
        );
        wait_for_enter();
        return;
    }

    match rsa::decrypt_bytes(&blocks, &sk) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => {
                println!("Recovered text: {}", text);
            }
            Err(_) => {
                eprintln!("Decryption produced invalid UTF-8 bytes.");
            }
        },
        Err(err) => {
            eprintln!("Error decrypting text: {}", err);
        }
    }

    wait_for_enter();
}

fn read_public_key_from_input() -> PublicKey {
    let n_str: String = Input::new()
        .with_prompt("Enter n")
        .interact_text()
        .unwrap_or_else(|_| String::new());
    let e_str: String = Input::new()
        .with_prompt("Enter e")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let n: Int = match n_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid n. Using 0.");
            0
        }
    };

    let e: Int = match e_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid e. Using 0.");
            0
        }
    };

    PublicKey { n, e }
}

fn read_private_key_from_input() -> PrivateKey {
    let n_str: String = Input::new()
        .with_prompt("Enter n")
        .interact_text()
        .unwrap_or_else(|_| String::new());
    let d_str: String = Input::new()
        .with_prompt("Enter d")
        .interact_text()
        .unwrap_or_else(|_| String::new());

    let n: Int = match n_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid n. Using 0.");
            0
        }
    };

    let d: Int = match d_str.trim().parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("Invalid d. Using 0.");
            0
        }
    };

    PrivateKey { n, d }
}

fn wait_for_enter() {
    use std::io;

    println!("\nPress Enter to go back to the menu...");
    let mut buffer = String::new();
    let _ = io::stdin().read_line(&mut buffer);
}

fn clear_screen() {
    use std::io::{self, Write};

    // ANSI escape codes: clear screen and move cursor to home
    print!("\x1B[2J\x1B[H");
    let _ = io::stdout().flush();
}
