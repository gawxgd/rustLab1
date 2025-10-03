use rand::Rng;
use std::io;
use std::io::prelude::*;
use std::fs::File;

fn main() {
    let stdin = io::stdin();

    let result = loop {
        println!("Podaj liczbę");
        let user_input = stdin.lock().lines().next().unwrap().unwrap();
        let trimmed_input = user_input.trim();

        let mut converted_number;

        match trimmed_input.parse::<u64>() {
            Ok(x) => {
                if x == 0 {
                    break false;
                }
                converted_number = x;
            }

            Err(_) => {
                break true;
            }
        }

        let random_number = rand::thread_rng().gen_range(0..5);

        converted_number += random_number;
        println!("Converted number + random number =  {}", converted_number);

        let powers = generate_powers_to_array(converted_number);

        let collatz = check_collatz_for_array(powers);

        if let Err(e) = save_to_file(collatz) {
            println!("Failed to save to file {}", e);
            break true;
        }
    };

    if result == true {
        println!("Loop failed, there was some error");
    } else {
        println!("Loop successful");
    }

    additional_function();
}

fn generate_powers_to_array(x: u64) -> [u64; 10] {
    let mut powers = [0; 10];

    for i in 0..10 {
        powers[i] = x.pow(i as u32);
    }

    powers
}

fn check_collatz_for_number(n: u64) -> bool {
    let mut num = n;
    for _ in 0..100 {
        if num == 1 {
            return true;
        }
        num = if num % 2 == 0 {
            num / 2
        } else {
            num * 3 + 1
        };
    }
    false
}

fn check_collatz_for_array(arr: [u64; 10]) -> [bool; 10] {
    let mut results = [false; 10];

    for (i, &num) in arr.iter().enumerate() {
        results[i] = check_collatz_for_number(num);
    }

    results
}

fn save_to_file(arr: [bool; 10]) -> std::io::Result<()> {
    let mut file = File::create("xyz.txt").expect("Unable to create file");
    for num in arr.iter() {
        writeln!(file, "{}", num.to_string()).expect("Unable to write to file");
    }
    Ok(())
}

fn compare_something(x: u64) -> (u64, bool) {
    if x == 5 {
        (100, true)
    } else {
        (x, false)
    }
}

fn additional_function() {
    let mut x = 0;
    'outer: loop {
        println!("Entered the outer loop {}", x);

        let result = compare_something(x);

        loop {
            println!("Entered the inner loop {}", x);

            if result.1 == true {
                println!("breaking outer loop");
                break 'outer;
            }

            break;
        }

        x += 1;
    }

    println!("Exited the outer loop");
}
