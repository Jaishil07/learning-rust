fn main() {
    //     let mut x = 5;
    //     println!("The value of x is {x}");
    //     x = 6;
    //     println!("The value of x is {x}");
    //
    //     const THREE_HOURS_IN_SECONDS: u32 = 3 * 60 * 60;
    //     println!("{THREE_HOURS_IN_SECONDS}");

    let x = 5;

    let x = x + 1;
    println!("{x}");

    let x = x + 3;

    {
        let x = x * 2;
        println!("Value of x in inner block is: {x}");
    } 

    println!("Value of x in outer block is: {x}");

    // let mut spaces = "   ";
    // spaces = spaces.len();

    let spaces = "    ";
    let spaces = spaces.len();
    
    println!("The amount of spaces are: {spaces}");
}
