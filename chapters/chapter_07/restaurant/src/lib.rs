pub use crate::front_of_house::hosting;
// use std::{cmp::Ordering, io};
// use std::io::{self, Write};

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}

        fn _seat_at_table() {}
    }

    mod serving {
        fn _take_orders() {}

        fn _serve_orders() {}

        fn _take_payment() {}
    }
}


mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        _fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                _fruit: String::from("Peaches"),
            }
        }
    }

    pub enum Appetizer {
        Soup,
        Salad,
    }
}

pub fn eat_at_restaurant() {
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("I would like to toast {}, please", meal.toast);

    let _order1 = back_of_house::Appetizer::Salad;
    let _order2 = back_of_house::Appetizer::Soup;

    hosting::add_to_waitlist();
    // println!("I would like, {}", meal.fruit);
}
