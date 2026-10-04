use crate::game_state::square::{Square, SquareOffset};

type Bits = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackedPathError {
    Full,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct PackedPath(Bits);

impl PackedPath {
    pub const CAPACITY: usize = 12;
    const LENGTH_SIZE: usize = 4;
    const ITEM_SIZE: usize = 5;
    const LENGTH_MASK: Bits = (1 << Self::LENGTH_SIZE) - 1;
    const ITEM_MASK: Bits = (1 << Self::ITEM_SIZE) - 1;

    #[inline]
    pub const fn len(self) -> usize {
        (self.0 & Self::LENGTH_MASK) as usize
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub const fn first(self) -> Option<Square> {
        self.safe_at(0)
    }

    pub const fn last(self) -> Option<Square> {
        if self.is_empty() {
            None
        } else {
            Some(self.at(self.len() - 1))
        }
    }

    #[inline]
    pub const fn at(self, index: usize) -> Square {
        debug_assert!(index < self.len(), "index is out of bounds");
        let value = (self.0 >> (index * Self::ITEM_SIZE + Self::LENGTH_SIZE)) & Self::ITEM_MASK;
        Square(value as SquareOffset)
    }

    pub const fn safe_at(self, index: usize) -> Option<Square> {
        if index < self.len() {
            Some(self.at(index))
        } else {
            None
        }
    }

    pub const fn push(self, square: Square) -> Self {
        debug_assert!(
            self.len() < Self::CAPACITY,
            "packed path is at its max capacity"
        );
        let prev_len = self.len();
        let mut next_bits = self.0;
        next_bits |= (square.0 as Bits) << (prev_len * Self::ITEM_SIZE + Self::LENGTH_SIZE);
        next_bits &= !Self::LENGTH_MASK;
        next_bits |= (prev_len + 1) as Bits;
        Self(next_bits)
    }

    pub const fn safe_push(self, square: Square) -> Result<Self, PackedPathError> {
        if self.len() < Self::CAPACITY {
            Ok(self.push(square))
        } else {
            Err(PackedPathError::Full)
        }
    }

    pub const fn unshift(self, square: Square) -> Self {
        debug_assert!(
            self.len() < Self::CAPACITY,
            "packed path is at its max capacity"
        );
        let prev_len = self.len();
        let mut next_bits = self.0;
        next_bits &= !Self::LENGTH_MASK;
        next_bits = next_bits << Self::ITEM_SIZE;
        next_bits |= (square.0 as Bits) << Self::LENGTH_SIZE;
        next_bits |= (prev_len + 1) as Bits;
        Self(next_bits)
    }

    pub const fn safe_unshift(self, square: Square) -> Result<Self, PackedPathError> {
        if self.len() < Self::CAPACITY {
            Ok(self.unshift(square))
        } else {
            Err(PackedPathError::Full)
        }
    }

    #[inline]
    pub const fn iter(self) -> PackedPathIter {
        PackedPathIter {
            path: self,
            index: 0,
        }
    }
}

pub struct PackedPathIter {
    path: PackedPath,
    index: usize,
}

impl Iterator for PackedPathIter {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.path.len() {
            let value = self.path.at(self.index);
            self.index += 1;
            Some(value)
        } else {
            None
        }
    }
}

impl IntoIterator for PackedPath {
    type Item = Square;
    type IntoIter = PackedPathIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl FromIterator<Square> for PackedPath {
    fn from_iter<T: IntoIterator<Item = Square>>(iter: T) -> Self {
        iter.into_iter()
            .fold(PackedPath::default(), |path, square| path.push(square))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOCK_PACKED_PATH: PackedPath = PackedPath(0b00100_00011_00010_00001_0100);

    #[test]
    fn test_edge_cases() {
        let zero_square = Square(0);
        let max_square = Square(31);
        let mut only_zeros = PackedPath::default();
        let mut only_max = PackedPath::default();
        for _ in 0..PackedPath::CAPACITY {
            only_zeros = only_zeros.push(zero_square);
            only_max = only_max.push(max_square);
        }
        assert_eq!(only_zeros.len(), PackedPath::CAPACITY);
        assert_eq!(only_max.len(), PackedPath::CAPACITY);
        for i in 0..PackedPath::CAPACITY {
            assert_eq!(only_zeros.at(i), zero_square);
            assert_eq!(only_max.at(i), max_square);
        }
    }

    #[test]
    fn test_into_iter() {
        let path = MOCK_PACKED_PATH.into_iter().collect::<Vec<_>>();
        assert_eq!(path, [Square(1), Square(2), Square(3), Square(4)]);
    }

    #[test]
    fn test_from_iter() {
        let path = vec![Square(1), Square(2), Square(3), Square(4)];
        let packed_path = PackedPath::from_iter(path);
        assert_eq!(packed_path, MOCK_PACKED_PATH);
    }

    #[test]
    fn test_len() {
        assert_eq!(MOCK_PACKED_PATH.len(), 4);
        assert_eq!(PackedPath::default().len(), 0);
    }

    #[test]
    fn test_is_empty() {
        assert!(!MOCK_PACKED_PATH.is_empty());
        assert!(PackedPath::default().is_empty());
    }

    #[test]
    fn test_first() {
        assert_eq!(MOCK_PACKED_PATH.first(), Some(Square(1)));
        assert_eq!(PackedPath::default().first(), None);
    }

    #[test]
    fn test_last() {
        assert_eq!(MOCK_PACKED_PATH.last(), Some(Square(4)));
        assert_eq!(PackedPath::default().last(), None);
    }

    #[test]
    fn test_at() {
        assert_eq!(MOCK_PACKED_PATH.at(0), Square(1));
        assert_eq!(MOCK_PACKED_PATH.at(1), Square(2));
        assert_eq!(MOCK_PACKED_PATH.at(2), Square(3));
        assert_eq!(MOCK_PACKED_PATH.at(3), Square(4));
    }

    #[test]
    fn test_safe_at() {
        assert_eq!(MOCK_PACKED_PATH.safe_at(3), Some(Square(4)));
        assert_eq!(MOCK_PACKED_PATH.safe_at(4), None);
        assert_eq!(PackedPath::default().safe_at(0), None);
    }

    #[test]
    fn test_push() {
        let packed_path = MOCK_PACKED_PATH.push(Square(5));
        assert_eq!(packed_path.at(4), Square(5));
        assert_eq!(packed_path.len(), 5);
    }

    #[test]
    fn test_safe_push() {
        let mut packed_path = MOCK_PACKED_PATH;
        for i in 5..13 {
            let square = Square(i as SquareOffset);
            packed_path = packed_path.safe_push(square).unwrap();
            assert_eq!(packed_path.at(i - 1), square);
        }
        assert_eq!(
            packed_path.safe_push(Square(31)),
            Err(PackedPathError::Full)
        );
    }

    #[test]
    fn test_unshift() {
        let packed_path = MOCK_PACKED_PATH.unshift(Square(5)).unshift(Square(6));
        assert_eq!(packed_path.at(0), Square(6));
        assert_eq!(packed_path.at(1), Square(5));
        assert_eq!(packed_path.at(2), Square(1));
        assert_eq!(packed_path.len(), 6);
    }

    #[test]
    fn test_safe_unshift() {
        let mut packed_path = MOCK_PACKED_PATH;
        for i in 5..13 {
            let square = Square(i as SquareOffset);
            packed_path = packed_path.safe_unshift(square).unwrap();
            assert_eq!(packed_path.at(0), square);
        }
        assert_eq!(
            packed_path.safe_unshift(Square(31)),
            Err(PackedPathError::Full)
        );
    }
}
