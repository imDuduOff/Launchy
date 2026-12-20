use crate::domain::{Game, GameState};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameCollection {
    games: Vec<Game>,
}

impl GameCollection {
    pub fn new(games: Vec<Game>) -> Self {
        Self { games }
    }

    pub fn all(&self) -> &[Game] {
        &self.games
    }

    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    pub fn get(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|game| game.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Game> {
        self.games.iter_mut().find(|game| game.id == id)
    }

    pub fn upsert(&mut self, game: Game) {
        if let Some(index) = self.games.iter().position(|item| item.id == game.id) {
            self.games[index] = game;
        } else {
            self.games.push(game);
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<Game> {
        let index = self.games.iter().position(|game| game.id == id)?;
        Some(self.games.remove(index))
    }

    pub fn with_state(&self, state: GameState) -> Vec<&Game> {
        self.games
            .iter()
            .filter(|game| game.state == state)
            .collect()
    }

    pub fn into_vec(self) -> Vec<Game> {
        self.games
    }
}
