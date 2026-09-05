use crate::game_state::constants::PLAYER_DARK;

pub type PlayerColor = bool;

pub const fn color_to_string(color: PlayerColor) -> &'static str {
    if color == PLAYER_DARK {
        "dark"
    } else {
        "light"
    }
}

#[cfg(test)]
mod tests {
    use crate::game_state::constants::PLAYER_LIGHT;

    use super::*;

    struct ColorToStringTestCase {
        color: PlayerColor,
        expected: &'static str,
    }

    #[test]
    fn test_color_to_string() {
        let test_cases = vec![
            ColorToStringTestCase {
                color: PLAYER_DARK,
                expected: "dark",
            },
            ColorToStringTestCase {
                color: PLAYER_LIGHT,
                expected: "light",
            },
        ];
        for test_case in test_cases.iter() {
            let result = color_to_string(test_case.color);
            assert_eq!(result, test_case.expected);
        }
    }
}
