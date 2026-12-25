use std::io::{self, BufRead};
use std::process::ExitCode;
fn main() -> ExitCode {
    let mut matched = 0usize;
    for line in io::stdin().lock().lines().flatten() {
        if line.contains("\"severity\":\"err\"") || line.contains("\"severity\":\"crit\"") {
            println!("{}", line.trim());
            matched += 1;
        }
    }
    if matched > 0 { ExitCode::SUCCESS } else { ExitCode::from(3) }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
