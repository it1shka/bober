use derive_more::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, From, Not, Shl, ShlAssign, Shr,
    ShrAssign,
};
use std::fmt;

use crate::game_state::square::{Square, SquareOffset};

pub type BitboardMask = u32;

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    // derive_more traits:
    From,
    BitAnd,
    BitOr,
    BitXor,
    Not,
    Shl,
    Shr,
    BitAndAssign,
    BitOrAssign,
    BitXorAssign,
    ShlAssign,
    ShrAssign,
)]
#[repr(transparent)]
pub struct Bitboard(pub BitboardMask);

macro_rules! assert_square_validity {
    ($square:expr) => {
        debug_assert!($square.is_valid(), "bitboard: square is invalid");
    };
}

impl Bitboard {
    pub const HEIGHT: usize = 8;
    pub const WIDTH: usize = 4;
    pub const SQUARES: usize = Self::HEIGHT * Self::WIDTH;

    pub const ALL_OCCUPIED: Self = Self(BitboardMask::MAX);
    pub const INIT_DARK: Self = Self(0b0000_0000_0000_0000_0000_1111_1111_1111);
    pub const INIT_LIGHT: Self = Self(0b1111_1111_1111_0000_0000_0000_0000_0000);
    pub const DARK_PROMOTION_RANK: Self = Self(0b1111_0000_0000_0000_0000_0000_0000_0000);
    pub const DARK_HOME_RANK: Self = Self(0b0000_0000_0000_0000_0000_0000_0000_1111);
    pub const LIGHT_PROMOTION_RANK: Self = Self(0b0000_0000_0000_0000_0000_0000_0000_1111);
    pub const LIGHT_HOME_RANK: Self = Self(0b1111_0000_0000_0000_0000_0000_0000_0000);

    #[inline]
    pub const fn unbounded_shr(self, rhs: BitboardMask) -> Self {
        Self(self.0.unbounded_shr(rhs))
    }

    #[inline]
    pub const fn unbounded_shl(self, rhs: BitboardMask) -> Self {
        Self(self.0.unbounded_shl(rhs))
    }

    #[inline]
    pub const fn with(self, square: Square, set_to: bool) -> Self {
        assert_square_validity!(square);
        if set_to {
            Self(self.0 | (1 << square.0))
        } else {
            Self(self.0 & !(1 << square.0))
        }
    }

    #[inline]
    pub const fn not_empty(self) -> bool {
        self.0 != 0
    }

    #[inline]
    pub const fn is_occupied(self, square: Square) -> bool {
        assert_square_validity!(square);
        self.0 & (1 << square.0) != 0
    }

    #[inline]
    pub const fn first_occupied_square(self) -> Option<Square> {
        let offset = self.0.trailing_zeros();
        if offset < Self::SQUARES as BitboardMask {
            Some(Square(offset as SquareOffset))
        } else {
            None
        }
    }

    #[inline]
    pub const fn occupied_count(self) -> BitboardMask {
        self.0.count_ones()
    }

    pub const fn iter(self) -> BitboardIter {
        BitboardIter {
            bitboard: self,
            offset: 0,
        }
    }
}

impl From<Square> for Bitboard {
    fn from(value: Square) -> Self {
        assert_square_validity!(value);
        Self(1 << value.0)
    }
}

impl From<bool> for Bitboard {
    fn from(value: bool) -> Self {
        if value {
            Self::ALL_OCCUPIED
        } else {
            Self::default()
        }
    }
}

const SYMBOL_WHITE: char = '-';
const SYMBOL_EMPTY: char = '*';
const SYMBOL_OCCUPIED: char = 'X';

