use std::io;

fn main() {
    //     let x: i16 = 1234;
    //     let _h = 0xfa;
    //     let _b = 0b101101;
    //     let f = 2.3458837342759124890850989;
    //     println!("F is: {f}");
    //     let f: f32 = 2.344575834758493473289248;
    //     println!("F is: {f}");
    //
    //     println!("{x}");
    //
    //     let _t = true;
    //     let _f:bool = false;
    //     let _z: char = 'X';
    //     let eagle = '🦅';
    //
    //     println!("{eagle}");

    // Tuple Type:
    //     let tup = (1, -2, 3.13, "Hello");
    //     let (_x, y, _z, q) = tup;
    //
    //     println!("{y} + {q}");
    //
    //     println!("{}", tup.1);

    // Array Type:
    //     let arr = [1, 2, 3, 4, 5];
    //
    //     let _a: [i32; 5] = [-345, -424, 672, 22, 1];
    //
    //     let a = [3; 5];
    //
    //     let first = arr[0];
    //     let second = a[1];
    //     println!("{first} + {second}");
    //
    let a = [1, 2, 3, 4, 5];

    
    let mut index = String::new();

    println!("Enter an index: ");
    io::stdin()
        .read_line(&mut index)
        .expect("Enter a valid index");

    let index: usize = index
                        .trim()
                        .parse()
                        .expect("Index entered was not a number");

    let element = a[index];

    println!("Element at index {index} is {element}");
}
