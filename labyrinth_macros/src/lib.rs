//! `labyrinth_macros` crate provides procedural macros for compile-time obfuscation. NOT MEANT TO BE USED STANDALONE.
//!
//! This crate includes macros like `encrypt_string` and `flow_stmt` which are used
//! to enhance the security of Rust code by obfuscating strings and control flows.
use proc_macro::TokenStream;
use quote::quote;
use rand::seq::SliceRandom;
use rand::Rng;
use std::env;
use syn::*;

/// A procedural macro that adds a compile-time randomly generated loop and variables.
///
/// # Note
/// The unsafe operation is meant to help the dummy loop survive compiler optimizations. only writes to dummy variable
///
#[proc_macro]
pub fn flow_stmt(_: TokenStream) -> TokenStream {
    let mut rng = rand::thread_rng();

    let initial_value = rng.gen_range(1..=10);
    let increment_value = rng.gen_range(1..=4);
    let upper_bound = rng.gen_range(50..=100);
    let add_extra_dummy_variable = rng.gen_bool(0.5);

    let mut statements = vec![
        quote! { let mut _dummy_counter = std::hint::black_box(#initial_value as i32); },
        quote! { let _dummy_increment = std::hint::black_box(#increment_value as i32); },
        quote! { let _dummy_upper_bound = std::hint::black_box(#upper_bound as i32); },
    ];

    //add random dummy variable occasionally
    if add_extra_dummy_variable {
        let extra_dummy_value = rng.gen_range(1..=10);
        statements.push(
            quote! { let _extra_dummy_var = std::hint::black_box(#extra_dummy_value as i32); },
        );
    }

    //randomize the order of variable assignments
    statements.shuffle(&mut rng);

    let loop_block = quote! {
        loop {
            if std::hint::black_box(_dummy_counter) > std::hint::black_box(_dummy_upper_bound) {
                break;
            }
            //hide what expr evaluates to to stop compiler
            _dummy_counter = std::hint::black_box(std::hint::black_box(_dummy_counter) + std::hint::black_box(_dummy_increment));
        }
    };

    let generated_loop = quote! {
        {
            let _is_dummy_145 = true;
            #(#statements)*
            #loop_block
        }
    };

    TokenStream::from(generated_loop)
}
/// A procedural macro that encrypts a string literal at compile time.
///
/// # Parameters
/// - `input`: The string literal to be encrypted.
///
#[proc_macro]
pub fn encrypt_string(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let string = input.value();

    //set key to seeded env key or default
    let key = env::var("CRYPTIFY_KEY").unwrap_or_else(|_| "xnasff3wcedj".to_string());

    let encrypted_string = xor_cipher(&string, &key);

    let output = quote! {
        cryptify::decrypt_string(#encrypted_string)
    };

    TokenStream::from(output)
}

fn xor_cipher(input: &str, key: &str) -> String {
    input
        .chars()
        .zip(key.chars().cycle())
        .map(|(input_char, key_char)| xor_char(input_char, key_char))
        .collect()
}

//XOR only the low 8 bits so every char round-trips and output up to U+00FF never changes.
//surrogates and the max code point are 256-aligned, so the result is always a valid char.
//must match xor_char in cryptify
fn xor_char(c: char, key_char: char) -> char {
    char::from_u32(c as u32 ^ (key_char as u8) as u32).expect("low-byte XOR yields a valid char")
}

//for self-contained tests
#[allow(dead_code)]
fn decrypt_string(encrypted: &str) -> String {
    let key = std::env::var("CRYPTIFY_KEY").unwrap_or_else(|_| "xnasff3wcedj".to_string());
    encrypted
        .chars()
        .zip(key.chars().cycle())
        .map(|(encrypted_char, key_char)| xor_char(encrypted_char, key_char))
        .collect()
}

//unit tests testing decryption logic
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xor_cipher_and_decrypt() {
        std::env::remove_var("CRYPTIFY_KEY");
        let key = "xnasff3wcedj";
        let test_strings = ["Hello", "World", "1234", "!@#$%^&*()"];

        for &original in &test_strings {
            let encrypted = xor_cipher(original, &key);
            let decrypted = decrypt_string(&encrypted);
            assert_eq!(original, decrypted, "Failed for string: {}", original);
        }
    }
    //cryptify 3.2.1 and older can be paired with newer 3.x macros by cargo update,
    //so what its decryption returns must not change
    #[test]
    fn test_old_cryptify_decrypts_the_same() {
        let old_xor = |input: &str, key: &str| -> String {
            input
                .chars()
                .zip(key.chars().cycle())
                .map(|(c, k)| ((c as u8) ^ (k as u8)) as char)
                .collect()
        };
        let key = "xnasff3wcedj";
        let latin1: String = (0..=0xFFu8).map(char::from).collect();
        assert_eq!(old_xor(&latin1, key), xor_cipher(&latin1, key));
        for s in [latin1.as_str(), "h\u{e9}llo \u{2192} \u{65e5}\u{672c} \u{1f980}"] {
            assert_eq!(old_xor(&old_xor(s, key), key), old_xor(&xor_cipher(s, key), key));
        }
    }
    #[test]
    fn test_every_char_round_trips() {
        for key_char in ['\0', 'x', '\u{ff}'] {
            for c in '\0'..=char::MAX {
                assert_eq!(c, xor_char(xor_char(c, key_char), key_char));
            }
        }
    }
    #[test]
    fn test_xor_cipher_and_decrypt_customkey() {
        //set key
        std::env::set_var("CRYPTIFY_KEY", "testkey");
        //test loc from encrypt_string meant to extract key
        let key = env::var("CRYPTIFY_KEY").unwrap_or_else(|_| "xnasff3wcedj".to_string());
        assert_eq!(key, "testkey");

        let test_strings = ["Hello", "World", "1234", "!@#$%^&*()"];
        for &original in &test_strings {
            let encrypted = xor_cipher(original, &key);
            let decrypted = decrypt_string(&encrypted);
            assert_eq!(original, decrypted, "Failed for string: {}", original);
        }
    }
}
