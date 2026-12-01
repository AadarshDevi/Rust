// main function like:
// - C/C++: int main()
// - Java: class Main { public static void main(String args) }

// compilation: rustc .\main.rs
// - rustc: rust compiler
// - .\main.rs: Rust file aka the start file in a rust project

// Run executable: .\main

fn main() {
    println!("Guessing the Number!");

    println!("Enter a Guess:");

    // comment
    let mut guess = String::new();

    std::io::stdin()
        .read_line(&mut guess)
        .expect("Unable to read line");

// Build a cargo project; cargo build
// Run a cargo project: target/debug/<executable>
