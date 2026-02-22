//! Vigenere cipher implementation.

/// Encrypts `input` with a Vigenere cipher using `key`.
/// Only ASCII alphabetic characters are shifted; others are left unchanged.
/// The key advances only when an ASCII alphabetic character is processed.
pub fn encrypt(input: &str, key: &str) -> String {
    apply_keyed_shift(input, key, true)
}

/// Decrypts `input` with a Vigenere cipher using `key`.
/// Only ASCII alphabetic characters are shifted; others are left unchanged.
/// The key advances only when an ASCII alphabetic character is processed.
pub fn decrypt(input: &str, key: &str) -> String {
    apply_keyed_shift(input, key, false)
}

fn apply_keyed_shift(input: &str, key: &str, encrypting: bool) -> String {
    let key_shifts: Vec<u8> = key
        .bytes()
        .filter(|b| (b'a'..=b'z').contains(b) || (b'A'..=b'Z').contains(b))
        .map(|b| match b {
            b'a'..=b'z' => b - b'a',
            b'A'..=b'Z' => b - b'A',
            _ => 0,
        })
        .collect();

    if key_shifts.is_empty() {
        return input.to_string();
    }

    let mut key_index = 0usize;

    input
        .bytes()
        .map(|b| {
            let shift = key_shifts[key_index % key_shifts.len()];
            if (b'a'..=b'z').contains(&b) {
                let base = b'a';
                let offset = if encrypting {
                    (b - base + shift) % 26
                } else {
                    (b - base + 26 - shift) % 26
                };
                key_index += 1;
                (base + offset) as char
            } else if (b'A'..=b'Z').contains(&b) {
                let base = b'A';
                let offset = if encrypting {
                    (b - base + shift) % 26
                } else {
                    (b - base + 26 - shift) % 26
                };
                key_index += 1;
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
        let cipher = encrypt(plain, "LEMON");
        assert_eq!(cipher, "Lxfopv ef Rnhr!");
        assert_eq!(decrypt(&cipher, "LEMON"), plain);
    }

    #[test]
    fn preserves_case_and_skips_non_letters() {
        let plain = "HeLLo, World 123!";
        let cipher = encrypt(plain, "Key");
        assert_eq!(cipher, "RiJVs, Uyvjn 123!");
        assert_eq!(decrypt(&cipher, "Key"), plain);
    }

    #[test]
    fn handles_empty_or_non_alpha_key() {
        let plain = "No Change";
        assert_eq!(encrypt(plain, ""), plain);
        assert_eq!(encrypt(plain, "123-._"), plain);
    }
}
