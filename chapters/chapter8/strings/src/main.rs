use std::ptr::replace;

fn main() {
    let s = "Initial String";
    let _s = s.to_string();

    let s1 = String::from("Hello");
    let s2 = String::from(" World");

    let s  = s1 + &s2;
    println!("{s}");

    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}");
    println!("{s}");

    // let s = replace(&mut s[..4], s2);
    
    let contains = s.contains(&s1);
    println!("{contains}");

    let hello = "Здравствуйте";
    
    let s = &hello[0..4];
    println!("{s}");

    let s = "नमस्ते";
    for c in s.chars() {
        println!("{c}");
    }

    for b in s.bytes() {
        println!("{b}");
    }
}
