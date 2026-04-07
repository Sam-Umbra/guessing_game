use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!\n");

    let secret_num: u32 = rand::thread_rng().gen_range(1..=100);
    let mut how_many_guesses: u32 = 0;

    loop {
        println!("Please input your guess:");

        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        how_many_guesses += 1;

        match guess.cmp(&secret_num) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("\nYou win!");
                println!("You took {how_many_guesses} rounds to guess the correct number!");

                break;
            }
        }
    }
}
