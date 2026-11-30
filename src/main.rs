use std::collections::HashMap;
use std::io;

fn main() {
    let mut map: HashMap<String, String> = HashMap::new();

    println!("Welcome to your personal local storage!");

    loop {
        println!("Options: 1) Set  2) Get  3) Delete  4) List  5) Quit");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line");

        if input.trim() == "1" {
            let mut key = String::new();
            let mut value = String::new();

            println!("Enter key:");
            io::stdin()
                .read_line(&mut key)
                .expect("failed to read line");

            println!("Enter value:");
            io::stdin()
                .read_line(&mut value)
                .expect("failed to read line");

            let key = String::from(key.trim());
            let value = String::from(value.trim());

            map.insert(key, value);

            println!("OK");
        } else if input.trim() == "2" {
            let mut key = String::new();

            println!("Enter key:");
            io::stdin()
                .read_line(&mut key)
                .expect("failed to read line");

            let key = String::from(key.trim());

            match map.get(&key) {
                Some(value) => println!("{value}"),
                None => println!("key not found"),
            }
        } else if input.trim() == "3" {
            let mut key = String::new();

            println!("Enter key:");
            io::stdin()
                .read_line(&mut key)
                .expect("failed to read line");

            let key = String::from(key.trim());

            match map.remove(&key) {
                Some(_) => println!("DELETED"),
                None => println!("key not found"),
            }
        } else if input.trim() == "4" {
            if map.is_empty() {
                println!("no keys stored");
            } else {
                for (key, value) in &map {
                    println!("{key} = {value}");
                }
            }
        } else if input.trim() == "5" {
            println!("Goodbye!");
            break;
        } else {
            println!("invalid input, please try again!");
        }
    }
}
