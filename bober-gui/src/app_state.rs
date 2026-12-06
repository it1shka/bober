use std::{collections::VecDeque, iter::once, time::Duration};

use bober_core::{
    game_state::{game_move::GameMove, player_color::PlayerColor, square::Square},
    ui_logic::{
        engine::{DEFAULT_DEPTH, Engine, MAX_DEPTH},
        game::{Game, GameStatus},
    },
};
use iced::Task;

const MIN_DEPTH: u8 = 1;
const JUMP_DELAY: Duration = Duration::from_millis(300);

#[derive(Debug, Clone)]
pub enum AppMessage {
    ChangeDepth { new_raw_depth: String },
    SubmitDepth,
    ChangeUserColor { new_user_color: PlayerColor },
    ResetPosition,
    SquarePressed { square: Option<Square> },
    EngineMoved { game_move: Option<GameMove> },
    EngineJumped,
}

#[derive(Debug)]
pub struct AppState {
    pub is_ui_locked: bool,
    pub raw_depth: String,
    pub depth: u8,
    pub user_color: PlayerColor,
    pub game: Game,
    pub selected: Option<Square>,
    engine_jumps: VecDeque<Square>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            is_ui_locked: false,
            raw_depth: DEFAULT_DEPTH.to_string(),
            depth: DEFAULT_DEPTH,
            user_color: PlayerColor::Dark,
            game: Game::default(),
            selected: None,
            engine_jumps: VecDeque::new(),
        }
    }
}

impl AppState {
    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        use AppMessage::*;
        if self.is_ui_locked && !matches!(message, EngineMoved { .. } | EngineJumped) {
            return Task::none();
        }
        match message {
            ChangeDepth { new_raw_depth } => {
                self.raw_depth = new_raw_depth;
                Task::none()
            }
            SubmitDepth => {
                if let Ok(new_depth) = self.raw_depth.parse::<u32>() {
                    self.depth = if new_depth < MIN_DEPTH as u32 {
                        MIN_DEPTH
                    } else if new_depth > MAX_DEPTH as u32 {
                        MAX_DEPTH
                    } else {
                        new_depth as u8
                    };
                }
                self.raw_depth = self.depth.to_string();
                Task::none()
            }
            ChangeUserColor { new_user_color } => {
                self.user_color = new_user_color;
                self.selected = None;
                self.search_task()
            }
            ResetPosition => {
                self.game = Game::default();
                self.selected = None;
                self.engine_jumps.clear();
                self.search_task()
            }
            SquarePressed { square } => self.press_square(square),
            EngineMoved { game_move } => {
                if let Some(game_move) = game_move {
                    self.engine_jumps = once(game_move.start).chain(game_move.history).collect();
                    self.continue_engine_jumps()
                } else {
                    self.is_ui_locked = false;
                    Task::none()
                }
            }
            EngineJumped => self.continue_engine_jumps(),
        }
    }

    fn press_square(&mut self, square: Option<Square>) -> Task<AppMessage> {
        let Some(square) = square else {
            self.selected = None;
            return Task::none();
        };
        if let Some(from) = self.selected
            && self.game.moves_at(from).contains(&square)
        {
            let turn = self.game.position().turn;
            let result = self.game.move_piece(from, square);
            debug_assert!(result.is_ok());
            self.selected = (self.game.position().turn == turn).then_some(square);
            return self.search_task();
        }
        self.selected = (!self.game.moves_at(square).is_empty()).then_some(square);
        Task::none()
    }

    fn continue_engine_jumps(&mut self) -> Task<AppMessage> {
        let from = self.engine_jumps.pop_front();
        let to = self.engine_jumps.front().copied();
        if let (Some(from), Some(to)) = (from, to) {
            let result = self.game.move_piece(from, to);
            debug_assert!(result.is_ok());
        }
        if self.engine_jumps.len() > 1 {
            return Task::perform(async move { tokio::time::sleep(JUMP_DELAY).await }, |_| {
                AppMessage::EngineJumped
            });
        }
        self.engine_jumps.clear();
        self.is_ui_locked = false;
        Task::none()
    }

    fn search_task(&mut self) -> Task<AppMessage> {
        if self.is_ui_locked || !self.is_engine_turn() {
            return Task::none();
        }
        self.is_ui_locked = true;
        let engine = Engine::new(self.depth);
        let game = self.game.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || best_game_move(&engine, &game))
                    .await
                    .unwrap_or(None)
            },
            |game_move| AppMessage::EngineMoved { game_move },
        )
    }

    fn is_engine_turn(&self) -> bool {
        self.game.status() == GameStatus::Running && self.game.position().turn != self.user_color
    }
}

