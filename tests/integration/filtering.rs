use launchy::domain::{Game, GameState};
use launchy::library::{GameCollection, GameFilter};

#[test]
fn filters_by_query_and_state() {
    let first = Game::new("1".to_string(), "Alpha".to_string(), "/alpha".to_string());
    let mut second = Game::new("2".to_string(), "Beta".to_string(), "/beta".to_string());
    second.state = GameState::Installed;
    let collection = GameCollection::new(vec![first, second]);
    let filter = GameFilter {
        query: "alp".to_string(),
        state: None,
        kind: None,
    };
    let games = filter.apply(collection.all());
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].title, "Alpha");
}
