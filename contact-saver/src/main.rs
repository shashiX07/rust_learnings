use std::fs::OpenOptions;
use std::io::{self, BufRead, BufReader, Write};

fn main() {
    println!("========== Contact Saver CLI ==========");
    println!("welcome to the contact saver CLI. you can save you contact here.");

    loop {
        println!("Please select an option: ");
        println!("1. Save a contact");
        println!("2. View saved contacts");
        println!("3. Exit");

        let mut input: String = String::new();
        io::stdout().flush().expect("failed to flush");
        io::stdin().read_line(&mut input).expect("failed to read the input");
        let input: u8 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input. Please enter a number.");
                return;
            },
        };

        match input {
            1 => {
                let mut name: String = String::new();
                let mut phone_number: String = String::new();
                let mut email: String = String::new();

                println!("Enter the contact's name: ");
                io::stdout().flush().expect("failed to flush");
                io::stdin().read_line(&mut name).expect("failed to read the input");

                println!("Enter the contact's phone number: ");
                io::stdout().flush().expect("failed to flush");
                io::stdin().read_line(&mut phone_number).expect("failed to read the input");

                println!("Enter the contact's email: ");
                io::stdout().flush().expect("failed to flush");
                io::stdin().read_line(&mut email).expect("failed to read the input");

                save_contact(String::from("contacts.txt"), name.trim().to_string(), phone_number.trim().to_string(), email.trim().to_string());
                println!("Contact saved successfully!");
            },
            2 => {
                show_contacts(String::from("contacts.txt"));
            },
            3 => {
                println!("Exiting . . .");
                break;
            },
            _  => {
                println!("Please choose a valid option.");
            }

        }
    }
}

fn save_contact(path: String, name: String, phone_number: String, email: String) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .read(true)
        .open(path)
        .expect("failed to open the file");
    let contact = format!("{name}|{phone_number}|{email}");
    writeln!(file, "{contact}").expect("failed to write to the file");
}

fn show_contacts(path: String) {
    let file = OpenOptions::new()
        .read(true)
        .open(path)
        .expect("failed to open the file ");
    let is_empty: bool = file.metadata().expect("failed to read the metadata").len() == 0;
    if is_empty {
        println!("No contacts found.");
        return;
    }
    let reader = BufReader::new(&file);
    for line in reader.lines() {
        let line = line.expect("unable to read the line");
        let data: Vec<&str> = line.split("|").collect();
        println!("Name: {}, Phone Number: {}, Email: {}", data[0], data[1], data[2]);
    }
}