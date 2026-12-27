//! The website, rendered from the same files as the course itself, so the two
//! never disagree. Hints and solutions stay out of it.

mod prose;

use std::path::Path;

use anyhow::{Context, Result};
use minijinja::{Environment, UndefinedBehavior, context};
use serde::Serialize;
use serde_json::{Value, json};

use crate::course::{Course, Exercise};
use crate::logo::{LOGO, SPLIT};

/// Where the site is published.
pub const DEFAULT_BASE: &str = "https://nitesh000.github.io/rustling";
const REPO: &str = "https://github.com/Nitesh000/rustling";

const TEMPLATES: [(&str, &str); 7] = [
    ("base.html", include_str!("templates/base.html")),
    ("index.html", include_str!("templates/index.html")),
    ("chapter.html", include_str!("templates/chapter.html")),
    ("404.html", include_str!("templates/404.html")),
    ("nav.html", include_str!("templates/nav.html")),
    ("coast.svg", include_str!("templates/coast.svg")),
    ("symbols.svg", include_str!("templates/symbols.svg")),
];

const FILES: [(&str, &[u8]); 10] = [
    ("style.css", include_bytes!("templates/style.css")),
    ("site.js", include_bytes!("templates/site.js")),
    ("favicon.svg", include_bytes!("templates/favicon.svg")),
    ("fonts/text.woff2", include_bytes!("fonts/text.woff2")),
    ("fonts/display.woff2", include_bytes!("fonts/display.woff2")),
    ("fonts/display-italic.woff2", include_bytes!("fonts/display-italic.woff2")),
    ("fonts/mono-regular.woff2", include_bytes!("fonts/mono-regular.woff2")),
    ("fonts/mono-bold.woff2", include_bytes!("fonts/mono-bold.woff2")),
    ("fonts/LICENSE.txt", include_bytes!("fonts/LICENSE.txt")),
    (".nojekyll", b""),
];

/// The kinds of exercise, with the learner's job in each.
const KINDS: [(&str, &str); 8] = [
    ("fix", "The program doesn't compile or gives the wrong answer. Repair it."),
    ("complete", "Write the missing part until the tests pass."),
    ("predict", "Say what the code does before you run it."),
    ("debug", "It compiles and looks right, but it isn't. Find out why."),
    ("write tests", "We plant bugs in working code. Your tests have to catch every one."),
    ("optimize", "It is correct but slow. Make it fast."),
    ("refactor", "It works, but nobody wants to maintain it. Clean it up."),
    ("project", "Combine what you learned into something you could really use."),
];

const CRATES: [(&str, &[&str]); 9] = [
    (
        "Async and concurrency",
        &["tokio", "tokio-util", "futures", "rayon", "crossbeam", "dashmap", "arc-swap", "loom"],
    ),
    ("Web services", &["axum", "tower", "tower-http", "reqwest", "tokio-tungstenite", "wiremock"]),
    ("Security", &["argon2", "jsonwebtoken", "validator", "governor", "secrecy"]),
    ("Databases and caches", &["sqlx", "diesel", "sea-orm", "rusqlite", "redis", "moka", "redb"]),
    ("gRPC and data formats", &["serde", "serde_json", "tonic", "prost", "postcard", "nom"]),
    (
        "Errors and everyday work",
        &["anyhow", "thiserror", "chrono", "uuid", "regex", "itertools", "rust_decimal", "rand"],
    ),
    ("Command line and logging", &["clap", "figment", "ratatui", "tracing", "tracing-subscriber"]),
    ("Testing", &["rstest", "proptest", "mockall", "insta", "assert_cmd", "criterion"]),
    ("Macros and production", &["syn", "quote", "metrics", "prometheus", "opentelemetry"]),
];

