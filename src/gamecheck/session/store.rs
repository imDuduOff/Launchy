use std::path::PathBuf;

use crate::error::Result;
use crate::gamecheck::session::state::CheckSession;
use crate::storage::SessionRepository;

#[derive(Debug, Clone)]
pub struct SessionStore {
    repository: SessionRepository,
}

impl SessionStore {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            repository: SessionRepository::new(directory),
        }
    }

    pub fn save(&self, session: &CheckSession) -> Result<()> {
        self.repository.save(session)
    }

    pub fn load(&self, game_id: &str) -> Result<Option<CheckSession>> {
        self.repository.load(game_id)
    }

    pub fn load_all(&self) -> Result<Vec<CheckSession>> {
        self.repository.load_all()
    }
}
