fn main() {
    let mut s1:String = String::from("Hello");

    let _r1 = &mut s1;
    let _r2 = &mut s1;

    // change_str(&mut s1);
    
    // let len = calculate_length(&s1);
    // println!("{s1}: {r1} {r2}");
}

fn _change_str(s: &mut String) {
    s.push_str(" My guy");
}

fn _calculate_length(s:&String) -> usize {
    s.len()
}
