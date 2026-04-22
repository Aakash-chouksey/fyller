use std::process;

fn main() {
    if let Err(e) = fileguard::cli::execute() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}