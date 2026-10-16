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
