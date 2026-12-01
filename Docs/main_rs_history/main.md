```rust
// main function like:
// - C/C++: int main()
// - Java: class Main { public static void main(String args) }

// compilation: rustc .\main.rs
// - rustc: rust compiler
// - .\main.rs: Rust file aka the start file in a rust project

// Run executable: .\main

fn main() {
    // the "!" is used to all a rust macro
    // for a fn, we don't have it
    println!("Hello, world!");
    println!("Welcome to the Rust programming language!");
}

// Create new project with cargo: `cargo new hello_cargo`
// project name has to be in snake case
// cargo: it is rust's version of maven
// `cargo init` to an existing rust project to make it use cargo

// Build a cargo project; cargo build
// Run a cargo project: target/debug/<executable>
```

