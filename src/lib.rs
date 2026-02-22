//! Classical cipher implementations in Rust.
//!
//! Currently supported:
//! - Caesar cipher
//! - Vigenere cipher
//!
//! # Examples
//! ```rust
//! use string_cipher::{caesar, vigenere};
//!
//! let caesar_cipher = caesar::encrypt("Attack at Dawn!", 5);
//! assert_eq!(caesar_cipher, "Fyyfhp fy Ifbs!");
//!
//! let vigenere_cipher = vigenere::encrypt("Attack at Dawn!", "LEMON");
//! assert_eq!(vigenere_cipher, "Lxfopv ef Rnhr!");
//! ```
//!
pub mod caesar;
pub mod vigenere;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docs_examples_compile() {
        let caesar_cipher = caesar::encrypt("Attack at Dawn!", 5);
        assert_eq!(caesar_cipher, "Fyyfhp fy Ifbs!");

        let vigenere_cipher = vigenere::encrypt("Attack at Dawn!", "LEMON");
        assert_eq!(vigenere_cipher, "Lxfopv ef Rnhr!");
    }
}
