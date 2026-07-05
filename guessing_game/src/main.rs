use std::io;

use rand::Rng;

use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");

    let random_number: u8 = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");
        
        let mut guess = String::with_capacity(10);

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        println!("You guessed: {guess}");

        let guess: u8 = match guess.trim().parse() {
            Ok(number) => number,
            Err(_) => continue,
        };

        match guess.cmp(&random_number) {
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("Correcto Mundo");
                break;
            },
            Ordering::Less => println!("Too low :("),
        };
    }
}
