//! Command line front end for the selector modules.

mod batch;
mod keccak;
mod selector;

use std::env;
use std::process::ExitCode;

use selector::selector;

const USAGE: &str = "\
usage: selector [OPTIONS] [SIGNATURE]...

Compute 4-byte Ethereum selectors locally.

options:
  -f, --file <PATH>   read one signature per line, `-` for stdin
      --json          print one JSON object per selector
      --expect <HEX>  exit 3 unless the first selector matches HEX
  -h, --help          print this help
  -V, --version       print the crate version
";

fn main() -> ExitCode {
    run(env::args().skip(1).collect())
}

fn run(args: Vec<String>) -> ExitCode {
    let mut signatures: Vec<String> = Vec::new();
    let mut source: Option<String> = None;
    let mut expected: Option<String> = None;
    let mut json = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("selector {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--json" => json = true,
            "-f" | "--file" => {
                index += 1;
                match args.get(index) {
                    Some(path) => source = Some(path.clone()),
                    None => return usage_error("--file needs a path"),
                }
            }
            "--expect" => {
                index += 1;
                match args.get(index) {
                    Some(raw) => match normalize_hex(raw) {
                        Ok(value) => expected = Some(value),
                        Err(message) => return usage_error(&message),
                    },
                    None => return usage_error("--expect needs a hex selector"),
                }
            }
            flag if flag.starts_with('-') => {
                return usage_error(&format!("unknown flag `{flag}`"));
            }
            positional => signatures.push(positional.to_string()),
        }
        index += 1;
    }

    if let Some(path) = source {
        match batch::open(&path).and_then(|reader| batch::collect(reader)) {
            Ok(lines) => signatures.extend(lines),
            Err(err) => {
                eprintln!("error: cannot read {path}: {err}");
                return ExitCode::from(1);
            }
        }
    }

    if signatures.is_empty() {
        return usage_error("no signatures given");
    }

    let mut derived = Vec::with_capacity(signatures.len());
    for raw in &signatures {
        match selector(raw) {
            Ok(item) => derived.push(item),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(1);
            }
        }
    }

    for item in &derived {
        if json {
            println!(
                "{{\"signature\":\"{}\",\"selector\":\"0x{}\"}}",
                item.signature,
                item.hex()
            );
        } else {
            println!("0x{}\t{}", item.hex(), item.signature);
        }
    }

    if let Some(want) = expected {
        let got = derived[0].hex();
        if got != want {
            eprintln!("mismatch: expected 0x{want}, derived 0x{got}");
            return ExitCode::from(3);
        }
    }

    ExitCode::SUCCESS
}

fn normalize_hex(raw: &str) -> Result<String, String> {
    let body = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(raw);
    let lower = body.to_ascii_lowercase();
    if lower.len() != 8 || !lower.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("`{raw}` is not a 4-byte hex selector"));
    }
    Ok(lower)
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    eprintln!("try `selector --help`");
    ExitCode::from(2)
}
