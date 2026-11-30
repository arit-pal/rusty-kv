use std::collections::HashMap;
use std::io;

fn main() {
    let mut map: HashMap<String, String> = HashMap::new();

    println!("Welcome to your personal local storage!");

    loop {
        let input = read_input("Options: 1) Set  2) Get  3) Delete  4) List  5) Quit");

        if input == "1" {
            let key = read_input("Enter key:");
            let value = read_input("Enter value:");

            map.insert(key, value);

            println!("OK");
        } else if input == "2" {
            let key = read_input("Enter key:");

            match map.get(&key) {
                Some(value) => println!("{value}"),
                None => println!("key not found"),
            }
        } else if input == "3" {
            let key = read_input("Enter key:");

            match map.remove(&key) {
                Some(_) => println!("DELETED"),
                None => println!("key not found"),
            }
        } else if input == "4" {
            if map.is_empty() {
                println!("no keys stored");
            } else {
                for (key, value) in &map {
                    println!("{key} = {value}");
                }
            }
        } else if input == "5" {
            println!("Goodbye!");
            break;
        } else {
            println!("invalid input, please try again!");
        }
    }
}

fn read_input(prompt: &str) -> String {
    let mut input = String::new();

    println!("{prompt}");

    io::stdin()
        .read_line(&mut input)
        .expect("failed to read line");

    String::from(input.trim())
}
