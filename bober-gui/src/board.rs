use bober_core::{
    game_state::{
        bitboard::Bitboard,
        square::{Square, SquareOffset},
    },
    ui_logic::game::{Game, GameStatus},
};
use iced::{
    Color, Point, Rectangle, Renderer, Size, Theme, mouse,
    widget::{
        canvas::{self, Event, Frame, Geometry, Path, Stroke},
        text,
    },
};

use crate::app_state::AppMessage;

const LIGHT_SQUARE: Color = Color::from_rgb8(0xEE, 0xEE, 0xD2);
const DARK_SQUARE: Color = Color::from_rgb8(0x76, 0x96, 0x56);
const DARK_PIECE: Color = Color::from_rgb8(0x20, 0x20, 0x20);
const LIGHT_PIECE: Color = Color::from_rgb8(0xF8, 0xF8, 0xF8);
const HIGHLIGHT: Color = Color::from_rgb8(0x8C, 0xD9, 0x4E);
const PIECE_SCALE: f32 = 0.8;
const RIM_SCALE: f32 = 0.06;
const KING_RING_SCALE: f32 = 0.5;
const DOT_SCALE: f32 = 0.25;
const SELECTION_INSET_SCALE: f32 = 0.04;
const STATUS_HEIGHT: f32 = 28.0;
const STATUS_GAP: f32 = 4.0;

fn square_at(row: usize, column: usize, is_flipped: bool) -> Option<Square> {
    let (row, column) = if is_flipped {
        (Bitboard::HEIGHT - 1 - row, Bitboard::HEIGHT - 1 - column)
    } else {
        (row, column)
    };
    ((row + column) % 2 == 0).then_some(Square(
        (row * Bitboard::WIDTH + (column + 1 - row % 2) / 2) as SquareOffset,
    ))
}

fn cell_of(square: Square, is_flipped: bool) -> (usize, usize) {
    let row = square.row() as usize;
    let column = square.col() as usize * 2 + row % 2;
    if is_flipped {
        (Bitboard::HEIGHT - 1 - row, Bitboard::HEIGHT - 1 - column)
    } else {
        (row, column)
    }
}

fn board_bounds(bounds: Rectangle) -> Rectangle {
    let side = bounds.width.min((bounds.height - STATUS_HEIGHT).max(0.0));
    Rectangle {
        x: (bounds.width - side) / 2.0,
        y: 0.0,
        width: side,
        height: side,
    }
}

fn square_at_position(position: Point, bounds: Rectangle, is_flipped: bool) -> Option<Square> {
    let board = board_bounds(bounds);
    if !board.contains(position) {
        return None;
    }
    let side = board.width / Bitboard::HEIGHT as f32;
    let row = ((position.y - board.y) / side) as usize;
    let column = ((position.x - board.x) / side) as usize;
    square_at(row, column, is_flipped)
}

pub struct Board<'a> {
    pub game: &'a Game,
    pub selected: Option<Square>,
    pub is_flipped: bool,
    pub status: GameStatus,
}

impl canvas::Program<AppMessage> for Board<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<AppMessage>> {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let Some(position) = cursor.position_in(bounds)
        {
            let square = square_at_position(position, bounds, self.is_flipped);
            return Some(
                canvas::Action::publish(AppMessage::SquarePressed { square }).and_capture(),
            );
        }
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let board = board_bounds(bounds);
        let side = board.width / Bitboard::HEIGHT as f32;
        let destinations = self
            .selected
            .map(|square| self.game.moves_at(square))
            .unwrap_or_default();

        for row in 0..Bitboard::HEIGHT {
            for column in 0..Bitboard::HEIGHT {
                let is_dark = (row + column) % 2 == 0;
                let cell = Rectangle {
                    x: board.x + column as f32 * side,
                    y: board.y + row as f32 * side,
                    width: side,
                    height: side,
                };
                frame.fill_rectangle(
                    cell.position(),
                    cell.size(),
                    if is_dark { DARK_SQUARE } else { LIGHT_SQUARE },
                );
                let Some(square) = square_at(row, column, self.is_flipped) else {
                    continue;
                };
                if self.selected == Some(square) {
                    let inset = side * SELECTION_INSET_SCALE;
                    frame.stroke_rectangle(
                        Point::new(cell.x + inset, cell.y + inset),
                        Size::new(side - inset * 2.0, side - inset * 2.0),
                        Stroke::default()
                            .with_color(HIGHLIGHT)
                            .with_width(inset * 2.0),
                    );
                } else if destinations.contains(&square) {
                    let radius = side * DOT_SCALE / 2.0;
                    frame.fill(&Path::circle(cell.center(), radius), HIGHLIGHT);
                }
            }
        }

