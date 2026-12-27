use std::io;
use rand::prelude::*;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);
    println!("The secret number is: {secret_number}");
    loop{
        println!("Please input your guess.");
        // let is used to create variables,are immutable by default, but made mutable with mut
        // :: denotes that new is an associated function of the String type
        
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess) // it appends , ref are immutable by default, but  made mutable with mut
            .expect("Failed to read line"); // read_line returns a Result , which is an enum that can be in various states called variants(ok or err). expect is a method that will panic if the Result is an Err variant.

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a valid number!");
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!"); 
                break;
            },
        }  
    }
    
    let x=5;
    let y=4;
    println!("x = {x} & y+2={}", y + 2); // using  println with expression
}
