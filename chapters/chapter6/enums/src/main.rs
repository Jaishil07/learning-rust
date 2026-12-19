use std::net::{Ipv4Addr, Ipv6Addr};

enum _IpAddrKind {
    V4 (Ipv4Addr),
    V6 (Ipv6Addr),
}

struct _IpAddr {
    kind: _IpAddrKind,
    address: String,
}

fn main() {
    // let _home = IpAddrKind::V4(Ipv4Addr::new(127, 0, 0, 1));
    // let _loopback = IpAddrKind::V6(Ipv6Addr::new(0, 12, 10, 0, 0, 1, 1, 12));

    let n: i32;
    n = 42;

    println!("Null: {n}");

    let _some_number = Some(5);
    let _some_char = Some('J');
    let _some_str = Some("Jaishil");

    let _some_none: Option<i32> = None;

    // let home = IpAddr {
    //     kind: IpAddrKind::V4,
    //     address: String::from("127.0.0.1"),
    // };

    // let loopback = IpAddr {
    //     kind: IpAddrKind::V6,
    //     address: String::from("::1"),
    // };
}