const FAQ: [(&str, &str); 9] = [
    (
        "Do I need to know Rust already?",
        "No. The first exercise is a program with a missing quote, and every idea is explained in the exercise where you first need it. It helps if you have written a little code in any language.",
    ),
    (
        "I already write Rust. Is there something for me?",
        "Yes. Jump to any exercise with \"cargo run -- goto\". The second half covers async internals, unsafe code, storage engines, gRPC, production patterns and distributed systems.",
    ),
    (
        "Which editor do I need?",
        "The one you like. Rustling runs in a terminal, watches your files and checks them when you save. With rust-analyzer you also see errors while you type.",
    ),
    (
        "What do I have to install?",
        "Rust 1.95 or newer with its linker, and Git. There is no Docker, database server or protoc to set up: databases run in memory, and servers run inside the tests.",
    ),
    (
        "What if I get stuck?",
        "Every exercise has hints that go from a nudge to nearly the answer, and a commented solution. Common compiler errors are explained in plain English next to the line that caused them.",
    ),
    (
        "How much disk space does it take?",
        "Early chapters need little. Later ones compile real crates such as tokio, axum and SQLite, so plan for several gigabytes if you do the whole course. You can delete the folder .rustling/target at any time: it holds only build files, and your progress is stored elsewhere.",
    ),
    (
        "Can I work offline?",
        "Yes. Run \"cargo fetch\" once in the main folder and once in the exercises folder while you are online. After that, no exercise needs the internet.",
    ),
    (
        "Is this the official Rustlings?",
        "No. Rustling is an independent project, inspired by Rustlings and not affiliated with it or with the Rust Foundation. Rustlings is a great first tour of the syntax. Rustling starts at the same place and goes on to the crates and the systems that Rust teams work with.",
    ),
    ("What does it cost?", "Nothing. The course is open source under the MIT licence."),
];

/// The broken program on the front page. The page also shows what rustc says
/// about it, so change both together.
const DEMO: &str = r#"fn main() {
    let mut scores = vec![90, 72, 85];
    let best = &scores[0];
    scores.push(99);
    println!("The best score is {best}");
}"#;

#[derive(Serialize)]
struct ChapterView {
    number: usize,
    title: String,
    part: String,
    /// Position of the part, which decides how deep the water is.
    depth: usize,
    /// Plain text, for search engines.
    summary: String,
    summary_html: String,
    slug: String,
    exercises: Vec<ExerciseView>,
}

#[derive(Serialize)]
struct ExerciseView {
    number: usize,
    id: String,
    title: String,
    kind: String,
    level: u8,
    concepts: Vec<String>,
    idea: String,
    task: String,
    docs: Vec<Link>,
}

#[derive(Serialize)]
struct Link {
    url: String,
    label: String,
}

#[derive(Serialize)]
struct Image {
    file: &'static str,
    width: u32,
    height: u32,
}

