use crate::domain::{Game, GameState};
use crate::error::{LaunchyError, Result};
use crate::library::GameCollection;
use crate::storage::GameRepository;
use crate::util::ids::new_id;

#[derive(Debug, Clone)]
pub struct LibraryService {
    repository: GameRepository,
}

impl LibraryService {
    pub fn new(repository: GameRepository) -> Self {
        Self { repository }
    }

    pub fn load(&self) -> Result<GameCollection> {
        self.repository.load().map(GameCollection::new)
    }

    pub fn save(&self, collection: &GameCollection) -> Result<()> {
        self.repository.save(collection.all())
    }

    pub fn add(&self, title: String, executable_path: String) -> Result<Game> {
        if title.trim().is_empty() || executable_path.trim().is_empty() {
            return Err(LaunchyError::InvalidInput(
                "Game title and executable are required".to_string(),
            ));
        }
        let game = Game::new(new_id("game"), title, executable_path);
        self.repository.upsert(game.clone())?;
        Ok(game)
    }

    pub fn remove(&self, id: &str) -> Result<GameCollection> {
        self.repository.remove(id).map(GameCollection::new)
    }

    pub fn update_state(&self, id: &str, state: GameState) -> Result<()> {
        let mut games = self.repository.load()?;
        let game = games
            .iter_mut()
            .find(|game| game.id == id)
            .ok_or_else(|| LaunchyError::NotFound(format!("Game {id}")))?;
        game.state = state;
        game.touch();
        self.repository.save(&games)
    }
}
