use rand::seq::{IndexedRandom, SliceRandom};
use teloxide::prelude::*;

use crate::state::{Board, Cell, CellState, Col, Game, Grid, Row};
use crate::words::Words;

pub fn new_game(chat_id: ChatId, words: &Words) -> Game {
    let mut rng = rand::rng();

    let mut picked: Vec<String> = words.choose_multiple(&mut rng, 10).cloned().collect();

    let rows: [String; 5] = picked.drain(..5).collect::<Vec<_>>().try_into().unwrap();
    let cols: [String; 5] = picked.drain(..5).collect::<Vec<_>>().try_into().unwrap();

    let board = Board { rows, cols };

    let mut grid = Grid::new();
    for row in [Row::A, Row::B, Row::C, Row::E] {
        for col in [Col::One, Col::Two, Col::Three, Col::Four, Col::Five] {
            grid.insert(Cell { row, col }, CellState::Hidden);
        }
    }

    let game = Game {
        chat_id,
        board,
        grid,
        players: Vec::new(),
        current_player: 0,
        phase: crate::state::Phase::WaitingForPlayers,
        turn: None,
        score: 0,
    };

    log::info!("Created Game: {}", game.chat_id);
    game
}
