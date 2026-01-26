use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::types::{ChatId, UserId};
use tokio::sync::Mutex;

use std::fmt::Write;

pub type Games = Arc<Mutex<HashMap<ChatId, Game>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Row {
    A,
    B,
    C,
    D,
    E,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Col {
    One,
    Two,
    Three,
    Four,
    Five,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Cell {
    pub row: Row,
    pub col: Col,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Board {
    pub rows: [String; 5],
    pub cols: [String; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellState {
    Hidden,
    Revealed,
    Lost,
}

pub type Grid = HashMap<Cell, CellState>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: UserId,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Phase {
    WaitingForPlayers,
    WaitingForClue { player: UserId, cell: Cell },
    Voting,
    Resolved,
    Finished,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Turn {
    pub cell: Cell,
    pub clue: Option<String>,
    pub votes: HashMap<UserId, Cell>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Game {
    pub chat_id: ChatId,
    pub board: Board,
    pub grid: Grid,

    pub players: Vec<Player>,
    pub current_player: usize,

    pub phase: Phase,
    pub turn: Option<Turn>,

    pub score: u8,
}

fn cell_emoji(state: CellState) -> &'static str {
    match state {
        CellState::Hidden => "_",
        CellState::Revealed => "-",
        CellState::Lost => "x",
    }
}

impl Row {
    fn label(self) -> &'static str {
        match self {
            Row::A => "A",
            Row::B => "B",
            Row::C => "C",
            Row::D => "D",
            Row::E => "E",
        }
    }
}

impl Col {
    fn label(self) -> &'static str {
        match self {
            Col::One => "1",
            Col::Two => "2",
            Col::Three => "3",
            Col::Four => "4",
            Col::Five => "5",
        }
    }
}

pub fn render_board(board: &Board, grid: &Grid) -> String {
    let mut out = String::new();

    out.push_str("X ");
    for col in [Col::One, Col::Two, Col::Three, Col::Four, Col::Five] {
        write!(&mut out, "{} ", col.label()).unwrap();
    }
    out.push('\n');

    for (row_idx, row) in [Row::A, Row::B, Row::C, Row::D, Row::E].iter().enumerate() {
        write!(&mut out, "{} ", row.label()).unwrap();

        for col in [Col::One, Col::Two, Col::Three, Col::Four, Col::Five] {
            let cell = Cell { row: *row, col };
            let state = grid.get(&cell).copied().unwrap_or(CellState::Hidden);
            write!(&mut out, "{} ", cell_emoji(state)).unwrap();
        }

        write!(&mut out, " {}", board.rows[row_idx]).unwrap();
        out.push('\n');
    }
    out.push_str("\nX ");
    for word in board.cols.iter() {
        write!(&mut out, "{} ", word).unwrap();
    }

    out
}

impl Game {
    pub fn remaining_cells(&self) -> Vec<Cell> {
        todo!("")
    }

    pub fn current_player(&self) -> &Player {
        todo!("")
    }

    pub fn is_over(&self) -> bool {
        todo!("")
    }

    pub fn render(&self) -> String {
        render_board(&self.board, &self.grid)
    }
}
