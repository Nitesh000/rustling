// sql_injection: Never build SQL from user input
//
// A user types this into a login form as the name:
//
//     ' OR 1=1 --
//
// If the program pastes the name into the SQL text, the text becomes a part
// of the *command*, and the attacker is in. This is SQL injection, one of the
// oldest and most expensive security holes there is.
//
// The cure: keep the command and the data apart. Write `?1` in the SQL and
// pass the value separately. The database then never reads it as SQL.
//
// Only values can be passed this way. The name of a column can't. When users
// choose a column, let them choose from a fixed list.
//
// YOUR TASK: all three functions work for friendly users. Make them safe, and
// don't break them for people called O'Brien. Unknown sort columns are an
// `Err`, with any message.
//
// Check it:  cargo run -- check sql_injection
// Stuck?     cargo run -- hint sql_injection

use rusqlite::{Connection, OptionalExtension};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Returns the id of the user if the name and the token are right.
pub fn log_in(conn: &Connection, name: &str, token: &str) -> Result<Option<i64>> {
    let sql = format!("SELECT id FROM users WHERE name = '{name}' AND token = '{token}'");
    Ok(conn.query_row(&sql, [], |row| row.get(0)).optional()?)
}

/// Returns the names that contain `part`, sorted by name. `%` and `_` in
/// `part` have no special meaning: "100%" finds only names with "100%".
pub fn search(conn: &Connection, part: &str) -> Result<Vec<String>> {
    let sql = format!("SELECT name FROM users WHERE name LIKE '%{part}%' ORDER BY name");
    let mut stmt = conn.prepare(&sql)?;
    let names = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(names)
}

/// Returns all names. The web page sends `sort`, which is "name" or "age".
pub fn list_sorted(conn: &Connection, sort: &str) -> Result<Vec<String>> {
    let sql = format!("SELECT name FROM users ORDER BY {sort}, id");
    let mut stmt = conn.prepare(&sql)?;
    let names = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(names)
}
