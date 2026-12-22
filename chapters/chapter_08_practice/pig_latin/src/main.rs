fn main() {
    let message = "Money follows my brother";
    let mut final_message = String::new();

    for s in message.trim().split_whitespace() {
        for c in s.chars() {
            if c == 'a'
                || c == 'e'
                || c == 'i'
                || c == 'o'
                || c == 'u'
                || c == 'A'
                || c == 'E'
                || c == 'I'
                || c == 'O'
                || c == 'U'
            {
                let mut s = s.to_string();
                s.push_str("-ay");
                final_message.push_str(&s);
                final_message.push_str(" ");
                break;
            } else {
                // let c = s[0..1].to_string();
                let mut s = s[1..].to_string();
                s.push_str("-");
                s.push(c);
                s.push_str("ay");
                final_message.push_str(&s);
                final_message.push_str(" ");
                break;
            }
        }
    }

    println!("{final_message}");
}
