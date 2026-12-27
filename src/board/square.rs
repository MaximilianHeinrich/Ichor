#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square(u8);

impl Square {
    const FILE_MASK: u8 = 0b0000_0111;
    const RANK_SHIFT: u8 = 3;
    const INVALID_BITS: u8 = 0b1100_0000;

    pub const fn new(index: u8) -> Option<Self> {
        if index & Self::INVALID_BITS == 0 {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn file(self) -> u8 {
        self.0 & Self::FILE_MASK
    }

    pub const fn rank(self) -> u8 {
        self.0 >> Self::RANK_SHIFT
    }

    pub const fn from_coords(file: u8, rank: u8) -> Option<Self> {
        if file < 8 && rank < 8 {
            Some(Self((rank << Self::RANK_SHIFT) | file))
        } else {
            None
        }
    }

    pub const fn bit(self) -> u64 {
        1u64 << self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Square;

    #[test]
    fn valid_square_indices() {
        for index in 0..64 {
            assert!(Square::new(index).is_some());
        }
    }

    #[test]
    fn invalid_square_indices() {
        for index in 64..=255 {
            assert!(Square::new(index).is_none());
        }
    }

    #[test]
    fn square_index() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();
            assert_eq!(square.index(), index as usize);
        }
    }

    #[test]
    fn square_file() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();

            assert_eq!(square.file(), index % 8);
        }
    }

    #[test]
    fn square_rank() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();

            assert_eq!(square.rank(), index / 8);
        }
    }

    #[test]
    fn square_from_coords() {
        for rank in 0..8 {
            for file in 0..8 {
                let square = Square::from_coords(file, rank).unwrap();

                assert_eq!(square.index(), (rank * 8 + file) as usize);
            }
        }
    }

    #[test]
    fn invalid_coords() {
        for rank in 0..=u8::MAX {
            for file in 0..=u8::MAX {
                if rank >= 8 || file >= 8 {
                    assert!(
                        Square::from_coords(file, rank).is_none(),
                        "Invalid coordinates accepted: file={file}, rank={rank}"
                    );
                }
            }
        }
    }

    #[test]
    fn coords_roundtrip() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();

            assert_eq!(
                Square::from_coords(square.file(), square.rank()),
                Some(square)
            );
        }
    }

    #[test]
    fn square_bit() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();

            assert_eq!(square.bit(), 2u64.pow(index as u32));
        }
    }

    #[test]
    fn square_bit_count() {
        for index in 0..64 {
            let square = Square::new(index).unwrap();

            assert_eq!(square.bit().count_ones(), 1);
        }
    }

    #[test]
    fn all_bits_covered() {
        let mut occupied = 0u64;

        for index in 0..64 {
            let square = Square::new(index).unwrap();
            occupied |= square.bit();
        }

        assert_eq!(occupied, u64::MAX);
    }

    #[test]
    fn corner_squares() {
        let a1 = Square::from_coords(0, 0).unwrap();
        let h1 = Square::from_coords(7, 0).unwrap();
        let a8 = Square::from_coords(0, 7).unwrap();
        let h8 = Square::from_coords(7, 7).unwrap();

        assert_eq!(a1.index(), 0);
        assert_eq!(h1.index(), 7);
        assert_eq!(a8.index(), 56);
        assert_eq!(h8.index(), 63);

        assert_eq!(a1.bit(), 1u64 << 0);
        assert_eq!(h1.bit(), 1u64 << 7);
        assert_eq!(a8.bit(), 1u64 << 56);
        assert_eq!(h8.bit(), 1u64 << 63);
    }

    #[test]
    fn square_size() {
        assert_eq!(size_of::<Square>(), 1);
    }
}