/// Writes the site to `out`. `base` is its public address.
pub fn build(course: &Course, out: &Path, base: &str) -> Result<()> {
    let base = base.trim_end_matches('/');
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    // The built-in escaping also rewrites slashes, which makes links unreadable.
    env.set_formatter(|out, _, value| {
        let text = value.to_string();
        out.write_str(&if value.is_safe() { text } else { prose::escape(&text) })?;
        Ok(())
    });
    for (name, text) in TEMPLATES {
        env.add_template(name, text)?;
    }
    let (chapters, parts) = chapters(course)?;
    let total = course.exercises.len();

    write(out, "robots.txt", format!("User-agent: *\nAllow: /\n\nSitemap: {base}/sitemap.xml\n"))?;
    for (name, data) in FILES {
        write(out, name, data)?;
    }
    let mut images = vec![];
    for file in ["social.png", "dashboard.png", "workbench.png"] {
        if let Ok(data) = std::fs::read(course.root.join("assets").join(file)) {
            write(out, file, &data)?;
            images.extend(png_size(&data).map(|(width, height)| Image { file, width, height }));
        }
    }
    let image = |name: &str| images.iter().find(|i| i.file == name);

    let site = context! { base, repo => REPO, total, social => image("social.png").is_some() };
    let render = |template: &str, file: &str, page: minijinja::Value| -> Result<()> {
        let html = env.get_template(template)?.render(context! { ..page, ..site.clone() })?;
        write(out, file, html)
    };

    let title = "Rustling: learn Rust by repairing broken programs";
    let description = format!(
        "Free Rust course with {total} hands-on exercises in {} chapters, from Hello World to tokio, axum, SQL, gRPC and distributed systems. Works in your own editor.",
        chapters.len()
    );
    render(
        "index.html",
        "index.html",
        context! {
            root => ".", path => "/", title, description,
            jsonld => for_script(&course_data(base, &description, &chapters)),
            crab => logo_half(true), lettering => logo_half(false),
            chapters, parts, faq => FAQ, crates => CRATES,
            kinds => KINDS.map(|(name, job)| (name, job, course.exercises.iter().filter(|e| e.kind == name).count())),
            demo => prose::highlight(DEMO).lines().collect::<Vec<_>>(),
            profile => profile(course),
            dashboard => image("dashboard.png"), workbench => image("workbench.png"),
        },
    )?;

    let mut urls = vec![format!("{base}/")];
    for (i, ch) in chapters.iter().enumerate() {
        let path = format!("/learn/{}/", ch.slug);
        let n = ch.exercises.len();
        let title = format!(
            "{}: {n} Rust {} | Rustling",
            ch.title,
            if n == 1 { "exercise" } else { "exercises" }
        );
        let description = format!(
            "{} Learn it with {n} hands-on Rust exercises, free and in your own editor.",
            ch.summary
        );
        render(
            "chapter.html",
            &format!("learn/{}/index.html", ch.slug),
            context! {
                root => "../..", path, title, description, chapter => ch,
                jsonld => for_script(&chapter_data(base, &path, &description, ch)),
                previous => i.checked_sub(1).map(|p| &chapters[p]), next => chapters.get(i + 1),
            },
        )?;
        urls.push(format!("{base}{path}"));
    }
    // GitHub Pages shows this page at any address, so its links are absolute.
    render(
        "404.html",
        "404.html",
        context! {
            root => base, path => "", title => "Page not found | Rustling",
            description => "This page doesn't exist. The course map lists all chapters of Rustling.", jsonld => "",
        },
    )?;

    let urls: String =
        urls.iter().map(|u| format!("  <url><loc>{}</loc></url>\n", prose::escape(u))).collect();
    write(
        out,
        "sitemap.xml",
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
        ),
    )
}

fn write(out: &Path, name: &str, data: impl AsRef<[u8]>) -> Result<()> {
    let path = out.join(name);
    std::fs::create_dir_all(path.parent().unwrap_or(out))?;
    std::fs::write(&path, data).with_context(|| format!("can't write {}", path.display()))
}

/// The chapters as the templates need them, and the names of the parts.
fn chapters(course: &Course) -> Result<(Vec<ChapterView>, Vec<String>)> {
    let mut parts: Vec<String> = vec![];
    let mut out = vec![];
    for (i, ch) in course.chapters.iter().enumerate() {
        if parts.last() != Some(&ch.part) {
            parts.push(ch.part.clone());
        }
        let exercises =
            course.in_chapter(ch).iter().map(|e| exercise(course, e)).collect::<Result<_>>()?;
        out.push(ChapterView {
            number: i + 1,
            title: ch.title.clone(),
            part: ch.part.clone(),
            depth: (parts.len() - 1).min(5),
            summary: ch.summary.trim().replace('`', ""),
            summary_html: prose::inline(ch.summary.trim()),
            slug: slug(&ch.id),
            exercises,
        });
    }
    Ok((out, parts))
}

fn exercise(course: &Course, e: &Exercise) -> Result<ExerciseView> {
    // The original, in case somebody has already solved the exercise.
    let file = &e.edit[0];
    let source = std::fs::read_to_string(course.originals_dir(e).join(file))
        .or_else(|_| std::fs::read_to_string(course.dir(e).join(file)))
        .with_context(|| format!("can't read {}", course.main_file(e)))?;
    let prose::Intro { idea, task } = prose::intro(&source);
    Ok(ExerciseView {
        number: e.number,
        id: e.id.clone(),
        title: e.title.clone(),
        kind: e.kind.clone(),
        level: e.level,
        concepts: e.concepts.clone(),
        idea,
        task,
        docs: e
            .docs
            .iter()
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            .map(|u| Link { url: u.clone(), label: label(u) })
            .collect(),
    })
}

