//re-export proc macro crate
pub use labyrinth_macros::*;

/// A helper decryption function meant to decrypt encrypted strings at runtime
///
/// # Parameters
/// - `input`: The encrypted string literal
///
pub fn decrypt_string(encrypted: &str) -> String {
    let key = std::env::var("CRYPTIFY_KEY").unwrap_or_else(|_| "xnasff3wcedj".to_string());
    encrypted
        .chars()
        .zip(key.chars().cycle())
        .map(|(encrypted_char, key_char)| xor_char(encrypted_char, key_char))
        .collect()
}

//XOR only the low 8 bits so every char round-trips and output up to U+00FF never changes.
//surrogates and the max code point are 256-aligned, so the result is always a valid char.
//must match xor_char in labyrinth_macros
fn xor_char(c: char, key_char: char) -> char {
    char::from_u32(c as u32 ^ (key_char as u8) as u32).expect("low-byte XOR yields a valid char")
}
