use derive_more::{
    Add, AddAssign, Display, Div, DivAssign, From, FromStr, Mul, MulAssign, Rem, RemAssign, Sub,
    SubAssign,
};

use crate::game_state::bitboard::Bitboard;

pub type SquareOffset = i8;

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    // derive_more traits:
    Display,
    From,
    FromStr,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
)]
#[repr(transparent)]
pub struct Square(pub SquareOffset);

macro_rules! define_jump {
    ($jname:ident, $fname: ident) => {
        pub const fn $jname(self) -> Option<Self> {
            let maybe_adjacent = self.$fname();
            if let Some(adjacent) = maybe_adjacent {
                adjacent.$fname()
            } else {
                None
            }
        }
    };
}

impl Square {
    #[inline]
    pub const fn is_valid(self) -> bool {
        self.0 >= 0 && self.0 < (Bitboard::SQUARES as SquareOffset)
    }

    #[inline]
    pub const fn row(self) -> SquareOffset {
        self.0 / (Bitboard::WIDTH as SquareOffset)
    }

    #[inline]
    pub const fn col(self) -> SquareOffset {
        self.0 % (Bitboard::WIDTH as SquareOffset)
    }

    #[inline]
    pub const fn is_even_row(self) -> bool {
        self.row() % 2 == 0
    }

    pub const fn top_left(self) -> Option<Self> {
        let square = Square(self.0 + if self.is_even_row() { 3 } else { 4 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(top_left_jump, top_left);

    pub const fn top_right(self) -> Option<Self> {
        let square = Square(self.0 + if self.is_even_row() { 4 } else { 5 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(top_right_jump, top_right);

    pub const fn bottom_left(self) -> Option<Self> {
        let square = Square(self.0 - if self.is_even_row() { 5 } else { 4 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(bottom_left_jump, bottom_left);

    pub const fn bottom_right(self) -> Option<Self> {
        let square = Square(self.0 - if self.is_even_row() { 4 } else { 3 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(bottom_right_jump, bottom_right);
}
