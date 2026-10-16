use std::fmt;

use crate::game_state::{player_color::PlayerColor, square::Square};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Man,
    King,
}

impl PieceKind {
    #[inline]
    pub const fn is_man(self) -> bool {
        matches!(self, Self::Man)
    }

    #[inline]
    pub const fn is_king(self) -> bool {
        matches!(self, Self::King)
    }
}

impl fmt::Display for PieceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Man => "man",
            Self::King => "king",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: PieceKind,
    pub color: PlayerColor,
    pub square: Square,
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} on square {}", self.color, self.kind, self.square)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_piece_kind_is_man() {
        assert!(!PieceKind::King.is_man());
        assert!(PieceKind::Man.is_man());
    }

    #[test]
    fn test_piece_kind_is_king() {
        assert!(PieceKind::King.is_king());
        assert!(!PieceKind::Man.is_king());
    }

    #[test]
    fn test_piece_kind_display() {
        assert_eq!(PieceKind::King.to_string(), "king");
        assert_eq!(PieceKind::Man.to_string(), "man");
    }

    #[test]
    fn test_piece_display() {
        let piece_a = Piece {
            kind: PieceKind::King,
            color: PlayerColor::Dark,
            square: Square(3),
        };
        assert_eq!(piece_a.to_string(), "dark king on square 3");
        let piece_b = Piece {
            kind: PieceKind::Man,
            color: PlayerColor::Light,
            square: Square(16),
        };
        assert_eq!(piece_b.to_string(), "light man on square 16");
    }
}
