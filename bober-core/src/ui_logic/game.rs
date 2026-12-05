use std::{collections::HashSet, fmt};

use rapidhash::RapidHashMap;

use crate::{
    game_state::{
        bitboard::{Bitboard, BitboardMask},
        player_color::PlayerColor,
        position::Position,
        square::Square,
    },
    ui_logic::piece::{Piece, PieceKind},
};

const EIGHTY_PLIES_RULE_THRESHOLD: usize = 80;
const THREEFOLD_REPETITION_THRESHOLD: usize = 3;
const MAX_PIECE_COUNT: BitboardMask = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameStatus {
    Running,
    Draw,
    WonBy { color: PlayerColor },
}

impl GameStatus {
    #[inline]
    pub const fn is_running(self) -> bool {
        matches!(self, Self::Running)
    }
}

impl fmt::Display for GameStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Running => f.write_str("running"),
            Self::Draw => f.write_str("draw"),
            Self::WonBy { color } => write!(f, "won by {}", color),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    InvalidGameData,
    InvalidMove,
    GameAlreadyFinished,
}

#[derive(Debug, Clone)]
pub struct Game {
    last_jump: Option<Square>,
    position: Position,
    threefold_repetition_counter: RapidHashMap<Position, usize>,
    eighty_plies_rule_counter: usize,
}

impl Default for Game {
    fn default() -> Self {
        Self::unchecked_new(Position::default())
    }
}

impl Game {
    pub fn unchecked_new(position: Position) -> Self {
        Self {
            last_jump: None,
            position,
            threefold_repetition_counter: {
                let mut counter = RapidHashMap::default();
                counter.insert(position, 1);
                counter
            },
            eighty_plies_rule_counter: 0,
        }
    }

    pub fn new<P: IntoIterator<Item = Piece>>(
        turn: PlayerColor,
        pieces: P,
    ) -> Result<Self, GameError> {
        let mut dark = Bitboard::default();
        let mut light = Bitboard::default();
        let mut kings = Bitboard::default();
        for piece in pieces {
            if !piece.square.is_valid() {
                return Err(GameError::InvalidGameData);
            }
            if piece.color.is_dark() {
                dark = dark.with(piece.square, true);
            } else {
                light = light.with(piece.square, true);
            }
            if piece.kind.is_king() {
                kings = kings.with(piece.square, true);
            }
        }
        if (dark.occupied_count() > MAX_PIECE_COUNT) || (light.occupied_count() > MAX_PIECE_COUNT) {
            return Err(GameError::InvalidGameData);
        }
        if (kings & (dark | light) != kings) || (dark & light).not_empty() {
            return Err(GameError::InvalidGameData);
        }
        let position = Position {
            turn,
            dark,
            light,
            kings,
        };
        Ok(Self::unchecked_new(position))
    }

    #[inline]
    pub fn position(&self) -> Position {
        self.position
    }

    pub fn is_draw(&self) -> bool {
        (self.eighty_plies_rule_counter >= EIGHTY_PLIES_RULE_THRESHOLD)
            || self
                .threefold_repetition_counter
                .values()
                .any(|&count| count >= THREEFOLD_REPETITION_THRESHOLD)
    }

    pub fn status(&self) -> GameStatus {
        if self.is_draw() {
            GameStatus::Draw
        } else if self.position().is_lost() {
            let winner = self.position().turn.opposite();
            GameStatus::WonBy { color: winner }
        } else {
            GameStatus::Running
        }
    }

