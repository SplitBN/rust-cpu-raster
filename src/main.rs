mod math;
mod d;
use crate::math::Vec3;

fn main() {
    println!("Hello, world!");

    let a = Vec3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };

    let b = Vec3::new(4.0, 5.0, 6.0);

    println!("a + b = {:?}", a + b);
}
