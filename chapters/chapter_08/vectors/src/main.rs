use crate::SpreadsheetCells::{Float, Int, Text};

enum SpreadsheetCells {
    Text(String),
    Int(i32),
    Float(f64),
}

fn main() {
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);

    let mut v1 = vec![1, 2, 3, 4];
    v1.push(67);

    let third = &v1[2];
    println!("The third element is {third}");

    let third = v1.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element"),
    }
    // let _does_not_exits = v1[100];
    // let _does_not_exists_either = v1.get(1000);

    let mut v = vec![1, 2, 3, 4, 5];

    let first = &v[0];
    println!("The first element is: {first}");

    v.push(6);

    for i in &mut v {
        *i += 50;
    }

    for i in &v {
        println!("{i}");
    }

    let v = vec![
        SpreadsheetCells::Int(4),
        SpreadsheetCells::Float(4.32),
        SpreadsheetCells::Text(String::from("Jaishil")),
    ];

    for i in &v {
        match i {
            Text(j) => println!("{j}"),
            Int(j)  => println!("{j}"),
            Float(j)  => println!("{j}"),
        }
    }
}
