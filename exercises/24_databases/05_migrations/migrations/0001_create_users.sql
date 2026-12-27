CREATE TABLE users (
    id       INTEGER PRIMARY KEY,
    name     TEXT NOT NULL,
    projects INTEGER NOT NULL DEFAULT 0,
    plan     TEXT NOT NULL
);
