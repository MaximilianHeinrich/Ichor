use ichor::board::color::Color;

const BANNER: &str = include_str!("banner.txt");

pub fn print_banner() {
    eprintln!("{BANNER}");
    eprintln!("Ichor v{}", env!("CARGO_PKG_VERSION"));
    eprintln!("Divine calculation.");
}

fn main() {
    print_banner();

    let color = Color::White;

    let opponent = color.opposite();

    assert_eq!(opponent, Color::Black);
    assert_eq!(color, Color::White);
}
