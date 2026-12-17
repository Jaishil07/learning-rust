use std::io;

fn main() {
    println!("Enter the term: ");

    let mut n = String::new();

    io::stdin()
        .read_line(&mut n)
        .expect("Error in reading line");

    let n: u32 = n.trim().parse().expect("Enter a valid digit");

    let mut a: u128 = 0;
    let mut b: u128 = 1;

    
    for _ in 2..n{
        let fib_n = a + b;
        a = b;
        b = fib_n;
    }

    println!("The {n}th term is: {b}");
}
