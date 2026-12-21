
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Point(i32, i32, i32);

fn build_user(username: String, email: String) -> User{
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}


fn main() {
    let mut user1 = build_user(String::from("User88"), String::from("user1@xyz.com"));
    user1.username = String::from("User1");
    println!("{}, {}, {}, {}", user1.active, user1.username, user1.email, user1.sign_in_count);

    let user2 = User {
        username: String::from("User 2"),
        ..user1
    };

    println!("{}, {}, {}, {}", user1.active, user1.username, user2.email, user1.sign_in_count);

    let mut p1 = Point(23, -32, 0);
    p1.0 = 1;

    println!("({}, {}, {})", p1.0, p1.1, p1.2);
}
