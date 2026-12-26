# Contributing

Thank you for helping! Small corrections are as welcome as new exercises.

## How an exercise is put together

An exercise called `vectors1` in chapter `06_collections` consists of:

| File | Purpose |
|---|---|
| `exercises/06_collections/01_vectors1/Cargo.toml` | Every exercise is a small package of its own, and its name is the exercise's id. |
| `exercises/06_collections/01_vectors1/vectors1.rs` | What the learner edits. The comment at the top explains the task. |
| `exercises/06_collections/01_vectors1/tests.rs` | The tests, which the learner doesn't edit. |
| `solutions/06_collections/01_vectors1/vectors1.rs` | The commented solution: only the files that the learner edits. |
| `curriculum/06_collections.toml` | Title, kind, difficulty, concepts, links and hints. |

The quickest way to add one is to copy an exercise of the same kind and change it. `mode` decides how it is checked:

- `run` runs the program and compares its output with `expect`. The package has a `[[bin]]`. Optional: `stdin`, `args`.
- `test` runs all tests of the package: `tests.rs`, and `#[cfg(test)]` modules.
- `mutate` is for "write tests" exercises. The learner edits `tests.rs`, `target` names the correct code, and every file in `curriculum/mutants/<id>/` is a copy of it with one bug. The first line of each is a comment that describes the bug and is shown to the learner when it escapes. Good tests pass on the correct code and fail on every bug.

Optional switches: `release = true` builds with optimizations, `doctest = true` also runs the examples in doc comments, `clippy = true` also demands a clean `cargo clippy -- -D warnings`.

The available crates and their versions are in `exercises/Cargo.toml`. An exercise says `serde.workspace = true`.

## Kinds

| `kind` | The learner's job |
|---|---|
| `fix` | Repair a program that doesn't compile or gives the wrong answer |
| `complete` | Write the missing part until the tests pass |
| `predict` | Say what happens before running it (answers go into constants) |
| `debug` | Find the bug in code that compiles and looks right |
| `write tests` | Write tests that catch every planted bug |
| `optimize` | Make correct but slow code fast |
| `refactor` | Clean up code that works |
| `project` | Combine what they learned into something useful |

## What makes a good exercise

- It teaches **one idea**, and the mistake people really make with it. It only needs what earlier chapters explained.
- The comment at the top explains the idea in a few short lines with a tiny example, then says `YOUR TASK:` and how to check. Plain English, short sentences, no jargon without an explanation, no jokes that need a culture to understand.
- The compiler is the teacher. Where it fits, start from an error a learner will meet for real.
- The exercise file never gives the answer away. Comments don't point at the bug. Hints go from a nudge to nearly the solution.
- Failure messages of tests say what was expected **and why it matters**.
- The unsolved exercise fails for the reason it is about, and not because of an unrelated typo or an unused import.
- The solution is idiomatic code that would pass a review: it compiles without warnings, and its comments explain decisions, not syntax.
- Later chapters show how the industry does it: realistic names, realistic failure cases, no `foo` and `bar`.
- Checks are fast and never fail by chance. No internet, no Docker, no real database server. Databases run in memory, servers listen on `127.0.0.1:0`, time is paused (`tokio::time::pause`) or injected, and random numbers are seeded. A test that waits for something waits for an event, not for a duration.
- "optimize" exercises count work (allocations, comparisons, calls) where they can. If they must measure time, the slow version misses the limit by a factor of 10 and the fast version beats it by a factor of 10.
- It works on Linux, macOS and Windows.

## Before you open a pull request

```sh
cargo run -- dev verify vectors1  # exercises matching "vectors1" start unsolved, and their solutions pass
cargo run -- dev snapshot         # stores the originals and updates the course table in the README
cargo clippy --all-targets -- -D warnings
cargo test
```

`dev snapshot` stores the exercises as they are on disk, so make sure they are **unsolved** first. `dev verify` works on copies, and without a filter it checks the whole course.

## The website

The website is generated from the same files:

```sh
cargo run -- dev site _site
```

The templates are in `src/site/`. GitHub Actions publishes the site on every push to `master`.
