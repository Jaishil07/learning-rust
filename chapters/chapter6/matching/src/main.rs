#[derive(Debug)]
enum UsState {
    _Alabama,
    Florida,
}

enum Coin {
    _Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::_Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:#?}");
            25
        }
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let coin = Coin::Dime;
    let coin2 = Coin::Nickel;
    let coin3 = Coin::Quarter(UsState::Florida);

    println!("The value of a dime is: {} ", value_in_cents(&coin));
    // println!("The value of a dime is: {} ", value_in_cents(&coin));
    println!("The value of a nickel is: {} ", value_in_cents(&coin2));
    println!("The value of a quarter is: {} ", value_in_cents(&coin3));

    let mut x = Some(5);
    let y: Option<i32> = None;
    x = plus_one(x);

    println!("{}", plus_one(x).unwrap());
    println!("{}", plus_one(y).expect("Y is a none"));

    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => (),
    }
}

fn add_fancy_hat() {}
fn remove_fancy_hat() {}
// fn move_ahead(_steps: u8){}
