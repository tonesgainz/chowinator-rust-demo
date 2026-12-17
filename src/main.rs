#![forbid(unsafe_code)]

use chowinator_rust_demo::{evaluate, fixture, Kind};
use std::process::ExitCode;

const USAGE: &str = "Usage: chowinator-rust-demo [simulation-only|research-only|pilot-ready]";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let name = args.next().unwrap_or_else(|| "pilot-ready".to_owned());
    if args.next().is_some() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    if matches!(name.as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let Some(evidence) = fixture(&name) else {
        eprintln!("Unknown scenario: {name}\n{USAGE}");
        return ExitCode::from(2);
    };
    match evaluate(evidence) {
        Ok(result) => {
            println!("Synthetic demo: {name}");
            println!("Score: {}/100", result.score);
            println!("Decision: {:?}", result.decision);
            println!("Why: {}", result.reason);
            for item in result.contributions {
                let note = if item.capped {
                    " (category cap reached)"
                } else if item.kind == Kind::Simulation {
                    " (simulations never score)"
                } else {
                    ""
                };
                println!("  {} [{:?}] +{}{note}", item.id, item.kind, item.points);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
