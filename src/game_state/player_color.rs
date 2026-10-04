use std::fmt;

use crate::game_state::bitboard::Bitboard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    Dark,
    Light,
}

impl PlayerColor {
    #[inline]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            _ => Self::Dark,
        }
    }

    #[inline]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    #[inline]
    pub const fn is_light(self) -> bool {
        matches!(self, Self::Light)
    }

    #[inline]
    pub const fn last_rank(self) -> Bitboard {
        match self {
            Self::Dark => Bitboard::DARK_LAST_RANK,
            Self::Light => Bitboard::LIGHT_LAST_RANK,
        }
    }
}

impl fmt::Display for PlayerColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Dark => "dark",
            _ => "light",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opposite() {
        assert_eq!(PlayerColor::Dark.opposite(), PlayerColor::Light);
        assert_eq!(PlayerColor::Light.opposite(), PlayerColor::Dark);
        for color in [PlayerColor::Dark, PlayerColor::Light] {
            assert_eq!(color, color.opposite().opposite());
        }
    }

    #[test]
    fn test_is_dark() {
        assert!(PlayerColor::Dark.is_dark());
        assert!(!PlayerColor::Light.is_dark());
    }

    #[test]
    fn test_is_light() {
        assert!(PlayerColor::Light.is_light());
        assert!(!PlayerColor::Dark.is_light());
    }

    #[test]
    fn test_last_rank() {
        assert_eq!(PlayerColor::Dark.last_rank(), Bitboard::DARK_LAST_RANK);
        assert_eq!(PlayerColor::Light.last_rank(), Bitboard::LIGHT_LAST_RANK);
    }

    #[test]
    fn test_display() {
        assert_eq!(PlayerColor::Dark.to_string(), "dark");
        assert_eq!(PlayerColor::Light.to_string(), "light");
    }
}
