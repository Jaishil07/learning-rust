use std::io;

fn main() {
    println!("Enter the temprature: ");

    let mut temp = String::new();

    io::stdin()
        .read_line(&mut temp)
        .expect("Error occured in input");

    let temprature: i32 = temp
        .trim()
        .parse()
        .expect("Enter a valid number");

    let temp_celcius = (temprature - 32) * 5/9;
    let temp_farenheit = (temprature * 9/5) + 32;

    println!("Temp in celcius: {temp_celcius}");
    println!("Temp in fareheit: {temp_farenheit}");
}
