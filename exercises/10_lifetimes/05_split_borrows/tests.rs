use split_borrows::{Game, Player};

fn game() -> Game {
    let player = |name: &str, health| Player { name: name.to_string(), health };
    Game {
        players: vec![player("Ada", 10), player("Bo", 2), player("Chen", 5)],
        log: vec!["start".to_string()],
        round: 3,
    }
}

fn health(game: &Game) -> Vec<u32> {
    game.players.iter().map(|p| p.health).collect()
}

#[test]
fn poison_hurts_everybody() {
    let mut g = game();
    g.poison(3);
    assert_eq!(health(&g), [7, 0, 2], "nobody goes below 0");
}

#[test]
fn poison_is_in_the_log() {
    let mut g = game();
    g.poison(3);
    assert_eq!(
        g.log,
        ["start", "round 3: Ada has 7 left", "round 3: Bo has 0 left", "round 3: Chen has 2 left"],
        "one line for each player, after the lines that were there before"
    );
}

#[test]
fn giving_works_in_both_directions() {
    let mut g = game();
    assert!(g.give_health(0, 2, 4));
    assert_eq!(health(&g), [6, 2, 9]);
    assert!(g.give_health(2, 0, 8));
    assert_eq!(health(&g), [14, 2, 1]);
}

#[test]
fn the_giver_must_survive() {
    let mut g = game();
    assert!(!g.give_health(1, 0, 2), "Bo has 2 and would have nothing left");
    assert!(!g.give_health(1, 0, 100));
    assert_eq!(health(&g), [10, 2, 5], "nothing may change");
}

#[test]
fn strange_players_change_nothing() {
    let mut g = game();
    assert!(!g.give_health(0, 0, 1), "nobody can give something to themselves");
    assert!(!g.give_health(0, 3, 1), "there is no player 3");
    assert!(!g.give_health(3, 0, 1));
    assert_eq!(health(&g), [10, 2, 5]);
}
