use super::color::*;
use super::piece_kind::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    piece_kind: PieceKind,
    color: Color,
}

impl Piece {
    pub const fn new(color: Color, piece_kind: PieceKind) -> Self {
        Piece { piece_kind, color }
    }

    pub const fn to_char(&self) -> char {
        match self.color {
            Color::White => self.piece_kind.to_char().to_ascii_uppercase(),
            Color::Black => self.piece_kind.to_char(),
        }
    }

    pub fn from_char(character: char) -> Option<Self> {
        let kind = PieceKind::from_char(character)?;
        Some(Piece::new(
            if character.is_ascii_uppercase() {
                Color::White
            } else {
                Color::Black
            },
            kind,
        ))
    }

    pub const fn color(&self) -> Color {
        self.color
    }

    pub const fn piece_kind(&self) -> PieceKind {
        self.piece_kind
    }
}

#[cfg(test)]
pub mod tests {

    use super::*;

    #[test]
    fn create_piece() {
        let rook = Piece::new(Color::Black, PieceKind::Rook);

        assert_eq!(rook.color(), Color::Black);
        assert_eq!(rook.piece_kind(), PieceKind::Rook);

        let white_knight = Piece::new(Color::White, PieceKind::Knight);
        let black_knight = Piece::new(Color::Black, PieceKind::Knight);

        assert_eq!(white_knight.to_char(), 'N');
        assert_eq!(black_knight.to_char(), 'n');
    }

    #[test]
    fn white_piece_from_char() {
        assert_eq!(
            Piece::from_char('N'),
            Some(Piece::new(Color::White, PieceKind::Knight))
        );
    }

    #[test]
    fn black_piece_from_char() {
        assert_eq!(
            Piece::from_char('q'),
            Some(Piece::new(Color::Black, PieceKind::Queen))
        );
    }

    #[test]
    fn invalid_char_returns_none() {
        for character in ['x', 'X', '1', ' ', '?', '/', '♔'] {
            assert_eq!(Piece::from_char(character), None);
        }
    }

    #[test]
    fn piece_roundtrip() {
        for color in Color::ALL {
            for kind in PieceKind::ALL {
                let piece = Piece::new(color, kind);

                assert_eq!(Piece::from_char(piece.to_char()), Some(piece));
            }
        }
    }
}
