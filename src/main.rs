// Include credits for uncial-licenses later
#[expect(dead_code, reason = "printed by the licenses builtin later")]
const CREDITS: &str = include_str!("../CREDITS.txt");

fn main() {
    println!("Pre-alpha software. No code yet.")
}