fn slug(id: &str) -> String {
    let name = id.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches('_');
    name.replace('_', "-")
}

/// A short name for a link: its host and the last part of its path.
fn label(url: &str) -> String {
    let bare = url.split_once("://").map_or(url, |u| u.1);
    let bare = bare.trim_end_matches('/').trim_end_matches("/index.html");
    let (host, path) = bare.split_once('/').unwrap_or((bare, ""));
    let host = host.trim_start_matches("www.");
    let host = match (host, path.split('/').next()) {
        ("doc.rust-lang.org", Some("book")) => "The Rust Book",
        ("doc.rust-lang.org", Some("std")) => "Standard library",
        ("doc.rust-lang.org", Some("reference")) => "Rust Reference",
        ("doc.rust-lang.org", Some("error_codes")) => "Error codes",
        ("doc.rust-lang.org", Some("cargo")) => "Cargo Book",
        ("doc.rust-lang.org", Some("nomicon")) => "Rustonomicon",
        ("doc.rust-lang.org", Some("rust-by-example")) => "Rust by Example",
        _ => host,
    };
    let page = path.rsplit('/').next().unwrap_or("");
    let page = page.split('#').next().unwrap_or("").trim_end_matches(".html");
    // "ch08-01-vectors" and "struct.Vec" read better without their prefix.
    let page = match page
        .strip_prefix("ch")
        .and_then(|p| p.split_once(|c: char| c.is_ascii_alphabetic()))
    {
        Some((number, _))
            if page.starts_with("ch0") || page.starts_with("ch1") || page.starts_with("ch2") =>
        {
            &page[2 + number.len()..]
        }
        _ => ["struct.", "enum.", "trait.", "fn.", "macro.", "attr.", "primitive.", "keyword."]
            .iter()
            .find_map(|p| page.strip_prefix(p))
            .unwrap_or(page),
    };
    let page = page.replace('-', " ");
    if page.is_empty() { host.to_string() } else { format!("{host}: {page}") }
}

