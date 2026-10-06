use crate::{
    game_state::position::Position,
    position_eval::{evaluator::Score, features},
};

pub fn total_evaluation(position: Position) -> Score {
    if position.is_lost() {
        Score::MIN
    } else if position.flip_turn().is_lost() {
        Score::MAX
    } else {
        partial_evaluation(position) - partial_evaluation(position.flip_turn())
    }
}

fn partial_evaluation(position: Position) -> Score {
    let material_score = features::material(position);
    let inactive_pieces_score = features::enemy_inactive_pieces(position);
    let placement_score = features::pieces_placement(position);
    let advancement_score = features::advancement(position);
    material_score + inactive_pieces_score + placement_score + advancement_score
}
