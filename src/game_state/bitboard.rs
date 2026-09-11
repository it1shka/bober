use std::{fmt, ops};

use crate::game_state::square::{Offset, Square};

pub type Mask = u32;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Bitboard(pub Mask);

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

    pub fn to_square(self) -> Option<Square> {
        for offset in 0..Self::SQUARES {
            let square = Square(offset as Offset);
            if self.is_occupied(square) {
                return Some(square);
            }
        }
        None
    }

    pub const fn iter(self) -> BitboardIter {
        BitboardIter {
            bitboard: self,
            square: Square(0),
        }
    }
}

impl From<Square> for Bitboard {
    fn from(value: Square) -> Self {
        Self(1 << value.0)
    }
}

macro_rules! define_operator {
    ($optrait:ty, $opfname:ident, $rhstype:ty, $optoken:tt) => {
        impl $optrait for Bitboard {
            type Output = Self;

            #[inline]
            fn $opfname(self, rhs: Self) -> Self::Output {
                Self(self.0 $optoken rhs.0)
            }
        }
    };
    ($optrait:ty, $opfname:ident, $optoken:tt) => {
        impl $optrait for Bitboard {
            type Output = Self;

            #[inline]
            fn $opfname(self) -> Self::Output {
                Self($optoken self.0)
            }
        }
    }
}

define_operator!(ops::BitAnd, bitand, Self, &);
define_operator!(ops::BitOr, bitor, Self, |);
define_operator!(ops::BitXor, bitxor, Self, ^);
define_operator!(ops::Shl, shl, usize, <<);
define_operator!(ops::Shr, shr, usize, >>);
define_operator!(ops::Not, not, !);

const SYMBOL_WHITE: char = '-';
const SYMBOL_EMPTY: char = '*';
const SYMBOL_OCCUPIED: char = 'X';

impl fmt::Display for Bitboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..Self::HEIGHT {
            for col in 0..Self::WIDTH {
                let offset = (Self::HEIGHT - row - 1) * Self::WIDTH + col;
                let square = Square(offset as Offset);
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
    square: Square,
}

impl Iterator for BitboardIter {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        while self.square.is_valid() && !self.bitboard.is_occupied(self.square) {
            self.square = self.square.next_square()
        }
        if self.square.is_valid() {
            let square = self.square;
            self.square = self.square.next_square();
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
