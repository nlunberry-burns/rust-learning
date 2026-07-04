use std::io;

use rand::Rng;

use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    let random_number: u8 = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is {random_number}");
  
    println!("Please input your guess.");
    
    let mut guess = String::with_capacity(10);

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");

    let guess: u8 = guess.trim().parse().expect("Invalid conversion");


    let x = 42;
    let y = &x;

    println!("x value   = {}", x);
    println!("&x        = {:p}", &x);
    println!("y value   = {:p}", y);
    println!("&y        = {:p}", &y);
    println!("*y        = {}", *y)



}