        for piece in self.game.pieces() {
            let (row, column) = cell_of(piece.square, self.is_flipped);
            let center = Point::new(
                board.x + (column as f32 + 0.5) * side,
                board.y + (row as f32 + 0.5) * side,
            );
            let radius = side * PIECE_SCALE / 2.0;
            let (body, rim) = if piece.color.is_dark() {
                (DARK_PIECE, LIGHT_PIECE)
            } else {
                (LIGHT_PIECE, DARK_PIECE)
            };
            let stroke = Stroke::default()
                .with_color(rim)
                .with_width(side * RIM_SCALE);
            let circle = Path::circle(center, radius);
            frame.fill(&circle, body);
            frame.stroke(&circle, stroke);
            if piece.kind.is_king() {
                frame.stroke(&Path::circle(center, radius * KING_RING_SCALE), stroke);
            }
        }

        let label = match self.status {
            GameStatus::Running => String::new(),
            GameStatus::Draw => "Draw".to_string(),
            GameStatus::WonBy { color } => {
                format!("{} wins", if color.is_dark() { "Black" } else { "White" })
            }
        };
        frame.fill_text(canvas::Text {
            content: label,
            position: Point::new(board.x + board.width, board.y + board.height + STATUS_GAP),
            align_x: text::Alignment::Right,
            color: Color::WHITE,
            ..Default::default()
        });

        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_at_round_trip() {
        for is_flipped in [false, true] {
            for square_offset in Square::FIRST.0..=Square::LAST.0 {
                let square = Square(square_offset);
                let (row, column) = cell_of(square, is_flipped);
                assert_eq!(square_at(row, column, is_flipped), Some(square));
            }
        }
    }

    #[test]
    fn test_square_at_playable_squares_only() {
        for row in 0..Bitboard::HEIGHT {
            for column in 0..Bitboard::HEIGHT {
                assert_eq!(
                    square_at(row, column, false).is_some(),
                    (row + column) % 2 == 0
                );
            }
        }
    }

    #[test]
    fn test_square_at_position() {
        let bounds = Rectangle::with_size(Size::new(800.0, 828.0));
        assert_eq!(
            square_at_position(Point::new(0.0, 0.0), bounds, false),
            Some(Square(0))
        );
        assert_eq!(
            square_at_position(Point::new(199.9, 100.0), bounds, false),
            Some(Square(4))
        );
        assert_eq!(
            square_at_position(Point::new(750.0, 750.0), bounds, false),
            Some(Square(31))
        );
        assert_eq!(
            square_at_position(Point::new(750.0, 750.0), bounds, true),
            Some(Square(0))
        );
        assert_eq!(
            square_at_position(Point::new(100.0, 0.0), bounds, false),
            None
        );
        assert_eq!(
            square_at_position(Point::new(800.0, 10.0), bounds, false),
            None
        );

        let square_bounds = Rectangle::with_size(Size::new(800.0, 800.0));
        assert_eq!(
            square_at_position(Point::new(300.0, 790.0), square_bounds, false),
            None
        );

        let shifted_bounds = Rectangle::new(Point::new(300.0, 20.0), Size::new(800.0, 828.0));
        assert_eq!(
            square_at_position(Point::new(0.0, 0.0), shifted_bounds, false),
            Some(Square(0))
        );

        let wide_bounds = Rectangle::with_size(Size::new(1000.0, 828.0));
        assert_eq!(
            square_at_position(Point::new(99.9, 10.0), wide_bounds, false),
            None
        );
        assert_eq!(
            square_at_position(Point::new(100.0, 0.0), wide_bounds, false),
            Some(Square(0))
        );
    }
}
