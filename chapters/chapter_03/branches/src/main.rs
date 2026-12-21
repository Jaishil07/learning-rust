fn main() {
    let x = 58;

    if x < 6 {
        println!("<6");
    } else {
        println!(">6");
    }

    let condition = true;
    let number = if condition {"five"} else {"six"};

    println!("The value of number is {number}");
}
