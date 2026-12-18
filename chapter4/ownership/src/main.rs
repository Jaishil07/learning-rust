fn main() {
    // let mut x = "Jaishil";
    // x.push_str("Khatri");
    // println!("{x}");

    //     let mut name = String::from("Jaishil");
    //     name.push_str(" Khatri");

    //     println!("{name}");
    //     drop(name);

    //     let s1 =  String::from("Hello");
    //     let s2 = s1.clone();

    //     println!("s1 = {s1}, s2 = {s2}");

    let s = String::from("Jaishil");
    string_print(s);

    // println!("{s}");

    let x = 5;
    num_print(x);
    println!("{x}");
}

fn string_print(str_name: String) {
    println!("{str_name}");
}

fn num_print(num: u32){
    println!("{num}");
}