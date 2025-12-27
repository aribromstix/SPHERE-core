use std::env;
use sphere_core::verify;

fn main() {
    let a: Vec<String> = env::args().collect();
    if a.len() != 4 {
        eprintln!("usage: sphere-core verify <certificate.json> <trace.json> <axioms.sha256>");
        std::process::exit(2);
    }

    let ok = verify::verify(&a[1], &a[2], &a[3]).unwrap_or(false);
    if ok {
        println!("VALID");
        std::process::exit(0);
    } else {
        println!("INVALID");
        std::process::exit(1);
    }
}
