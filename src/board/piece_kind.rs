#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

impl PieceKind {
    pub const ALL: [Self; 6] = [
        Self::Pawn,
        Self::Rook,
        Self::Knight,
        Self::Bishop,
        Self::Queen,
        Self::King,
    ];

    pub const fn to_char(self) -> char {
        match self {
            Self::Pawn => 'p',
            Self::Rook => 'r',
            Self::Knight => 'n',
            Self::Bishop => 'b',
            Self::Queen => 'q',
            Self::King => 'k',
        }
    }

    pub const fn from_char(character: char) -> Option<Self> {
        match character.to_ascii_lowercase() {
            'p' => Some(Self::Pawn),
            'r' => Some(Self::Rook),
            'n' => Some(Self::Knight),
            'b' => Some(Self::Bishop),
            'q' => Some(Self::Queen),
            'k' => Some(Self::King),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PieceKind;

    const CASES: [(PieceKind, char); 6] = [
        (PieceKind::Pawn, 'p'),
        (PieceKind::Rook, 'r'),
        (PieceKind::Knight, 'n'),
        (PieceKind::Bishop, 'b'),
        (PieceKind::Queen, 'q'),
        (PieceKind::King, 'k'),
    ];

    #[test]
    fn piece_kinds_to_char() {
        for (kind, character) in CASES {
            assert_eq!(kind.to_char(), character);
        }
    }

    #[test]
    fn piece_kinds_from_char() {
        for (kind, character) in CASES {
            assert_eq!(PieceKind::from_char(character), Some(kind));

            assert_eq!(
                PieceKind::from_char(character.to_ascii_uppercase()),
                Some(kind)
            );
        }
    }

    #[test]
    fn invalid_char_returns_none() {
        for character in ['x', 'X', '1', ' ', '?', '/', '♔'] {
            assert_eq!(PieceKind::from_char(character), None);
        }
    }

    #[test]
    fn piece_kind_roundtrip() {
        for kind in PieceKind::ALL {
            assert_eq!(PieceKind::from_char(kind.to_char()), Some(kind));
        }
    }
}
