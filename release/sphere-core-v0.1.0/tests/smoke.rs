use std::process::Command;

fn bin() -> String {
  format!("{}/target/release/sphere-core", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn verify_cli_runs() {
  // build is done by CI step, but locally tests want a binary too:
  let _ = Command::new("cargo").args(["build","--release"]).status().unwrap();

  let out = Command::new(bin())
    .args(["verify","fixtures/certificate.json","fixtures/trace.json","fixtures/axioms.sha256"])
    .output()
    .expect("run failed");

  let s = String::from_utf8_lossy(&out.stdout).to_string();
  assert!(s.contains("VALID") || s.contains("INVALID"));
}
