use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use teloxide::types::{ChatId, ChatMember, UserId};

use crate::words::Words;

pub type Games = Arc<Mutex<HashMap<ChatId, Game>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Row {
    A,
    B,
    C,
    D,
    E,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Col {
    One,
    Two,
    Three,
    Four,
    Five,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    pub row: Row,
    pub col: Col,
}

pub struct Board {
    pub rows: [String; 5],
    pub cols: [String; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellState {
    Hidden,
    Revealed,
    Lost,
}

pub type Grid = HashMap<Cell, CellState>;

#[derive(Debug, Clone)]
pub struct Player {
    pub id: UserId,
    pub name: String,
}

#[derive(Debug, Clone)]
pub enum Phase {
    WaitingForPlayers,
    WaitingForClue { player: UserId, cell: Cell },
    Voting,
    Resolved,
    Finished,
}

pub struct Turn {
    pub cell: Cell,
    pub clue: Option<String>,
    pub votes: HashMap<UserId, Cell>,
}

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
}
