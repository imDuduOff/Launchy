use crate::domain::{GameKind, GameState};
use crate::util::ids::timestamp;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub executable_path: String,
    pub install_dir: Option<String>,
    pub source_url: Option<String>,
    pub kind: GameKind,
    pub state: GameState,
    pub version: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
    pub last_played_at: Option<u64>,
}

impl Game {
    pub fn new(id: String, title: String, executable_path: String) -> Self {
        let now = timestamp();
        Self {
            id,
            title,
            executable_path,
            install_dir: None,
            source_url: None,
            kind: GameKind::Executable,
            state: GameState::Discovered,
            version: None,
            created_at: now,
            updated_at: now,
            last_played_at: None,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = timestamp();
    }

    pub fn mark_running(&mut self) {
        self.state = GameState::Running;
        self.last_played_at = Some(timestamp());
        self.touch();
    }

    pub fn mark_stopped(&mut self) {
        self.state = GameState::Stopped;
        self.touch();
    }

    pub fn mark_error(&mut self) {
        self.state = GameState::Error;
        self.touch();
    }
}
