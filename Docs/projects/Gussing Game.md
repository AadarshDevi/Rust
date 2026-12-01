# Guessing Game

```rust
use std::io;

fn main() {
    println!("Guessing the Number!");

    println!("Enter a Guess:");

    // comment
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Unable to read line");

    println!("You guessed: {guess}");
}
```

## Using IO Lib

Using the input and output library from the rust std lib.

```rust
use std::io;
```

## Creating a Variable

```rust
let mut guess = String::new();
```

1. `let` creates a new var
2. `mut` makes val of var mutable (changeable)
3. `guess` identifier of the var
4. `String` type of the var
5. `String::new()` creates a new empty string

## Getting User Input

```rust
io::stdin()
.read_line( & mut guess)
.expect("Unable to read line");
```

1. `io::stdin()` Allows us to get user input from std input
2. `.read_line(&mut guess)` appends the user input to guess instead of overriding it. guess is passed in as an arg for
   the dest for the input. `&` means reference to the var making guess, not have duplicate values.
3. `.expect("Unable to read line");` If the `Result` is `Err` then this executes