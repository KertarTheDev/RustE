#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() {
    if let Err(error) = ruste::cli::run(std::env::args_os().skip(1)) {
        // JSON escaping keeps errors inert in the terminal.
        eprintln!("{}", serde_json::json!({"error":error.to_string()}));
        std::process::exit(1);
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    eprintln!("This release of the RustE CLI requires Linux x86-64.");
    std::process::exit(1);
}
