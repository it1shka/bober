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

macro_rules! assert_validity {
    ($square:expr) => {
        debug_assert!($square.is_valid(), "square is invalid");
    };
}

macro_rules! define_jump {
    ($jname:ident, $fname: ident) => {
        pub const fn $jname(self) -> Option<Self> {
            assert_validity!(self);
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
    pub const FIRST: Self = Self(0);
    pub const LAST: Self = Self(31);

    #[inline]
    pub const fn is_valid(self) -> bool {
        self.0 >= 0 && self.0 <= Self::LAST.0
    }

    #[inline]
    pub const fn row(self) -> SquareOffset {
        assert_validity!(self);
        self.0 / (Bitboard::WIDTH as SquareOffset)
    }

    #[inline]
    pub const fn col(self) -> SquareOffset {
        assert_validity!(self);
        self.0 % (Bitboard::WIDTH as SquareOffset)
    }

    #[inline]
    pub const fn is_even_row(self) -> bool {
        assert_validity!(self);
        self.row() % 2 == 0
    }

    pub const fn between(self, another: Self) -> Option<Self> {
        assert_validity!(self);
        assert_validity!(another);
        if let Some(top_left_jump) = self.top_left_jump()
            && another.0 == top_left_jump.0
        {
            self.top_left()
        } else if let Some(top_right_jump) = self.top_right_jump()
            && another.0 == top_right_jump.0
        {
            self.top_right()
        } else if let Some(bottom_left_jump) = self.bottom_left_jump()
            && another.0 == bottom_left_jump.0
        {
            self.bottom_left()
        } else if let Some(bottom_right_jump) = self.bottom_right_jump()
            && another.0 == bottom_right_jump.0
        {
            self.bottom_right()
        } else {
            None
        }
    }

    pub const fn top_left(self) -> Option<Self> {
        assert_validity!(self);
        let square = Square(self.0 + if self.is_even_row() { 3 } else { 4 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(top_left_jump, top_left);

    pub const fn top_right(self) -> Option<Self> {
        assert_validity!(self);
        let square = Square(self.0 + if self.is_even_row() { 4 } else { 5 });
        if square.is_valid() && square.row() == self.row() + 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(top_right_jump, top_right);

    pub const fn bottom_left(self) -> Option<Self> {
        assert_validity!(self);
        let square = Square(self.0 - if self.is_even_row() { 5 } else { 4 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(bottom_left_jump, bottom_left);

    pub const fn bottom_right(self) -> Option<Self> {
        assert_validity!(self);
        let square = Square(self.0 - if self.is_even_row() { 4 } else { 3 });
        if square.is_valid() && square.row() == self.row() - 1 {
            Some(square)
        } else {
            None
        }
    }

    define_jump!(bottom_right_jump, bottom_right);
}

pub trait OptionSquareExtension {
    fn bitboard(self) -> Bitboard;
}

impl OptionSquareExtension for Option<Square> {
    fn bitboard(self) -> Bitboard {
        if let Some(square) = self {
            square.into()
        } else {
            Bitboard::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid() {
        for square_offset in Square::FIRST.0..=Square::LAST.0 {
            assert!(Square(square_offset).is_valid());
        }
        assert!(Square::default().is_valid());
        assert!(!Square(-1).is_valid());
        assert!(!Square(Square::LAST.0 + 1).is_valid());
    }

    #[test]
    fn test_row() {
        let test_cases = [
            (Square(0), 0),
            (Square(3), 0),
            (Square(7), 1),
            (Square(10), 2),
            (Square(12), 3),
            (Square(13), 3),
            (Square(15), 3),
            (Square(16), 4),
        ];
        for (square, expected_row) in test_cases {
            assert_eq!(square.row(), expected_row);
        }
    }

    #[test]
    fn test_col() {
        let test_cases = [
            (Square(0), 0),
            (Square(3), 3),
            (Square(7), 3),
            (Square(10), 2),
            (Square(12), 0),
            (Square(13), 1),
            (Square(15), 3),
            (Square(16), 0),
        ];
        for (square, expected_row) in test_cases {
            assert_eq!(square.col(), expected_row);
        }
    }

    #[test]
    fn test_is_even_row() {
        let test_cases = [
            (Square(19), true),
            (Square(20), false),
            (Square(21), false),
            (Square(23), false),
            (Square(24), true),
            (Square(27), true),
            (Square(28), false),
        ];
        for (square, expected_result) in test_cases {
            assert_eq!(square.is_even_row(), expected_result);
        }
    }

    #[test]
    fn test_between() {
        let test_cases = [(0, 9, 4), (1, 8, 4), (3, 10, 6)];
        for (offset_from, offset_to, expected_offset_between) in test_cases {
            let from = Square(offset_from);
            let to = Square(offset_to);
            let expected_between = Square(expected_offset_between);
            assert_eq!(from.between(to), Some(expected_between));
            assert_eq!(to.between(from), Some(expected_between));
        }
    }
}
