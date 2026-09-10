use std::{fmt, ops};

use crate::game_state::constants::{BOARD_HEIGHT, BOARD_WIDTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Bitboard(pub u32);

impl Bitboard {
    pub const INIT_DARK: Self = Self(0b0000_0000_0000_0000_0000_1111_1111_1111);
    pub const INIT_LIGHT: Self = Self(0b1111_1111_1111_0000_0000_0000_0000_0000);
    pub const EMPTY: Self = Self(0b0000_0000_0000_0000_0000_0000_0000_0000);

    #[inline]
    pub const fn is_occupied(&self, offset: usize) -> bool {
        self.0 & (1 << offset) != 0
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
        for row in 0..BOARD_HEIGHT {
            for col in 0..BOARD_WIDTH {
                let offset = (BOARD_HEIGHT - row - 1) * BOARD_WIDTH + col;
                let symbol = if self.is_occupied(offset) {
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