fn best_game_move(engine: &Engine, game: &Game) -> Option<GameMove> {
    engine
        .analyse_moves(game.position())
        .into_iter()
        .filter(|(game_move, _)| {
            game_move
                .history
                .first()
                .is_some_and(|to| game.moves_at(game_move.start).contains(&to))
        })
        .max_by_key(|(_, score)| *score)
        .map(|(game_move, _)| game_move)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bober_core::{
        game_state::{bitboard::Bitboard, packed_path::PackedPath},
        ui_logic::{
            game::GameStatus,
            piece::{Piece, PieceKind},
        },
    };
    use std::collections::HashSet;

    fn man(color: PlayerColor, square: i8) -> Piece {
        Piece {
            kind: PieceKind::Man,
            color,
            square: Square(square),
        }
    }

    fn chain_state(user_color: PlayerColor) -> AppState {
        AppState {
            user_color,
            game: Game::new(
                PlayerColor::Dark,
                [
                    man(PlayerColor::Dark, 8),
                    man(PlayerColor::Dark, 0),
                    man(PlayerColor::Light, 12),
                    man(PlayerColor::Light, 20),
                ],
            )
            .unwrap(),
            ..AppState::default()
        }
    }

    #[test]
    fn test_depth_is_clamped() {
        let mut state = AppState::default();

        state.raw_depth = "99".to_string();
        let _ = state.update(AppMessage::SubmitDepth);
        assert_eq!(state.depth, MAX_DEPTH);
        assert_eq!(state.raw_depth, MAX_DEPTH.to_string());

        state.raw_depth = "0".to_string();
        let _ = state.update(AppMessage::SubmitDepth);
        assert_eq!(state.depth, MIN_DEPTH);
        assert_eq!(state.raw_depth, MIN_DEPTH.to_string());

        state.raw_depth = "300".to_string();
        let _ = state.update(AppMessage::SubmitDepth);
        assert_eq!(state.depth, MAX_DEPTH);
        assert_eq!(state.raw_depth, MAX_DEPTH.to_string());

        state.raw_depth = "abc".to_string();
        let _ = state.update(AppMessage::SubmitDepth);
        assert_eq!(state.depth, MAX_DEPTH);
        assert_eq!(state.raw_depth, MAX_DEPTH.to_string());
    }

    #[test]
    fn test_press_square_moves_piece() {
        let mut state = AppState::default();
        let initial_position = state.game.position();

        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(8)),
        });
        assert_eq!(state.selected, Some(Square(8)));

        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(20)),
        });
        assert_eq!(state.game.position(), initial_position);
        assert_eq!(state.selected, None);

        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(12)),
        });
        assert_eq!(state.game.position(), initial_position);

        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(8)),
        });
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(12)),
        });
        assert_eq!(
            state.game.piece_at(Square(12)),
            Some(man(PlayerColor::Dark, 12))
        );
        assert_eq!(state.game.piece_at(Square(8)), None);
        assert_eq!(state.selected, None);
        assert_eq!(state.game.position().turn, PlayerColor::Light);
        assert!(state.is_ui_locked);
    }

    #[test]
    fn test_multi_jump_keeps_jumping_piece_selected() {
        let mut state = chain_state(PlayerColor::Dark);
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(8)),
        });
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(17)),
        });
        assert_eq!(state.game.position().turn, PlayerColor::Dark);
        assert_eq!(state.selected, Some(Square(17)));
        assert_eq!(state.game.moves_at(Square(17)), HashSet::from([Square(24)]));
        assert!(!state.is_ui_locked);

        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(24)),
        });
        assert_eq!(
            state.game.status(),
            GameStatus::WonBy {
                color: PlayerColor::Dark
            }
        );
        assert_eq!(state.selected, None);
        assert!(!state.is_ui_locked);
    }

    #[test]
    fn test_controls_are_frozen_while_engine_thinks() {
        let mut state = chain_state(PlayerColor::Dark);
        state.is_ui_locked = true;
        state.raw_depth = "3".to_string();
        let position = state.game.position();
        let depth = state.depth;

        let _ = state.update(AppMessage::ChangeDepth {
            new_raw_depth: "7".to_string(),
        });
        let _ = state.update(AppMessage::SubmitDepth);
        let _ = state.update(AppMessage::ResetPosition);
        let _ = state.update(AppMessage::ChangeUserColor {
            new_user_color: PlayerColor::Light,
        });
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(8)),
        });

        assert_eq!(state.raw_depth, "3");
        assert_eq!(state.depth, depth);
        assert_eq!(state.game.position(), position);
        assert_eq!(state.user_color, PlayerColor::Dark);
        assert_eq!(state.selected, None);
    }

    #[test]
    fn test_engine_jumps_are_applied_hop_by_hop() {
        let mut state = chain_state(PlayerColor::Light);
        state.is_ui_locked = true;
        let game_move = GameMove::new(
            Square(8),
            PackedPath::default().push(Square(17)).push(Square(24)),
        );

        let _ = state.update(AppMessage::EngineMoved {
            game_move: Some(game_move),
        });
        assert_eq!(
            state.game.piece_at(Square(17)),
            Some(man(PlayerColor::Dark, 17))
        );
        assert!(state.is_ui_locked);

        let _ = state.update(AppMessage::EngineJumped);
        assert_eq!(
            state.game.piece_at(Square(24)),
            Some(man(PlayerColor::Dark, 24))
        );
        assert_eq!(state.game.position().light, Bitboard::default());
        assert_eq!(state.game.position().turn, PlayerColor::Light);
        assert!(!state.is_ui_locked);
    }

    #[test]
    fn test_engine_without_move_unlocks() {
        let mut state = AppState::default();
        state.is_ui_locked = true;

        let _ = state.update(AppMessage::EngineMoved { game_move: None });
        assert!(!state.is_ui_locked);
    }

    #[test]
    fn test_swapping_sides_mid_jump_lets_engine_continue() {
        let mut state = chain_state(PlayerColor::Dark);
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(8)),
        });
        let _ = state.update(AppMessage::SquarePressed {
            square: Some(Square(17)),
        });

        let _ = state.update(AppMessage::ChangeUserColor {
            new_user_color: PlayerColor::Light,
        });
        assert_eq!(state.selected, None);
        assert!(state.is_ui_locked);

        let game_move = best_game_move(&Engine::new(1), &state.game).unwrap();
        assert_eq!(game_move.start, Square(17));

        let _ = state.update(AppMessage::EngineMoved {
            game_move: Some(game_move),
        });
        assert_eq!(
            state.game.piece_at(Square(24)),
            Some(man(PlayerColor::Dark, 24))
        );
        assert_eq!(
            state.game.status(),
            GameStatus::WonBy {
                color: PlayerColor::Dark
            }
        );
        assert!(!state.is_ui_locked);
    }
}
