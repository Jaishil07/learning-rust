use std::{collections::HashMap, io};

fn main() {
    let mut company_employees: HashMap<String, Vec<String>> = HashMap::new();

    println!("Enter the command below: ");

    let mut command = String::new();

    loop{
        io::stdin()
            .read_line(&mut command)
            .expect("Error in reading");

        let word: Vec<&str> = command.split_whitespace().collect();

        let name = word[1].to_string();
        let department = word[3].to_string();

        company_employees.insert(department, vec![name]);

        break;
    }

    println!("{company_employees:?}");
}
