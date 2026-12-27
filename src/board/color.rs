#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub const ALL: [Self; 2] = [Self::White, Self::Black];

    pub const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_opposite_is_black() {
        assert_eq!(Color::White.opposite(), Color::Black);
    }

    #[test]
    fn black_opposite_is_white() {
        assert_eq!(Color::Black.opposite(), Color::White);
    }

    #[test]
    fn opposite_twice_returns_original_color() {
        for color in Color::ALL {
            assert_eq!(color.opposite().opposite(), color);
        }
    }
}
