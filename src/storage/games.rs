use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::domain::{Game, GameKind, GameState};
use crate::error::{LaunchyError, Result};
use crate::storage::json::{parse, JsonValue};
use crate::util::files::write_atomic;

#[derive(Debug, Clone)]
pub struct GameRepository {
    path: PathBuf,
}

impl GameRepository {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Vec<Game>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let contents = fs::read_to_string(&self.path)?;
        let value = parse(&contents)?;
        let values = value.as_array().ok_or_else(|| {
            LaunchyError::Json("Games repository must contain an array".to_string())
        })?;
        values.iter().map(game_from_json).collect()
    }

    pub fn save(&self, games: &[Game]) -> Result<()> {
        let values = games.iter().map(game_to_json).collect();
        write_atomic(&self.path, &JsonValue::Array(values).stringify())
    }

    pub fn upsert(&self, game: Game) -> Result<Vec<Game>> {
        let mut games = self.load()?;
        if let Some(index) = games.iter().position(|item| item.id == game.id) {
            games[index] = game;
        } else {
            games.push(game);
        }
        self.save(&games)?;
        Ok(games)
    }

    pub fn remove(&self, id: &str) -> Result<Vec<Game>> {
        let mut games = self.load()?;
        games.retain(|game| game.id != id);
        self.save(&games)?;
        Ok(games)
    }
}

pub fn game_to_json(game: &Game) -> JsonValue {
    JsonValue::object(vec![
        ("id".to_string(), game.id.clone().into()),
        ("title".to_string(), game.title.clone().into()),
        (
            "executable_path".to_string(),
            game.executable_path.clone().into(),
        ),
        ("install_dir".to_string(), option_string(&game.install_dir)),
        ("source_url".to_string(), option_string(&game.source_url)),
        ("kind".to_string(), game.kind.as_str().into()),
        ("state".to_string(), game.state.as_str().into()),
        ("version".to_string(), option_string(&game.version)),
        ("created_at".to_string(), game.created_at.into()),
        ("updated_at".to_string(), game.updated_at.into()),
        (
            "last_played_at".to_string(),
            game.last_played_at
                .map(Into::into)
                .unwrap_or(JsonValue::Null),
        ),
    ])
}

pub fn game_from_json(value: &JsonValue) -> Result<Game> {
    let id = required_string(value, "id")?.to_string();
    let title = required_string(value, "title")?.to_string();
    let executable_path = required_string(value, "executable_path")?.to_string();
    let kind = GameKind::from_str(required_string(value, "kind")?)?;
    let state = GameState::from_str(required_string(value, "state")?)?;
    Ok(Game {
        id,
        title,
        executable_path,
        install_dir: optional_string(value, "install_dir"),
        source_url: optional_string(value, "source_url"),
        kind,
        state,
        version: optional_string(value, "version"),
        created_at: required_u64(value, "created_at")?,
        updated_at: required_u64(value, "updated_at")?,
        last_played_at: value.get("last_played_at").and_then(JsonValue::as_u64),
    })
}

fn required_string<'a>(value: &'a JsonValue, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| LaunchyError::Json(format!("Missing string field: {key}")))
}

fn required_u64(value: &JsonValue, key: &str) -> Result<u64> {
    value
        .get(key)
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| LaunchyError::Json(format!("Missing integer field: {key}")))
}

fn optional_string(value: &JsonValue, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
}

fn option_string(value: &Option<String>) -> JsonValue {
    value.clone().map(Into::into).unwrap_or(JsonValue::Null)
}
