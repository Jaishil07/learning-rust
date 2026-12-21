use std::collections::HashMap;

fn main() {
    let mut v = vec![3, 1, 2, 1, 6, 6, 0, 7, 4, 3, 1, 8, 5, 5, 5, 5];
    v.sort();
    println!("{v:?}");

    let len = v.len();
    let median: usize = (len - 1) / 2;

    println!("The median is: {}", v[median]);

    let mut count_map: HashMap<i32, i32> = HashMap::new();

    for el in v {
        let count;
        let curr_count = count_map.get(&el);
        match curr_count {
            Some(i) => count = i + 1,
            None => count = 1,
        }

        count_map.insert(el, count);
    }

    println!("{count_map:?}");

    let mut greatest = 0;

    for (key, value) in &count_map {
        let curr_greatest = count_map.get(&greatest);
        match curr_greatest {
            Some(i) => {
                if value > i {
                    greatest = *key;
                }
            }
            None => greatest = *key,
        }
    }

    println!("The most repeated value is: {greatest}");
}
