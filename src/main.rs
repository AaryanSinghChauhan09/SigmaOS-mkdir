#![forbid(unsafe_code)]
use sigmaos_mkdir::{mkdir, MkdirOpts};
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn parse_mode(s: &str) -> Option<u32> {
    // accept octal or symbolic-ish "755"/"u=rwx"
    u32::from_str_radix(s.trim_start_matches('0'), 8).ok()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: mkdir [OPTION]... DIRECTORY...\n\nCreate the DIRECTORY(ies), if they do not already exist.\n\n  -m, --mode=MODE   set file mode (as in chmod), not a+rwx - umask\n  -p, --parents     make parent directories as needed\n  -v, --verbose     print a message for each created directory\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    let mut o = MkdirOpts::default();
    let mut dirs: Vec<String> = Vec::new();
    let mut i = 0;
    let mut bad = false;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "-p" | "--parents" => o.parents = true,
            "-v" | "--verbose" => o.verbose = true,
            "-m" | "--mode" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("mkdir: option requires an argument -- 'm'");
                    return ExitCode::from(1);
                }
                o.mode = parse_mode(&args[i]);
            }
            s if s.starts_with("--mode=") => o.mode = parse_mode(&s[7..]),
            s if s.starts_with("-m") && s.len() > 2 => o.mode = parse_mode(&s[2..]),
            s if s.starts_with('-') && s.len() > 1 => {
                // combined short opts containing only p/v/m handled above; others literal? treat as error
                for c in s[1..].chars() {
                    match c {
                        'p' => o.parents = true,
                        'v' => o.verbose = true,
                        'm' => {
                            eprintln!("mkdir: option requires an argument -- 'm'");
                            return ExitCode::from(1);
                        }
                        _ => {
                            eprintln!("mkdir: invalid option -- '{}'", c);
                            bad = true;
                        }
                    }
                }
            }
            _ => dirs.push(a.clone()),
        }
        i += 1;
    }
    if bad {
        eprintln!("Try 'mkdir --help' for more information.");
        return ExitCode::from(1);
    }
    if dirs.is_empty() {
        eprintln!("mkdir: missing operand");
        eprintln!("Try 'mkdir --help' for more information.");
        return ExitCode::from(1);
    }
    let mut status = ExitCode::SUCCESS;
    for d in &dirs {
        match mkdir(d, &o) {
            Ok(created) => {
                if o.verbose {
                    for c in created {
                        let _ = writeln!(io::stdout(), "mkdir: created directory '{c}'");
                    }
                }
            }
            Err(e) => {
                let _ = writeln!(io::stderr(), "mkdir: cannot create directory '{d}': {e}");
                status = ExitCode::from(1);
            }
        }
    }
    status
}
