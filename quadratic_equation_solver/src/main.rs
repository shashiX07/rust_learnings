use std::io::{self, Write};
use colored::Colorize;

struct Quad {
    a: f64,
    b: f64,
    c: f64,
}

impl Quad {
    fn new (a: f64, b: f64, c: f64) -> Self {
        Self {a, b, c}
    }

    fn discriminant(&self) -> f64 {
        (self.b * self.b) - (4.0 * self.a * self.c)
    }

    fn root_nature(&self) {
        let d: f64 = self.discriminant();
        if d > 0.0 {
            println!("{}", "Roots are real and distinct.".green());
        } else if d < 0.0 {
            println!("{}", "Roots are imaginary.".red().green());
        } else {
            println!("{}", "Roots are real and equal.".green());
        }
    }

    fn roots(&self) -> (f64, f64, bool) {
        let d: f64 = self.discriminant();
        if d > 0.0 {
            let x1: f64 = (-self.b + d.sqrt()) / (2.0 * self.a);
            let x2: f64 = (-self.b - d.sqrt()) / (2.0 * self.a);
            (x1, x2, true)
        } else if d == 0.0 {
            let x: f64 = -self.b / (2.0 * self.a);
            (x, x, true)
        } else {
            let x: f64 = (-self.b) / (2.0 * self.a);
            let b: f64 = (d.abs().sqrt()) / (2.0 * self.a);
            (x, b, false)
        }
    }
}

fn take_input(prompt: String) -> f64 {
    
    loop {
        let mut input: String = String::new();
        print!("{}", format!("Enter the value of {}: ", prompt).blue().italic());
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let value: f64 = match input.trim().parse() {
            Ok(value) => value,
            Err(_) => {
                println!("{}", "[!] Please enter a valid number".red());
                continue;
            }
        };
        break value;
    }
}

fn quadratic_variables() -> (f64, f64, f64) {
    let a: f64 = take_input("a (ax^2)".to_string());
    let b: f64 = take_input("b (bx)".to_string());
    let c: f64 = take_input("c (c)".to_string());
    (a, b, c)
}

fn main() {
    println!("{}", "===== Welcome to the Quadratic Equation Solver =====".blue().bold());
    println!("{}", "Quadratic Equation Format: ax^2 + bx + c = 0".blue().bold());


    let (a, b, c) = quadratic_variables();

    let equation = Quad::new(a, b, c);
    loop {
        println!("{}", "[*] Choose an option: ".blue());
        println!("{}", "1. Display Nature or roots".blue());
        println!("{}", "2. Display the Discriminant".blue());
        println!("{}", "3. Display the roots".blue());
        println!("{}", "4. Exit".blue());

        let mut selection: String = String::new();
        io::stdin().read_line(&mut selection).expect("failed to read input");

        let selection: i8 = match selection.trim().parse() {
            Ok(selection) => selection,
            Err(_) => {
                println!("{}", "[!] Please enter a valid number".red());
                continue;
            },
        };
        match selection {
            1 => {
                equation.root_nature();
            },
            2 => {
                let d: f64 = equation.discriminant();
                println!("{}", format!("[+] Discriminant: {}", d).green());
            }
            3 => {
                let (x1, x2, is_real) = equation.roots();
                if is_real {
                    println!("{}", format!("[+] Roots: {:.2} and {:.2}", x1, x2).green());
                } else {
                    println!("{}", format!("[+] Roots: {:.2} + {:.2}i and {:.2} - {:.2}i", x1, x2, x1, x2).green());
                }
            }
            4 => {
                println!("{}", "[*] Exiting...".yellow());
                break;
            },
            _ => {
                println!("{}", "[!] Please enter a valid option".red());
            }
        }
    }

}