    pub fn pieces(&self) -> impl Iterator<Item = Piece> {
        let position = self.position();
        (position.dark | position.light)
            .into_iter()
            .map(move |square| Piece {
                kind: if position.kings.is_occupied(square) {
                    PieceKind::King
                } else {
                    PieceKind::Man
                },
                color: if position.dark.is_occupied(square) {
                    PlayerColor::Dark
                } else {
                    PlayerColor::Light
                },
                square,
            })
    }

    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        if !square.is_valid() {
            return None;
        }
        let position = self.position();
        if !(position.dark | position.light).is_occupied(square) {
            return None;
        }
        let kind = if position.kings.is_occupied(square) {
            PieceKind::King
        } else {
            PieceKind::Man
        };
        let color = if position.dark.is_occupied(square) {
            PlayerColor::Dark
        } else {
            PlayerColor::Light
        };
        Some(Piece {
            kind,
            color,
            square,
        })
    }

    pub fn move_piece(&mut self, from: Square, to: Square) -> Result<(), GameError> {
        if !self.status().is_running() {
            return Err(GameError::GameAlreadyFinished);
        }
        if !from.is_valid() || !to.is_valid() || !self.can_move_at(from) {
            return Err(GameError::InvalidMove);
        }
        if let Some(last_jump) = self.last_jump
            && from != last_jump
        {
            return Err(GameError::InvalidMove);
        }
        let maybe_related_move =
            self.position
                .collect_moves_at(from)
                .into_iter()
                .find(|game_move| {
                    (game_move.start == from) && (game_move.history.first().unwrap() == to)
                });
        if let Some(related_move) = maybe_related_move {
            let is_king = self.position.kings.is_occupied(from);
            let initial_pieces_count = (self.position.dark | self.position.light).occupied_count();
            let initial_kings_count = self.position.kings.occupied_count();
            self.position = self.position.move_piece(from, to);
            if related_move.history.len() > 1 {
                self.last_jump = Some(to);
            } else {
                self.last_jump = None;
                self.position = self.position.flip_turn();
                let count = self
                    .threefold_repetition_counter
                    .entry(self.position)
                    .or_insert(0);
                *count += 1;
                let current_pieces_count =
                    (self.position.dark | self.position.light).occupied_count();
                let current_kings_count = self.position.kings.occupied_count();
                if is_king
                    && initial_pieces_count == current_pieces_count
                    && initial_kings_count == current_kings_count
                {
                    self.eighty_plies_rule_counter += 1;
                } else {
                    self.eighty_plies_rule_counter = 0;
                }
            }
            Ok(())
        } else {
            Err(GameError::InvalidMove)
        }
    }

    pub fn moves_at(&self, at: Square) -> HashSet<Square> {
        if !self.status().is_running() {
            return HashSet::default();
        }
        if !at.is_valid() || !self.can_move_at(at) {
            return HashSet::default();
        }
        if let Some(last_jump) = self.last_jump
            && at != last_jump
        {
            return HashSet::default();
        }
        let potential_moves = self.position.collect_moves_at(at);
        potential_moves
            .into_iter()
            .map(|game_move| game_move.history.first().unwrap())
            .collect()
    }

    pub fn can_move_at(&self, at: Square) -> bool {
        if !self.status().is_running() {
            return false;
        }
        if !at.is_valid() {
            return false;
        }
        if self.position.turn.is_dark() {
            self.position.dark.is_occupied(at)
        } else {
            self.position.light.is_occupied(at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn man(color: PlayerColor, square: i8) -> Piece {
        Piece {
            kind: PieceKind::Man,
            color,
            square: Square(square),
        }
    }

    fn king(color: PlayerColor, square: i8) -> Piece {
        Piece {
            kind: PieceKind::King,
            color,
            square: Square(square),
        }
    }

    fn king_oscillation_move(game: &mut Game) -> Result<(), GameError> {
        if game.position().turn.is_dark() {
            let at4 = game.position().kings.is_occupied(Square(4));
            game.move_piece(
                if at4 { Square(4) } else { Square(0) },
                if at4 { Square(0) } else { Square(4) },
            )
        } else {
            let at22 = game.position().kings.is_occupied(Square(22));
            game.move_piece(
                if at22 { Square(22) } else { Square(27) },
                if at22 { Square(27) } else { Square(22) },
            )
        }
    }

    #[test]
    fn test_new_rejects_overlapping_pieces() {
        let game = Game::new(
            PlayerColor::Dark,
            [man(PlayerColor::Dark, 5), man(PlayerColor::Light, 5)],
        );
        assert_eq!(game.err(), Some(GameError::InvalidGameData));
    }

    #[test]
    fn test_new_rejects_invalid_square() {
        let game = Game::new(PlayerColor::Dark, [man(PlayerColor::Dark, -1)]);
        assert_eq!(game.err(), Some(GameError::InvalidGameData));
    }

    #[test]
    fn test_new_rejects_too_many_pieces() {
        let pieces: Vec<Piece> = (0..13i8).map(|s| man(PlayerColor::Dark, s)).collect();
        let game = Game::new(PlayerColor::Dark, pieces);
        assert_eq!(game.err(), Some(GameError::InvalidGameData));
    }

    #[test]
    fn test_new_empty_board_is_immediate_loss() {
        let game = Game::new(PlayerColor::Dark, []).unwrap();
        assert_eq!(
            game.status(),
            GameStatus::WonBy {
                color: PlayerColor::Light
            }
        );
    }

    #[test]
    fn test_pieces_and_piece_at_default_game() {
        let game = Game::default();
        assert_eq!(game.pieces().count(), 24);
        assert_eq!(game.piece_at(Square(0)), Some(man(PlayerColor::Dark, 0)));
        assert_eq!(game.piece_at(Square(31)), Some(man(PlayerColor::Light, 31)));
        assert_eq!(game.piece_at(Square(15)), None);
        assert_eq!(game.piece_at(Square(32)), None);
    }

    #[test]
    fn test_piece_at_reports_kings() {
        let game = Game::new(
            PlayerColor::Dark,
            [king(PlayerColor::Dark, 0), king(PlayerColor::Light, 27)],
        )
        .unwrap();
        assert_eq!(game.pieces().count(), 2);
        assert_eq!(
            game.piece_at(Square(0)).map(|piece| piece.kind),
            Some(PieceKind::King)
        );
        assert_eq!(
            game.piece_at(Square(27)).map(|piece| piece.kind),
            Some(PieceKind::King)
        );
    }

    #[test]
    fn test_quiet_move_flips_turn_and_updates_board() {
        let mut game = Game::default();
        assert_eq!(game.moves_at(Square(8)), HashSet::from([Square(12)]));
        game.move_piece(Square(8), Square(12)).unwrap();
        assert_eq!(game.position().turn, PlayerColor::Light);
        assert_eq!(game.piece_at(Square(12)), Some(man(PlayerColor::Dark, 12)));
        assert_eq!(game.piece_at(Square(8)), None);
    }

    #[test]
    fn test_moves_at_rejects_opponent_pieces() {
        let mut game = Game::default();
        assert!(game.moves_at(Square(20)).is_empty());
        assert!(!game.can_move_at(Square(20)));
        assert_eq!(
            game.move_piece(Square(20), Square(16)),
            Err(GameError::InvalidMove)
        );
    }

    #[test]
    fn test_multi_jump_continuation_and_piece_lock() {
        let mut game = Game::new(
            PlayerColor::Dark,
            [
                man(PlayerColor::Dark, 8),
                man(PlayerColor::Dark, 0),
                man(PlayerColor::Light, 12),
                man(PlayerColor::Light, 20),
            ],
        )
        .unwrap();
        assert_eq!(game.moves_at(Square(8)), HashSet::from([Square(17)]));
        game.move_piece(Square(8), Square(17)).unwrap();
        assert_eq!(game.position().turn, PlayerColor::Dark);
        assert!(game.moves_at(Square(0)).is_empty());
        assert_eq!(
            game.move_piece(Square(0), Square(4)),
            Err(GameError::InvalidMove)
        );
        assert_eq!(game.moves_at(Square(17)), HashSet::from([Square(24)]));
        game.move_piece(Square(17), Square(24)).unwrap();
        assert_eq!(game.position().turn, PlayerColor::Light);
        assert_eq!(game.position().light.0.count_ones(), 0);
        assert_eq!(
            game.status(),
            GameStatus::WonBy {
                color: PlayerColor::Dark
            }
        );
    }

    #[test]
    fn test_threefold_repetition_draws_at_eighth_ply() {
        let mut game = Game::new(
            PlayerColor::Dark,
            [king(PlayerColor::Dark, 0), king(PlayerColor::Light, 27)],
        )
        .unwrap();
        let mut plies = 0;
        while game.status().is_running() {
            king_oscillation_move(&mut game).unwrap();
            plies += 1;
            assert!(plies < 40, "draw never fired");
        }
        assert_eq!(plies, 8);
        assert_eq!(game.status(), GameStatus::Draw);
    }

    #[test]
    fn test_moves_after_finished_game_are_rejected() {
        let mut game = Game::new(
            PlayerColor::Dark,
            [king(PlayerColor::Dark, 0), king(PlayerColor::Light, 27)],
        )
        .unwrap();
        while game.status().is_running() {
            king_oscillation_move(&mut game).unwrap();
        }
        let own_king = game
            .position()
            .kings
            .into_iter()
            .find(|&square| {
                if game.position().turn.is_dark() {
                    game.position().dark.is_occupied(square)
                } else {
                    game.position().light.is_occupied(square)
                }
            })
            .unwrap();
        assert!(!game.can_move_at(own_king));
        assert!(game.moves_at(own_king).is_empty());
        assert!(king_oscillation_move(&mut game).is_err());
    }

    #[test]
    fn test_man_advances_prevent_eighty_plies_draw() {
        let mut game = Game::new(
            PlayerColor::Dark,
            [
                king(PlayerColor::Dark, 2),
                man(PlayerColor::Dark, 0),
                man(PlayerColor::Dark, 1),
                man(PlayerColor::Dark, 4),
                man(PlayerColor::Dark, 5),
                man(PlayerColor::Dark, 8),
                man(PlayerColor::Dark, 9),
                king(PlayerColor::Light, 27),
            ],
        )
        .unwrap();
        let mut plies = 0;
        let mut dark_man_turn = true;
        while plies < 80 {
            assert!(game.status().is_running(), "false draw at ply {plies}");
            let moved = if game.position().turn.is_dark() {
                if dark_man_turn {
                    let mut done = false;
                    for offset in (0..32i8).rev() {
                        let square = Square(offset);
                        if !game.position().dark.is_occupied(square)
                            || game.position().kings.is_occupied(square)
                        {
                            continue;
                        }
                        let destinations: Vec<i8> =
                            game.moves_at(square).iter().map(|sq| sq.0).collect();
                        if let Some(&to) = destinations
                            .iter()
                            .find(|t| (1i8..=6).contains(&(*t / 4)) && matches!(*t % 4, 0 | 1))
                        {
                            if game.move_piece(square, Square(to)).is_ok() {
                                done = true;
                                break;
                            }
                        }
                    }
                    dark_man_turn = false;
                    done
                } else {
                    let at6 = game.position().kings.is_occupied(Square(6));
                    let result = game.move_piece(
                        if at6 { Square(6) } else { Square(2) },
                        if at6 { Square(2) } else { Square(6) },
                    );
                    dark_man_turn = true;
                    result.is_ok()
                }
            } else {
                let at31 = game.position().kings.is_occupied(Square(31));
                game.move_piece(
                    if at31 { Square(31) } else { Square(27) },
                    if at31 { Square(27) } else { Square(31) },
                )
                .is_ok()
            };
            assert!(moved, "march stuck at ply {plies}");
            plies += 1;
        }
        assert!(game.status().is_running());
    }
}
