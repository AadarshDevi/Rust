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
