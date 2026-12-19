#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, rect: &Rectangle) -> bool {
        self.width >= rect.width && self.height >= rect.height
    }

    fn sqaure(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 25,
        height: 30,
    };
    let rect2 = Rectangle {
        width: 15,
        height: 20,
    };
    let rect3 = Rectangle {
        width: 45,
        height: 60,
    };

    println!("Rect is {rect1:?}");

    println!("The area of the rectange is {}", rect1.area());

    println!("{}, {}, {}", rect1.can_hold(&rect2), rect2.can_hold(&rect3), rect3.can_hold(&rect1));

    let sq1 = Rectangle::sqaure(5);
    println!("{sq1:#?}");
    // println!("Rect is {rect1:#?}");

    //     let scale = 2;
    //     let rect2 = Rectangle{
    //         width: dbg!(30 * scale),
    //         height: 50,
    //     };
    //
    //     dbg!(&rect2);
}

fn _area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
