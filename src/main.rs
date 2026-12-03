//! Binary entrypoint for `skill-overlap-detector` (`sod`).

use std::io::Write;
use std::process::ExitCode;

use skill_overlap_detector::run_cli;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (code, output) = run_cli(&args);
    if code == 2 {
        let _ = std::io::stderr().write_all(output.as_bytes());
    } else {
        let _ = std::io::stdout().write_all(output.as_bytes());
    }
    ExitCode::from(u8::try_from(code).unwrap_or(2))
}
