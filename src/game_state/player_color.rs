use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    DARK,
    LIGHT,
}

impl PlayerColor {
    #[inline]
    pub const fn opposite(self) -> Self {
        match self {
            Self::DARK => Self::LIGHT,
            _ => Self::DARK,
        }
    }

    #[inline]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::DARK)
    }

    #[inline]
    pub const fn is_light(self) -> bool {
        matches!(self, Self::LIGHT)
    }
}

impl fmt::Display for PlayerColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::DARK => "dark",
                _ => "light",
            }
        )?;
        Ok(())
    }
}
