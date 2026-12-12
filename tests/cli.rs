use std::process::Command;

#[test]
fn default_demo_and_invalid_input() {
    let executable = env!("CARGO_BIN_EXE_chowinator-rust-demo");
    let valid = Command::new(executable).output().unwrap();
    let output = String::from_utf8(valid.stdout).unwrap();
    assert!(valid.status.success());
    assert!(output.contains("Synthetic demo: pilot-ready"));
    assert!(output.contains("Score: 70/100"));
    assert!(output.contains("sim-01 [Simulation] +0 (simulations never score)"));
    let invalid = Command::new(executable).arg("missing").output().unwrap();
    assert_eq!(invalid.status.code(), Some(2));
    assert!(String::from_utf8(invalid.stderr)
        .unwrap()
        .contains("Usage:"));
}
