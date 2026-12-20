use crate::domain::{Game, GameKind, GameState};
use crate::util::strings::normalize;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameFilter {
    pub query: String,
    pub state: Option<GameState>,
    pub kind: Option<GameKind>,
}

impl GameFilter {
    pub fn matches(&self, game: &Game) -> bool {
        let query = normalize(&self.query);
        let matches_query = query.is_empty() || normalize(&game.title).contains(&query);
        let matches_state = self.state.map(|state| game.state == state).unwrap_or(true);
        let matches_kind = self.kind.map(|kind| game.kind == kind).unwrap_or(true);
        matches_query && matches_state && matches_kind
    }

    pub fn apply<'a>(&self, games: &'a [Game]) -> Vec<&'a Game> {
        games.iter().filter(|game| self.matches(game)).collect()
    }
}
