use std::env;
use std::process;

use string_cipher::caesar;

fn main() {
    let mut args = env::args().skip(1);
    let mut mode: Option<Mode> = None;
    let mut shift: Option<i8> = None;
    let mut text_parts: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--encrypt" | "-e" => set_mode(&mut mode, Mode::Encrypt),
            "--decrypt" | "-d" => set_mode(&mut mode, Mode::Decrypt),
            "--shift" | "-s" => {
                let Some(shift_str) = args.next() else {
                    print_usage_and_exit("Missing value after --shift.");
                    return;
                };
                let value: i8 = match shift_str.parse() {
                    Ok(v) => v,
                    Err(_) => {
                        print_usage_and_exit("Shift must be an integer between -128 and 127.");
                        return;
                    }
                };
                shift = Some(value);
            }
            _ => text_parts.push(arg),
        }
    }

    let Some(mode) = mode else {
        print_usage_and_exit("Missing mode flag.");
        return;
    };
    let Some(shift) = shift else {
        print_usage_and_exit("Missing shift flag.");
        return;
    };
    if text_parts.is_empty() {
        print_usage_and_exit("Missing text input.");
        return;
    }
    let text = text_parts.join(" ");

    let result = match mode {
        Mode::Encrypt => caesar::encrypt(&text, shift),
        Mode::Decrypt => caesar::decrypt(&text, shift),
    };

    println!("{result}");
}

fn print_usage_and_exit(reason: &str) {
    eprintln!("{reason}");
    eprintln!("Usage: caesar-cli (--encrypt|--decrypt) --shift <n> <text>");
    eprintln!("Examples:");
    eprintln!("  caesar-cli --encrypt --shift 5 \"Attack at Dawn!\"");
    eprintln!("  caesar-cli --decrypt --shift 5 \"Fyyfhp fy Ifbs!\"");
    process::exit(2);
}

#[derive(Clone, Copy)]
enum Mode {
    Encrypt,
    Decrypt,
}

fn set_mode(current: &mut Option<Mode>, next: Mode) {
    if current.is_some() {
        print_usage_and_exit("Only one of --encrypt or --decrypt is allowed.");
    }
    *current = Some(next);
}
