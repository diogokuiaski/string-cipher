//! Caesar cipher implementation.

/// Encrypts `input` with a Caesar cipher using `shift`.
/// Non-ASCII alphabetic characters are left unchanged.
pub fn encrypt(input: &str, shift: i8) -> String {
    shift_ascii_letters(input, shift)
}

/// Decrypts `input` with a Caesar cipher using `shift`.
/// Non-ASCII alphabetic characters are left unchanged.
pub fn decrypt(input: &str, shift: i8) -> String {
    shift_ascii_letters(input, -shift)
}

fn shift_ascii_letters(input: &str, shift: i8) -> String {
    let normalized = ((shift % 26) + 26) % 26;

    input
        .bytes()
        .map(|b| {
            if (b'a'..=b'z').contains(&b) {
                let base = b'a';
                let offset = (b - base + normalized as u8) % 26;
                (base + offset) as char
            } else if (b'A'..=b'Z').contains(&b) {
                let base = b'A';
                let offset = (b - base + normalized as u8) % 26;
                (base + offset) as char
            } else {
                b as char
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_and_decrypts() {
        let plain = "Attack at Dawn!";
        let cipher = encrypt(plain, 5);
        assert_eq!(cipher, "Fyyfhp fy Ifbs!");
        assert_eq!(decrypt(&cipher, 5), plain);
    }

    #[test]
    fn handles_negative_shift() {
        assert_eq!(encrypt("abc", -1), "zab");
        assert_eq!(decrypt("zab", -1), "abc");
    }

    #[test]
    fn ignores_non_alpha() {
        assert_eq!(encrypt("123-._", 10), "123-._");
    }
}
