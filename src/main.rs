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

// Create new project with cargo: `cargo new hello_cargo`
// project name has to be in snake case
// cargo: it is rust's version of maven
// `cargo init` to an existing rust project to make it use cargo

// Build a cargo project; cargo build
// Run a cargo project: target/debug/<executable>