/// The crab (true) or the lettering (false), line by line.
fn logo_half(crab: bool) -> String {
    let half = |l: &str| {
        let text = if crab { l.get(..SPLIT).unwrap_or(l) } else { l.get(SPLIT..).unwrap_or("") };
        text.trim_end().to_string()
    };
    let lines: Vec<String> = LOGO.lines().map(half).collect();
    let margin = lines
        .iter()
        .filter(|l| !l.is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines.iter().map(|l| l.get(margin..).unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// The course as a cross-section of the sea: every chapter is a sounding, and
/// the seabed is as deep as its exercises are difficult.
#[derive(Serialize)]
struct Profile {
    bed: String,
    soundings: Vec<Sounding>,
    parts: Vec<Stretch>,
}

#[derive(Serialize)]
struct Sounding {
    x: f64,
    y: f64,
    number: usize,
}

#[derive(Serialize)]
struct Stretch {
    name: String,
    x: f64,
}

const PROFILE_WIDTH: f64 = 1200.0;
const PROFILE_HEIGHT: f64 = 300.0;

fn profile(course: &Course) -> Profile {
    let round = |v: f64| (v * 10.0).round() / 10.0;
    let levels: Vec<f64> = course
        .chapters
        .iter()
        .map(|ch| {
            let sum: u32 = course.in_chapter(ch).iter().map(|e| u32::from(e.level)).sum();
            f64::from(sum) / ch.range.len().max(1) as f64
        })
        .collect();
    let step = (PROFILE_WIDTH - 130.0) / levels.len().max(1) as f64;
    let mut parts: Vec<Stretch> = vec![];
    let mut soundings = vec![];
    for (i, ch) in course.chapters.iter().enumerate() {
        let near = &levels[i.saturating_sub(1)..(i + 2).min(levels.len())];
        let level = near.iter().sum::<f64>() / near.len() as f64;
        let x = round(120.0 + step * i as f64);
        soundings.push(Sounding {
            x,
            y: round(76.0 + (level - 1.0).max(0.0) * 40.0),
            number: i + 1,
        });
        if parts.last().is_none_or(|p| p.name != ch.part) {
            parts.push(Stretch { name: ch.part.clone(), x });
        }
    }
    // Half-way points as anchors make a smooth line through many points.
    let mut bed = String::from("M0 12C45 14 70 66 ");
    if let (Some(first), Some(last)) = (soundings.first(), soundings.last()) {
        bed.push_str(&format!("{} {}", first.x, first.y));
        for pair in soundings.windows(2) {
            let mid = round((pair[0].x + pair[1].x) / 2.0);
            bed.push_str(&format!(
                "C{mid} {} {mid} {} {} {}",
                pair[0].y, pair[1].y, pair[1].x, pair[1].y
            ));
        }
        bed.push_str(&format!("H{PROFILE_WIDTH}V{PROFILE_HEIGHT}H0Z"));
        debug_assert!(last.y < PROFILE_HEIGHT);
    } else {
        bed.push_str("120 76H1200V300H0Z");
    }
    Profile { bed, soundings, parts }
}

/// Width and height from the header of a PNG file.
fn png_size(data: &[u8]) -> Option<(u32, u32)> {
    let number = |at: usize| Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?));
    data.starts_with(b"\x89PNG").then_some(())?;
    Some((number(16)?, number(20)?))
}

/// JSON that is safe inside a `<script>` element.
fn for_script(v: &Value) -> String {
    v.to_string().replace('<', "\\u003c").replace('>', "\\u003e").replace('&', "\\u0026")
}

fn course_data(base: &str, description: &str, chapters: &[ChapterView]) -> Value {
    let faq = FAQ.map(|(q, a)| {
        json!({ "@type": "Question", "name": q, "acceptedAnswer": { "@type": "Answer", "text": a } })
    });
    let syllabus: Vec<Value> = chapters
        .iter()
        .map(|c| {
            json!({
                "@type": "Syllabus", "name": c.title, "description": c.summary,
                "url": format!("{base}/learn/{}/", c.slug),
            })
        })
        .collect();
    let total: usize = chapters.iter().map(|c| c.exercises.len()).sum();
    json!({ "@context": "https://schema.org", "@graph": [
        {
            "@type": "Course", "@id": format!("{base}/#course"), "name": "Rustling", "url": format!("{base}/"),
            "description": description, "inLanguage": "en", "isAccessibleForFree": true,
            "educationalLevel": "Beginner to expert", "teaches": "The Rust programming language",
            "provider": { "@type": "Organization", "name": "Rustling", "url": format!("{base}/"), "sameAs": REPO },
            "offers": { "@type": "Offer", "price": 0, "priceCurrency": "USD", "category": "Free" },
            // A rough estimate: 25 minutes per exercise.
            "hasCourseInstance": {
                "@type": "CourseInstance", "courseMode": "Online", "courseWorkload": format!("PT{}H", (total * 25).div_ceil(60)),
            },
            "syllabusSections": syllabus,
        },
        { "@type": "SoftwareSourceCode", "name": "rustling", "codeRepository": REPO, "programmingLanguage": "Rust",
          "license": format!("{REPO}/blob/master/LICENSE") },
        { "@type": "FAQPage", "mainEntity": faq },
    ] })
}

fn chapter_data(base: &str, path: &str, description: &str, ch: &ChapterView) -> Value {
    let concepts: Vec<&String> = ch.exercises.iter().flat_map(|e| &e.concepts).collect();
    json!({ "@context": "https://schema.org", "@graph": [
        {
            "@type": "LearningResource", "name": format!("{}: Rust exercises", ch.title), "description": description,
            "url": format!("{base}{path}"), "learningResourceType": "Exercise", "inLanguage": "en",
            "isAccessibleForFree": true, "teaches": concepts,
            "isPartOf": { "@type": "Course", "@id": format!("{base}/#course"), "name": "Rustling" },
        },
        { "@type": "BreadcrumbList", "itemListElement": [
            { "@type": "ListItem", "position": 1, "name": "Rustling", "item": format!("{base}/") },
            { "@type": "ListItem", "position": 2, "name": ch.title, "item": format!("{base}{path}") },
        ] },
    ] })
}

#[cfg(test)]
mod tests;
