# string-cipher 🔐

![CI](https://github.com/diogokuiaskid/string-cipher/actions/workflows/ci.yml/badge.svg)
![License](https://img.shields.io/badge/License-MIT-green.svg)

Classical ciphers implemented in Rust, with a small, focused API and simple,
testable behavior. Useful for learning, demos, and toy projects — not for
real-world security.

## Features ✨

- Caesar cipher
- Vigenere cipher
- ASCII-only behavior that keeps non-letters unchanged
- Tested, minimal, and dependency-free

## Ciphers 📚

- Caesar cipher: https://en.wikipedia.org/wiki/Caesar_cipher
- Vigenere cipher: https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher

## Usage (crate) 🧰

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
string-cipher = "0.1"
```

Use it in your code:

```rust
use string_cipher::{caesar, vigenere};

let caesar_cipher = caesar::encrypt("Attack at Dawn!", 5);
assert_eq!(caesar_cipher, "Fyyfhp fy Ifbs!");

let vigenere_cipher = vigenere::encrypt("Attack at Dawn!", "LEMON");
assert_eq!(vigenere_cipher, "Lxfopv ef Rnhr!");
```

## Development 🛠️

```bash
cargo test
```
