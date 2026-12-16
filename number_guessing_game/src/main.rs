use rand;
use colored::Colorize;
use std::io::{self, Write};
use std::cmp::Ordering;

fn main() {
    println!("{}", "========== Number Guessing Game ==========".blue().bold());
    println!("{}", "Welcome to the Number Guessing Game! \nI have selected a random number between 1 and 100. Can you guess it?\n(type 'q' to quit)".blue().italic());
    
    let secret_number: i32 = rand::random_range(1..=100);
    let mut attempts: i32 = 0;
    let mut guesses: Vec<i32> = Vec::new();
    println!("|=== Start ===|");

    loop {
        let mut guess: String = String::new();
        println!("{}", ">>> Make a guess: ".blue());
        io::stdout().flush().expect("unable to flush");
        io::stdin().read_line(&mut guess).expect("unable to read input");

        if guess.trim().eq_ignore_ascii_case("q") {
            println!("{}", "Thanks for playing! Goodbye!".green());
            break;
        }

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{}", "Please enter a valid number!".red());
                continue;
            }
        };

        if guess < 1 || guess > 100 {
            println!("{}", "Please enter a number between 1 and 100!".red());
            continue;
        }

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{}", "Too small! Try again.".blue()),
            Ordering::Greater => println!("{}", "Too big! Try again.".blue()),
            Ordering::Equal => {
                println!("{}", "Congratulations! You guessed the number!".green().bold());
                break;
            }
        }

        guesses.push(guess);
        attempts = attempts + 1;
    }

    println!("{}", "|========== Game Stats ==========|".yellow().bold());
    println!("{}", format!("The secret number was: {}", secret_number).yellow());
    println!("{}", format!("Total attempts: {}", attempts).yellow());
    println!("{}", format!("Your guesses: {:?}", guesses).yellow());


}