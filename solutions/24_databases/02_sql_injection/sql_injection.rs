// sql_injection: Never build SQL from user input (one possible solution)

use rusqlite::{Connection, OptionalExtension};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Returns the id of the user if the name and the token are right.
pub fn log_in(conn: &Connection, name: &str, token: &str) -> Result<Option<i64>> {
    let id = conn
        .query_row("SELECT id FROM users WHERE name = ?1 AND token = ?2", [name, token], |row| row.get(0))
        .optional()?;
    Ok(id)
}

/// Returns the names that contain `part`, sorted by name. `%` and `_` in
/// `part` have no special meaning: "100%" finds only names with "100%".
pub fn search(conn: &Connection, part: &str) -> Result<Vec<String>> {
    // A bound value is safe, but LIKE still treats % and _ as wildcards.
    // The escape character itself comes first, or it would be escaped twice.
    let escaped = part.replace('\\', r"\\").replace('%', r"\%").replace('_', r"\_");
    let mut stmt =
        conn.prepare(r"SELECT name FROM users WHERE name LIKE '%' || ?1 || '%' ESCAPE '\' ORDER BY name")?;
    let names = stmt.query_map([escaped], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(names)
}

/// Returns all names. The web page sends `sort`, which is "name" or "age".
pub fn list_sorted(conn: &Connection, sort: &str) -> Result<Vec<String>> {
    // Whole statements that we wrote ourselves. No user input gets near them.
    // Binding wouldn't work: ORDER BY 'age' sorts by a constant text.
    let sql = match sort {
        "name" => "SELECT name FROM users ORDER BY name, id",
        "age" => "SELECT name FROM users ORDER BY age, id",
        other => return Err(format!("can't sort by {other:?}").into()),
    };
    let mut stmt = conn.prepare(sql)?;
    let names = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(names)
}
