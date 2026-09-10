use crate::game_state::bitboard::Bitboard;

pub type Offset = i8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Square(pub Offset);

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

    pub const fn top_left(self) -> Option<Self> {
        let square = Square(self.0 + if self.is_even_row() { 3 } else { 4 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    pub const fn top_right(self) -> Option<Self> {
        let square = Square(self.0 + if self.is_even_row() { 4 } else { 5 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    pub const fn bottom_left(self) -> Option<Self> {
        let square = Square(self.0 - if self.is_even_row() { 5 } else { 4 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }

    pub const fn bottom_right(self) -> Option<Self> {
        let square = Square(self.0 - if self.is_even_row() { 4 } else { 3 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }
}
