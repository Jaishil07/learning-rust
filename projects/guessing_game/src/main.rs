<<<<<<< HEAD
fn main() {
    println!("Hello, world!");
=======
use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the Number!");

    let secret_number = rand::rng().random_range(1..=100);


    loop {
        println!("Please Enter your guess...");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read the line");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Your guess: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too Small"),
            Ordering::Greater => println!("Too Large"),
            Ordering::Equal => {
                println!("On Spot");
                break;
            },
        }
    }
>>>>>>> 1c8fa55e0a6d7451fb97da7aa4a7a626ca48d03db0e3a84488dea98d179ec46e
}
