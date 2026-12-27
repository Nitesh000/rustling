use std::collections::HashSet;
use std::path::PathBuf;

use super::*;

struct Site {
    dir: PathBuf,
    course: Course,
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustling-site-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The site of the real course.
fn real(name: &str) -> Site {
    let site = Site {
        dir: folder(name),
        course: Course::load(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap(),
    };
    build(&site.course, &site.dir, DEFAULT_BASE).unwrap();
    site
}

impl Site {
    fn pages(&self) -> Vec<(String, String)> {
        let slugs =
            self.course.chapters.iter().map(|c| format!("learn/{}/index.html", slug(&c.id)));
        ["index.html".to_string(), "404.html".to_string()]
            .into_iter()
            .chain(slugs)
            .map(|p| (p.clone(), std::fs::read_to_string(self.dir.join(&p)).unwrap()))
            .collect()
    }
}

fn between<'a>(html: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    html.split(start).skip(1).filter_map(|s| s.split_once(end).map(|p| p.0)).collect()
}

/// The text of a page without its markup.
fn plain(html: &str) -> String {
    let text: String = html.split('<').map(|s| s.split_once('>').map_or(s, |p| p.1)).collect();
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&amp;", "&")]
        .iter()
        .fold(text, |t, (from, to)| t.replace(from, to))
}

#[test]
fn every_page_has_its_own_title_and_description() {
    let site = real("titles");
    let (mut titles, mut descriptions) = (HashSet::new(), HashSet::new());
    for (path, html) in site.pages() {
        let title = between(&html, "<title>", "</title>")[0];
        let description = between(&html, "<meta name=\"description\" content=\"", "\"")[0];
        assert!(!title.is_empty() && titles.insert(title.to_string()), "{path}: title {title:?}");
        assert!(
            description.len() > 40 && descriptions.insert(description.to_string()),
            "{path}: {description:?}"
        );
        assert_eq!(html.matches("<h1").count(), 1, "{path} needs exactly one h1");
        for data in between(&html, "<script type=\"application/ld+json\">", "</script>") {
            serde_json::from_str::<Value>(data).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
    }
}

#[test]
fn internal_links_lead_somewhere() {
    let site = real("links");
    for (path, html) in site.pages() {
        let here = site.dir.join(&path);
        let links =
            between(&html, "href=\"", "\"").into_iter().chain(between(&html, "src=\"", "\""));
        for link in links {
            let (target, anchor) = link.split_once('#').unwrap_or((link, ""));
            let mut file = if target.is_empty() {
                here.clone()
            } else if let Some(rest) = target.strip_prefix(DEFAULT_BASE) {
                site.dir.join(rest.trim_start_matches('/'))
            } else if target.contains("://") {
                continue;
            } else {
                here.parent().unwrap().join(target)
            };
            if file.is_dir() {
                file = file.join("index.html");
            }
            assert!(file.is_file(), "{path} links to {link}, which doesn't exist");
            if !anchor.is_empty() {
                let text = std::fs::read_to_string(&file).unwrap();
                assert!(text.contains(&format!("id=\"{anchor}\"")), "{path}: {link} has no target");
            }
        }
    }
}

#[test]
fn hints_and_solutions_stay_secret() {
    let site = real("secrets");
    let read = |file: PathBuf| std::fs::read_to_string(file).unwrap_or_default();
    // What learners see in the exercises is not a secret.
    let mut given = String::new();
    for e in &site.course.exercises {
        for file in &e.edit {
            given.push_str(&read(site.course.originals_dir(e).join(file)));
            given.push_str(&read(site.course.dir(e).join(file)));
        }
    }
    let index = std::fs::read_to_string(site.dir.join("index.html")).unwrap();
    for ch in &site.course.chapters {
        let page =
            std::fs::read_to_string(site.dir.join(format!("learn/{}/index.html", slug(&ch.id))))
                .unwrap();
        let text = plain(&page) + &plain(&index);
        for e in site.course.in_chapter(ch) {
            for hint in e.hints.iter().filter(|h| h.trim().len() >= 25) {
                assert!(!text.contains(hint.trim()), "a hint of {} is on the website", e.id);
            }
            for file in &e.edit {
                for line in read(site.course.solution_dir(e).join(file)).lines().map(str::trim) {
                    let secret =
                        line.len() >= 25 && !line.starts_with("//") && !given.contains(line);
                    assert!(
                        !secret || !text.contains(line),
                        "the solution of {} leaks: {line}",
                        e.id
                    );
                }
            }
        }
    }
}

#[test]
fn everything_is_escaped() {
    let root = folder("escape-course");
    let put = |file: &str, text: &str| write(&root, file, text).unwrap();
    put(
        "curriculum/01_evil_twins.toml",
        r#"
id = "01_evil_twins"
title = "<i>Evil</i> & \"twins\""
part = "</script><b>"
summary = "A </script><script>alert(1)</script> summary that is long enough"
[[exercise]]
id = "evil"
dir = "01_evil"
title = "<img src=x onerror=alert(1)>"
kind = "fix"
mode = "run"
level = 2
edit = ["evil.rs"]
concepts = ["Vec<T>", "\" onclick=\"x"]
docs = ["javascript:alert(1)", "https://example.com/?a=\"><b>"]
hints = ["a", "b"]
"#,
    );
    put(
        "exercises/01_evil_twins/01_evil/evil.rs",
        "// evil: Title\n//\n// A <b>bold</b> `</code><i>` text.\n//\n//     let x = \"<u>\";\n//\n// YOUR TASK: <s>do</s> it\nfn main() {}\n",
    );
    let site = Site { dir: folder("escape"), course: Course::load(&root).unwrap() };
    build(&site.course, &site.dir, "https://example.com/x/").unwrap();
    for (path, html) in site.pages() {
        for bad in [
            "<i>Evil",
            "<script>alert",
            "<img src=x",
            "</script><b>",
            "<b>bold",
            "<u>",
            "<s>do",
            "javascript:",
            "\" onclick=\"",
            "\"><b>",
            "x//",
        ] {
            assert!(!html.contains(bad), "{path} contains {bad}");
        }
    }
    let page = std::fs::read_to_string(site.dir.join("learn/evil-twins/index.html")).unwrap();
    assert!(page.contains("A &lt;b&gt;bold&lt;/b&gt;"));
    assert!(page.contains("rel=\"canonical\" href=\"https://example.com/x/learn"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_front_page_matches_the_course() {
    let names: Vec<&str> = KINDS.iter().map(|k| k.0).collect();
    assert_eq!(names, crate::course::KINDS);
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("exercises/Cargo.toml"))
            .unwrap();
    for name in CRATES.iter().flat_map(|c| c.1) {
        let listed =
            manifest.lines().any(|l| l.strip_prefix(name).is_some_and(|r| r.starts_with(" =")));
        assert!(listed, "{name} isn't a crate of the course");
    }
}

#[test]
fn the_logo_halves_add_up() {
    let ink = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
    assert_eq!(ink(&logo_half(true)) + ink(&logo_half(false)), ink(LOGO));
    assert_eq!(logo_half(true).lines().count(), LOGO.lines().count());
}

#[test]
fn links_get_readable_names() {
    let name = |u: &str| label(u);
    assert_eq!(
        name("https://doc.rust-lang.org/book/ch08-01-vectors.html"),
        "The Rust Book: vectors"
    );
    assert_eq!(
        name("https://doc.rust-lang.org/std/vec/struct.Vec.html#method.push"),
        "Standard library: Vec"
    );
    assert_eq!(name("https://docs.rs/tokio"), "docs.rs: tokio");
}
