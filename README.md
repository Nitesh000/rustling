<div align="center">

```text
 (\/)             (\/)                   _   _ _
   \\  _/^^^^^\_  //     _ __ _   _ ___| |_| (_)_ __   __ _
    \\/  O   O  \//     | '__| | | / __| __| | | '_ \ / _` |
     (     w     )      | |  | |_| \__ \ |_| | | | | | (_| |
      '-._____.-'       |_|   \__,_|___/\__|_|_|_| |_|\__, |
     _/ _/   \_ \_                                    |___/
```

### Learn Rust by repairing broken programs, from Hello World to a Raft key-value store

[**Website**](https://nitesh000.github.io/rustling/) · [**Get started**](#get-started) · [**The course**](#the-course) · [**Questions**](#questions) · [**Contributing**](CONTRIBUTING.md)

[![CI](https://github.com/Nitesh000/rustling/actions/workflows/ci.yml/badge.svg)](https://github.com/Nitesh000/rustling/actions/workflows/ci.yml)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-c2361a?logo=rust&logoColor=white)](https://www.rust-lang.org/tools/install)
[![MIT licence](https://img.shields.io/badge/licence-MIT-12283d)](LICENSE)

</div>

Rustling is a set of Rust programs that are broken, unfinished or slow. You repair them in the editor you already use, and Rustling checks your work every time you save. The first program is missing a quote. The last ones are a load balancer, a Redis server and a key-value store that survives losing a machine. On the way you use the crates that Rust teams use at work, such as tokio, axum, serde, sqlx and tonic.

![The dashboard: chapters and their progress next to the selected exercise](assets/dashboard.png)

## Get started

You need [Rust](https://www.rust-lang.org/tools/install) 1.95 or newer, including the linker its installer asks for, and Git. There is no Docker, database or protoc to set up.

```sh
git clone https://github.com/Nitesh000/rustling
cd rustling
cargo run
```

1. Press <kbd>c</kbd> to continue with your current exercise. The screen shows which file to edit.
2. Open that file in your editor, read the comment at the top, change the code and **save**.
3. When it turns green, press <kbd>n</kbd> for the next one. Stuck? <kbd>h</kbd> gives you a hint.

Your progress stays on your computer, so you can stop at any time and go on later.

> [!NOTE]
> Your editor will underline errors in exercises you haven't solved yet. That is expected: broken code is what you're here to repair.

## When something fails

You see what the compiler says, and below it what that means and what to do about it:

```text
✗ Doesn't compile yet: 1 error

error[E0502]: cannot borrow `scores` as mutable because it is also borrowed
              as immutable
 --> exercises/04_ownership/04_mutable_borrows/mutable_borrows.rs:20:5
   |
19 |     let best = &scores[0];
   |                 ------ immutable borrow occurs here
20 |     scores.push(99);
   |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
21 |     println!("The best score is {best}");
   |                                  ---- immutable borrow later used here

╭─ In plain English ───────────────────────────────────────────────────────╮
│ `scores` is borrowed twice at the same time, once to read and once to    │
│ change it. Changing data that someone is still reading isn't allowed.    │
│                                                                          │
│ → Finish reading before you change it: move the last use of the first    │
│   borrow up, copy or clone what you need, or collect the changes and     │
│   apply them afterwards.                                                 │
╰──────────────────────────────────────────────────────────────────────────╯
```

`cargo run -- check --raw` shows exactly what Cargo printed, and `cargo run -- explain E0502` tells you more about an error.

## Commands

The dashboard does everything, but each step is also a command. Write it after `cargo run --`, for example `cargo run -- check`. Leave out the exercise to use the current one, or name it by its id, its number or its path.

| Command | What it does |
|---|---|
| `cargo run` | Open the dashboard |
| `watch` | Open the current exercise and check it on every save |
| `check [exercise]` | Check once. `--raw` shows Cargo's own output, `--all` checks everything you solved |
| `hint [exercise]` | Show the next hint. `--all` shows all of them |
| `solution [exercise]` | Show our solution |
| `diff [exercise]` | Compare your code with our solution |
| `next` | Move on to the next unsolved exercise |
| `goto <exercise>` | Jump to any exercise |
| `open [exercise]` | Open the file in your editor |
| `list [chapter]` | List the exercises and what you have solved |
| `search <words>` | Find exercises by topic |
| `review` | Repeat an exercise you solved a while ago |
| `stats` | Show your XP, rank, streak and progress per chapter |
| `reset <exercise>` | Start an exercise over. Your version is backed up first |
| `explain <code>` | Explain a compiler error, such as `E0382` |
| `doctor` | Check that your setup works |

Tired of typing `cargo run --`? Run `cargo install --path .` once, and use `rustling check` instead.

## Eight kinds of exercise

| Kind | Your job |
|---|---|
| **fix** | The program doesn't compile or gives the wrong answer. Repair it. |
| **complete** | Write the missing part until the tests pass. |
| **predict** | Say what the code does *before* you run it. |
| **debug** | It compiles and looks right, but it isn't. Find out why. |
| **write tests** | We plant bugs in working code. Your tests have to catch every one. |
| **optimize** | It is correct but slow. Make it fast. |
| **refactor** | It works, but nobody wants to maintain it. Clean it up. |
| **project** | Combine what you learned into something you could really use. |

## The course

The chapters build on each other, so the best route is from top to bottom. If you already know the basics, jump in where you like.

<!-- course:begin -->
<!-- course:end -->

## Crates you'll learn by using them

| For | Crates |
|---|---|
| Errors and everyday work | [anyhow](https://docs.rs/anyhow), [thiserror](https://docs.rs/thiserror), [chrono](https://docs.rs/chrono), [uuid](https://docs.rs/uuid), [regex](https://docs.rs/regex), [itertools](https://docs.rs/itertools), [rust_decimal](https://docs.rs/rust_decimal), [rand](https://docs.rs/rand) |
| Async and concurrency | [tokio](https://docs.rs/tokio), [tokio-util](https://docs.rs/tokio-util), [futures](https://docs.rs/futures), [rayon](https://docs.rs/rayon), [crossbeam](https://docs.rs/crossbeam), [dashmap](https://docs.rs/dashmap), [arc-swap](https://docs.rs/arc-swap), [loom](https://docs.rs/loom) |
| Web services | [axum](https://docs.rs/axum), [tower](https://docs.rs/tower), [tower-http](https://docs.rs/tower-http), [reqwest](https://docs.rs/reqwest), [tokio-tungstenite](https://docs.rs/tokio-tungstenite), [wiremock](https://docs.rs/wiremock) |
| Security | [argon2](https://docs.rs/argon2), [jsonwebtoken](https://docs.rs/jsonwebtoken), [validator](https://docs.rs/validator), [governor](https://docs.rs/governor), [secrecy](https://docs.rs/secrecy) |
| Databases and caches | [sqlx](https://docs.rs/sqlx), [diesel](https://docs.rs/diesel), [sea-orm](https://docs.rs/sea-orm), [rusqlite](https://docs.rs/rusqlite), [redis](https://docs.rs/redis), [moka](https://docs.rs/moka), [redb](https://docs.rs/redb) |
| gRPC and data formats | [serde](https://docs.rs/serde), [serde_json](https://docs.rs/serde_json), [tonic](https://docs.rs/tonic), [prost](https://docs.rs/prost), [postcard](https://docs.rs/postcard), [nom](https://docs.rs/nom) |
| Command line and logging | [clap](https://docs.rs/clap), [figment](https://docs.rs/figment), [ratatui](https://docs.rs/ratatui), [tracing](https://docs.rs/tracing), [tracing-subscriber](https://docs.rs/tracing-subscriber) |
| Testing | [rstest](https://docs.rs/rstest), [proptest](https://docs.rs/proptest), [mockall](https://docs.rs/mockall), [insta](https://docs.rs/insta), [assert_cmd](https://docs.rs/assert_cmd), [criterion](https://docs.rs/criterion) |
| Macros and production | [syn](https://docs.rs/syn), [quote](https://docs.rs/quote), [metrics](https://docs.rs/metrics), [prometheus](https://docs.rs/prometheus), [opentelemetry](https://docs.rs/opentelemetry) |

Databases run in memory, and servers run inside the tests.

## How it works

```text
exercises/   the programs you edit: one small Cargo package each, in a workspace of their own
solutions/   our commented solutions, in the same layout
curriculum/  titles, hints, planted bugs, and the originals that "reset" restores
src/         Rustling itself: the terminal app and the generator of the website
.rustling/   your progress, your backups and the build files (not tracked by Git)
```

When you save a file, Rustling asks Cargo to build that one exercise. Then it runs the program and compares its output, or it runs the tests. For "write tests" exercises it runs your tests against the correct code and against every planted bug. It reads the compiler's messages, adds an explanation to the common ones, and saves your progress.

The exercises are a separate workspace, so a program you haven't repaired yet can never stop Rustling itself from building. An exercise never contains its answer. If you don't want to meet one by accident, keep the `solutions` and `curriculum` folders closed.

## Editor notes

- **Any editor:** press <kbd>e</kbd> in the dashboard, or run `cargo run -- open`, to open the current file. Set `RUSTLING_EDITOR` to choose the editor, for example `export RUSTLING_EDITOR=code`. Without it, Rustling looks at the terminal it runs in, then at `VISUAL` and `EDITOR`.
- **rust-analyzer** works in the exercises as in any project. It also shows errors in the exercises you haven't solved. That is expected.
- **Side by side:** keep `cargo run -- watch` in a terminal next to your editor.

## Questions

**Do I need to know Rust already?** No. Every idea is explained in the exercise where you first need it. It helps if you have written a little code in any language.

**I already write Rust. Where do I start?** Try `cargo run -- goto own_future` or `cargo run -- goto raft_kv`, or look for a topic with `search`.

**How much disk space does it take?** The early chapters need little. Later ones compile crates such as tokio, axum and SQLite, so plan for several gigabytes if you do the whole course. You can delete `.rustling/target` at any time. It holds only build files, and your progress is stored next to it. Set `RUSTLING_TARGET` to keep the build files somewhere else.

**Can I work offline?** Yes. Download all crates once while you are online:

```sh
cargo fetch
cargo fetch --manifest-path exercises/Cargo.toml
```

**Why does the first check in a chapter take longer?** Cargo compiles the crates that the chapter uses. After that they are reused.

**How do I get new exercises?** Commit your work, then pull. Git never touches your progress file.

```sh
git add exercises && git commit -m "My solutions so far"
git pull --no-rebase
```

**Is this the official Rustlings?** No. Rustling is an independent project, inspired by [Rustlings](https://github.com/rust-lang/rustlings) and not affiliated with it. Rustlings is a great first tour of the language. Rustling starts at the same place and goes on to the crates and systems that Rust teams work with.

## Contributing

Corrections, better hints and new exercises are all welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how an exercise is put together and how to check one.

## Thanks

To Rustlings, which showed how well this way of learning works, and to the authors of every crate in the course.

Rustling is available under the [MIT licence](LICENSE). The website uses the fonts Besley, Atkinson Hyperlegible Next and JetBrains Mono under the [SIL Open Font License](src/site/fonts/LICENSE.txt).
