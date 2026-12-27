use dockerfile::{Stage, parse};

fn stages() -> Vec<Stage> {
    parse(include_str!("Dockerfile"))
}

fn last() -> Stage {
    stages().pop().expect("a Dockerfile needs a FROM")
}

/// The image without "AS name" and options.
fn image(stage: &Stage) -> String {
    stage.image.split(' ').find(|w| !w.starts_with("--")).unwrap_or_default().to_string()
}

#[test]
fn the_last_stage_has_no_compiler() {
    assert!(stages().len() >= 2, "one stage builds, another one is shipped");
    let last = last();
    assert!(
        !image(&last).starts_with("rust"),
        "the shipped image is {}, with a compiler of more than 1 GB",
        image(&last)
    );
    let commands = last.all("RUN").join(" ");
    assert!(
        !commands.contains("cargo") && !commands.contains("rustup"),
        "nothing is compiled in the last stage"
    );
    let copies = last.all("COPY");
    assert!(
        copies.iter().any(|c| c.contains("--from=") && c.contains("release/shop")),
        "copy target/release/shop from the first stage, found {copies:?}"
    );
    assert!(
        copies.iter().all(|c| c.contains("--from=")),
        "no sources in the shipped image: {copies:?}"
    );
}

#[test]
fn versions_are_fixed() {
    let stages = stages();
    for (i, stage) in stages.iter().enumerate() {
        let image = image(stage);
        // `FROM builder` continues an earlier stage, and `scratch` is empty.
        let earlier = stages[..i].iter().any(|s| s.image.ends_with(&format!(" {image}")));
        if image == "scratch" || earlier {
            continue;
        }
        let tag = image.split_once(':').map_or("latest", |(_, tag)| tag);
        let fixed = tag.contains(|c: char| c.is_ascii_digit())
            || tag.contains("trixie")
            || tag.contains("bookworm");
        assert!(fixed, "{image}: say which version, or tomorrow's build differs from today's");
        assert!(!tag.contains("latest"), "{image}: `latest` is a moving target");
    }
}

#[test]
fn both_stages_fit_together() {
    let stages = stages();
    let builder =
        stages.iter().find(|s| image(s).starts_with("rust:")).expect("a stage FROM rust:<version>");
    let (builder, shipped) = (image(builder), image(&last()));
    for release in [["trixie", "debian13"], ["bookworm", "debian12"]] {
        if release.iter().any(|r| shipped.contains(r)) {
            assert!(
                builder.contains(release[0]),
                "{builder} may have a newer C library than {shipped}: name the Debian release"
            );
            return;
        }
    }
    let is_static = builder.contains("alpine") || include_str!("Dockerfile").contains("linux-musl");
    assert!(
        is_static,
        "{shipped} has no glibc of a known version, so the program must be built for musl"
    );
}

#[test]
fn dependencies_are_built_before_the_sources_arrive() {
    let stages = stages();
    let builder = &stages[0];
    let is_build = |s: &dockerfile::Step| s.name == "RUN" && s.args.contains("cargo build");
    if builder.steps.iter().any(|s| is_build(s) && s.args.contains("--mount=type=cache")) {
        return; // a cache that survives between builds solves the same problem
    }
    let first_build =
        builder.steps.iter().position(|s| is_build(s)).expect("RUN cargo build in the first stage");
    let copies = |steps: &[dockerfile::Step]| -> Vec<String> {
        steps
            .iter()
            .filter(|s| s.name == "COPY" || s.name == "ADD")
            .map(|s| s.args.clone())
            .collect()
    };
    let before = copies(&builder.steps[..first_build]);
    assert!(
        before.iter().any(|c| c.contains("Cargo.toml"))
            && before.iter().any(|c| c.contains("Cargo.lock")),
        "the first build needs Cargo.toml and Cargo.lock, but only these were copied: {before:?}"
    );
    for copy in &before {
        // The last word is the destination, which may be ".".
        let mut words: Vec<_> = copy.split(' ').filter(|w| !w.starts_with("--")).collect();
        words.pop();
        let copies_sources =
            words.iter().any(|w| matches!(w.trim_end_matches('/'), "." | "src" | "./src"));
        assert!(
            !copies_sources,
            "`COPY {copy}` comes before the first build: every small change rebuilds all dependencies"
        );
    }
    let after = &builder.steps[first_build + 1..];
    assert!(
        copies(after).iter().any(|c| c.contains("src") || c.starts_with(". ")),
        "then the real sources are copied"
    );
    assert!(after.iter().any(|s| is_build(s)), "and then the real program is built");
}

#[test]
fn the_build_is_a_locked_release() {
    for stage in stages() {
        for run in stage.all("RUN") {
            for build in run.split("&&").filter(|c| c.contains("cargo build")) {
                assert!(
                    build.contains("--release") || build.contains(" -r"),
                    "`{build}` makes a slow debug build"
                );
                assert!(
                    build.contains("--locked"),
                    "`{build}` may take other versions than the ones you have tested"
                );
            }
        }
    }
}

#[test]
fn it_does_not_run_as_root() {
    let last = last();
    let user = last.all("USER").pop().unwrap_or("root").to_string();
    let user = user.split(':').next().unwrap();
    assert!(!matches!(user, "root" | "0"), "a break-in would be a break-in as root. Add a USER");
}

#[test]
fn the_program_gets_the_signals() {
    let last = last();
    let mut start = last.all("ENTRYPOINT");
    start.extend(last.all("CMD"));
    let start = start.first().expect("an ENTRYPOINT or a CMD");
    let words: Vec<String> = serde_json::from_str(start).unwrap_or_default();
    assert!(
        !words.is_empty(),
        "`{start}` is started by a shell, which keeps SIGTERM for itself. Use [\"...\"]"
    );
    assert!(words[0].ends_with("shop"), "start `shop` itself, not {:?}", words[0]);
}

#[test]
fn no_secrets_inside() {
    for stage in stages() {
        for step in stage.steps.iter().filter(|s| s.name == "ENV" || s.name == "ARG") {
            let text = step.args.to_uppercase();
            for word in ["PASSWORD", "SECRET", "TOKEN"] {
                assert!(
                    !text.contains(word),
                    "`{} {}` can be read by everybody who has the image",
                    step.name,
                    step.args
                );
            }
        }
    }
}
