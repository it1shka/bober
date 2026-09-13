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

impl Bitboard {
    pub const HEIGHT: usize = 8;
    pub const WIDTH: usize = 4;
    pub const SQUARES: usize = Self::HEIGHT * Self::WIDTH;

    pub const INIT_DARK: Self = Self(0b0000_0000_0000_0000_0000_1111_1111_1111);
    pub const INIT_LIGHT: Self = Self(0b1111_1111_1111_0000_0000_0000_0000_0000);

    #[inline]
    pub const fn is_occupied(self, square: Square) -> bool {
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

    pub const fn iter(self) -> BitboardIter {
        BitboardIter {
            bitboard: self,
            offset: 0,
        }
    }
}

impl From<Square> for Bitboard {
    fn from(value: Square) -> Self {
        Self(1 << value.0)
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
            self.bitboard >>= relative_square.0 + 1;
            self.offset += relative_square.0 + 1;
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
