use ichor::board::color::Color;

fn main() {
    println!("Hello, world!");

    let color = Color::White;

    let opponent = color.opposite();

    assert_eq!(opponent, Color::Black);
    assert_eq!(color, Color::White);
}