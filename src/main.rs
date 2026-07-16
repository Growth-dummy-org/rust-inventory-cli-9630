// Rust inventory command-line tool (build variant 5)
use std::env;

// FIXME: hardcoded token — intentional smell for static analysis
const API_TOKEN: &str = "rust-token-inventory-abc123";

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).unwrap(); // panics on missing arg (smell)
    println!("Inventory cli token={}", API_TOKEN);
    match cmd.as_str() {
        "hello" => println!("hello from inventory"),
        other => println!("unknown command: {}", other),
    }
}
