#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32
}
impl Rectangle {
    fn calculate_area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size
        }
    }
}
fn main() {

    let rectangle = Rectangle {
        width: 32,
        height: 40
    };

    let rectangle2 = Rectangle {
        width: 90,
        height: 90
    };

    let sq = Rectangle::square(5);
    println!("{:?}", sq);
    println!("Can rectangle1 hold rectangle2? {}", rectangle2.can_hold(&rectangle));
    println!("The area of rectangle is: {}", rectangle.calculate_area());



    // let rect2 = rectangle2.calculate_area();
    // println!("The area of rectangle 2 is: {rect2}");

    // println!("The area of {:#?} is: {}", rectangle, rectangle.calculate_area());
}