impl fmt::Display for Bitboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..Self::HEIGHT {
            for col in 0..Self::WIDTH {
                let offset = (Self::HEIGHT - row - 1) * Self::WIDTH + col;
                let square = Square(offset as SquareOffset);
                let symbol = if self.is_occupied(square) {
                    SYMBOL_OCCUPIED
                } else {
                    SYMBOL_EMPTY
                };
                if row % 2 == 0 {
                    write!(f, "{}{}", SYMBOL_WHITE, symbol)?;
                } else {
                    write!(f, "{}{}", symbol, SYMBOL_WHITE)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub struct BitboardIter {
    bitboard: Bitboard,
    offset: SquareOffset,
}

impl Iterator for BitboardIter {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(relative_square) = self.bitboard.first_occupied_square() {
            let square = relative_square + self.offset.into();
            let offset = relative_square.0 + 1;
            self.bitboard = self.bitboard.unbounded_shr(offset as BitboardMask);
            self.offset += offset;
            Some(square)
        } else {
            None
        }
    }
}

impl IntoIterator for Bitboard {
    type Item = Square;
    type IntoIter = BitboardIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unbounded_shr() {
        assert_eq!(
            Bitboard::ALL_OCCUPIED.unbounded_shr(100),
            Bitboard::default()
        );
    }

    #[test]
    fn test_unbounded_shl() {
        assert_eq!(
            Bitboard::ALL_OCCUPIED.unbounded_shl(100),
            Bitboard::default()
        );
    }

    #[test]
    fn test_with() {
        assert_eq!(
            Bitboard::default()
                .with(Square(0), true)
                .with(Square(2), true),
            Bitboard(0b101),
        );
    }

    #[test]
    fn test_not_empty() {
        assert!(!Bitboard::default().not_empty());
        assert!(Bitboard::ALL_OCCUPIED.not_empty());
        assert!(Bitboard::INIT_LIGHT.not_empty());
    }

    #[test]
    fn test_is_occupied() {
        let bitboard = Bitboard(0b100101);
        assert!(bitboard.is_occupied(Square(0)));
        assert!(!bitboard.is_occupied(Square(1)));
        assert!(bitboard.is_occupied(Square(2)));
        assert!(!bitboard.is_occupied(Square(3)));
        assert!(!bitboard.is_occupied(Square(4)));
        assert!(bitboard.is_occupied(Square(5)));
    }

    #[test]
    fn test_first_occupied_square() {
        let test_cases = [(0b1001010100, 2), (0b1, 0), (0b1111111111010000, 4)];
        for (bits, offset) in test_cases {
            assert_eq!(Bitboard(bits).first_occupied_square(), Some(Square(offset)));
        }
        assert_eq!(Bitboard::default().first_occupied_square(), None);
    }

    #[test]
    fn test_occupied_count() {
        assert_eq!(Bitboard::default().occupied_count(), 0);
        assert_eq!(Bitboard(0b011010).occupied_count(), 3);
    }

    #[test]
    fn test_iter() {
        let bitboard = Bitboard(0b1010010001);
        let squares = bitboard.into_iter().collect::<Vec<_>>();
        assert_eq!(squares, [Square(0), Square(4), Square(7), Square(9)]);
    }

    #[test]
    fn test_from_square() {
        assert_eq!(Bitboard::from(Square(0)), Bitboard(0b1));
        assert_eq!(Bitboard::from(Square(5)), Bitboard(0b100000));
    }

    #[test]
    fn test_from_bool() {
        assert_eq!(Bitboard::from(false), Bitboard::default());
        assert_eq!(Bitboard::from(true), Bitboard::ALL_OCCUPIED);
    }

    #[test]
    fn test_display() {
        assert_eq!(
            Bitboard::default()
                .to_string()
                .chars()
                .filter(|&symbol| symbol == SYMBOL_OCCUPIED)
                .count(),
            0
        );
        assert_eq!(
            Bitboard::ALL_OCCUPIED
                .to_string()
                .chars()
                .filter(|&symbol| symbol == SYMBOL_OCCUPIED)
                .count(),
            Bitboard::SQUARES
        )
    }
}
