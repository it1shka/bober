use std::fmt;

use crate::game_state::bitboard::Bitboard;

pub type Offset = i8;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Square(pub Offset);

macro_rules! define_jump {
    ($jname:ident, $fname: ident) => {
        pub fn $jname(self) -> Option<Self> {
            self.$fname().map(|s| s.$fname()).flatten()
        }
    };
}

impl Square {
    #[inline]
    pub const fn is_valid(self) -> bool {
        self.0 >= 0 && self.0 < Bitboard::SQUARES as Offset
    }

    #[inline]
    pub const fn row(self) -> Offset {
        self.0 / Bitboard::WIDTH as Offset
    }

    #[inline]
    pub const fn col(self) -> Offset {
        self.0 % Bitboard::WIDTH as Offset
    }

    #[inline]
    pub const fn is_even_row(self) -> bool {
        self.row() % 2 == 0
    }

    #[inline]
    pub const fn next_square(self) -> Self {
        Self(self.0 + 1)
    }

    #[inline]
    pub const fn prev_square(self) -> Self {
        Self(self.0 - 1)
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

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
