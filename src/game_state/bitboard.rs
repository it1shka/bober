pub type Bitboard = u32;

pub const fn is_occupied(bitboard: Bitboard, offset: usize) -> bool {
    bitboard & (1 << offset) != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::constants::{
        BITBOARD_EMPTY, BITBOARD_INIT_DARK, BITBOARD_INIT_LIGHT, SQUARE_COUNT,
    };

    struct IsOccupiedTestCase {
        bitboard: Bitboard,
        are_occupied: Vec<usize>,
    }

    #[test]
    fn test_is_occupied() {
        let test_cases = vec![
            IsOccupiedTestCase {
                bitboard: BITBOARD_INIT_DARK,
                are_occupied: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            },
            IsOccupiedTestCase {
                bitboard: BITBOARD_INIT_LIGHT,
                are_occupied: vec![20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],
            },
            IsOccupiedTestCase {
                bitboard: BITBOARD_EMPTY,
                are_occupied: vec![],
            },
        ];
        for test_case in test_cases.iter() {
            for offset in 0..SQUARE_COUNT {
                let result = is_occupied(test_case.bitboard, offset);
                let expected = test_case.are_occupied.contains(&offset);
                assert_eq!(result, expected);
            }
        }
    }
}
