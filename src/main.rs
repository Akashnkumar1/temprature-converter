use std::io;

fn main() {
    println!("Hello, Welcome to the temprature converter!  🌈");
    println!("🌡️ Please select an option. ");
    println!("1. Celsius to Fahrenheit!");
    println!("2. Celsius to Fahrenheit!");


    let mut choice = String::new();

    io::stdin().read_line(&mut choice).expect("Failed to read input");

    let choice: u32 = match choice.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("❌ Please enter a number!");
            return;
        }
    };

    if choice == 1 {
        celsius_to_fahrenheit();
    }
    else if choice == 2 {
        fahrenheit_to_celsius();
    }
    else {
        println!("❌ Please Enter a valid option!");
    }
}

fn celsius_to_fahrenheit() {
    println!("Enter celsius temprature!");

    let mut temprature = String::new();
    io::stdin().read_line(&mut temprature).expect("Failed to read temprature");
    let temprature: f64 = match temprature.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Enter a valid celsius temprature!");
            return;
        }
    };

    let fahrenheit = (temprature * 9.0/5.0) + 32.0;

    println!("{:.2}℃ is {:.2} ℉", temprature, fahrenheit);

}

fn fahrenheit_to_celsius() {
    println!("Enter fahrenheit temprature!");

    let mut temprature = String::new();
    io::stdin().read_line(&mut temprature).expect("Failed to read temprature");
    let temprature: f64 = match temprature.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Enter a valid fahrenheit temprature!");
            return;

        }
    };

    let celsius = (temprature - 32.0) * 5.0/ 9.0;

    println!("{:.2} ℉ is {:.2}℃", temprature, celsius);

}
