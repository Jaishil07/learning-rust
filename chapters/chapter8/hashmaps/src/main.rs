use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("MI"), 18);
    scores.insert(String::from("RR"), 16);
    scores.insert("RCB".to_string(), 16);

    let team_name = String::from("MI");
    let points = scores.get(&team_name).copied().unwrap_or(0);

    println!("The points of {team_name} are {points}");

    for (key, value) in &scores {
       println!("{key} : {value}") 
    }

    scores.insert(team_name, 25);
    println!("{scores:?}");

    scores.entry("MI".to_string()).or_insert(20);
    scores.entry("CSK".to_string()).or_insert(2);

    println!("{scores:?}");

    let text = "Hello my name is my name Jaishil Jaishil Khatri";
    let mut map: HashMap<&str, i32> = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");
}
