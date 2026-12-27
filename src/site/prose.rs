//! Turns the comment at the top of an exercise into HTML.

/// The explanation and the task of an exercise, as HTML.
#[derive(Debug, Default, PartialEq)]
pub struct Intro {
    pub idea: String,
    pub task: String,
}

/// Makes text safe in HTML, also inside quoted attributes.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Reads the comment at the top of a file. The title in its first line and the
/// commands at its end are left out, because the page shows them elsewhere.
pub fn intro(source: &str) -> Intro {
    let source = source.trim_start_matches('\u{feff}').trim_start();
    let mark = if source.starts_with('#') { "#" } else { "//" };
    let lines: Vec<&str> = source
        .lines()
        .map_while(|l| l.trim_start().strip_prefix(mark))
        .skip(1)
        .map(|l| l.strip_prefix(' ').unwrap_or(l).trim_end())
        .filter(|l| !l.starts_with("Check it:") && !l.starts_with("Stuck?"))
        .collect();
    let split = lines.iter().position(|l| l.starts_with("YOUR TASK")).unwrap_or(lines.len());
    let (idea, task) = lines.split_at(split);
    let mut task: Vec<String> = task.iter().map(|l| l.to_string()).collect();
    if let Some(first) = task.first_mut() {
        let rest = first["YOUR TASK".len()..].trim_start_matches(':').trim();
        let mut letters = rest.chars();
        *first =
            letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default();
    }
    Intro { idea: blocks(idea), task: blocks(&task) }
}

/// Paragraphs, lists and code blocks, in the style of plain Markdown.
fn blocks<S: AsRef<str>>(lines: &[S]) -> String {
    let lines: Vec<&str> = lines.iter().map(AsRef::as_ref).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.is_empty() {
            i += 1;
        } else if indent(line) >= 4 {
            // Code goes on until the next line that isn't indented.
            let mut end = i;
            while end < lines.len() && (lines[end].is_empty() || indent(lines[end]) >= 4) {
                end += 1;
            }
            let code: Vec<&str> = lines[i..end].iter().map(|l| l.get(4..).unwrap_or("")).collect();
            let code = code.join("\n");
            let code = code.trim_end();
            let html = if is_rust(code) { highlight(code) } else { escape(code) };
            out.push_str(&format!("<pre tabindex=\"0\"><code>{html}</code></pre>\n"));
            i = end;
        } else if let Some((ordered, _)) = bullet(line) {
            let tag = if ordered { "ol" } else { "ul" };
            out.push_str(&format!("<{tag}>\n"));
            while i < lines.len() {
                let Some((_, text)) = bullet(lines[i]).filter(|b| b.0 == ordered) else { break };
                let mut item = text.to_string();
                i += 1;
                while i < lines.len()
                    && !lines[i].is_empty()
                    && indent(lines[i]) > 0
                    && bullet(lines[i]).is_none()
                {
                    item.push(' ');
                    item.push_str(lines[i].trim());
                    i += 1;
                }
                out.push_str(&format!("<li>{}</li>\n", inline(&item)));
                // Blank lines between items don't end the list.
                let next = (i..lines.len()).find(|&n| !lines[n].is_empty());
                if let Some(n) = next.filter(|&n| bullet(lines[n]).is_some_and(|b| b.0 == ordered))
                {
                    i = n;
                }
            }
            out.push_str(&format!("</{tag}>\n"));
        } else {
            let mut text = line.trim().to_string();
            i += 1;
            while i < lines.len()
                && !lines[i].is_empty()
                && indent(lines[i]) < 4
                && bullet(lines[i]).is_none()
            {
                text.push(' ');
                text.push_str(lines[i].trim());
                i += 1;
            }
            out.push_str(&format!("<p>{}</p>\n", inline(&text)));
        }
    }
    out
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// The text of a list item, and whether its list is numbered.
fn bullet(line: &str) -> Option<(bool, &str)> {
    if indent(line) >= 4 {
        return None;
    }
    let line = line.trim_start();
    if let Some(text) = ["- ", "* ", "• "].iter().find_map(|m| line.strip_prefix(m)) {
        return Some((false, text.trim_start()));
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = line.get(digits..)?;
    let text = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))?;
    (1..=2).contains(&digits).then_some((true, text.trim_start()))
}

/// Escapes text and turns `code` between backticks into elements.
pub fn inline(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('`') {
        let Some((code, tail)) = after.split_once('`') else { break };
        out.push_str(&escape(before));
        out.push_str(&format!("<code>{}</code>", escape(code)));
        rest = tail;
    }
    out.push_str(&escape(rest));
    out
}

/// Expected output and shell commands are shown without colours.
fn is_rust(code: &str) -> bool {
    [";", "{", "::", "->", "=>", "fn ", "let ", "#[", "//", "&"].iter().any(|m| code.contains(m))
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union",
    "unsafe", "use", "where", "while",
];

/// Colours Rust code. Good enough for the short examples in the exercises: it
/// knows words, literals and comments, but not the grammar.
pub fn highlight(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    let mut after_fn = false;
    while let Some(c) = rest.chars().next() {
        let (class, len) = token(rest, c);
        let (text, tail) = rest.split_at(len);
        let class = if after_fn && class.is_empty() && is_word(c) { "f" } else { class };
        if !text.trim().is_empty() {
            after_fn = text == "fn";
        }
        if class.is_empty() {
            out.push_str(&escape(text));
        } else {
            out.push_str(&format!("<span class=\"{class}\">{}</span>", escape(text)));
        }
        rest = tail;
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The CSS class and the length in bytes of the token at the start of `s`.
fn token(s: &str, first: char) -> (&'static str, usize) {
    let word = s.find(|c| !is_word(c)).unwrap_or(s.len());
    if s.starts_with("//") {
        return ("c", s.find('\n').unwrap_or(s.len()));
    }
    if s.starts_with("/*") {
        return ("c", s.find("*/").map_or(s.len(), |n| n + 2));
    }
    // Raw strings: r"..." and r#"..."#, also with a b in front.
    let raw = s.strip_prefix('b').unwrap_or(s);
    if let Some(r) = raw.strip_prefix('r') {
        let hashes = r.len() - r.trim_start_matches('#').len();
        if r[hashes..].starts_with('"') {
            let start = s.len() - r.len() + hashes + 1;
            let close = format!("\"{}", "#".repeat(hashes));
            return ("s", s[start..].find(&close).map_or(s.len(), |n| start + n + close.len()));
        }
    }
    if first == '"' || s.starts_with("b\"") || s.starts_with("c\"") {
        let open = s.find('"').unwrap_or(0) + 1;
        return ("s", quoted(s, open, '"').unwrap_or(s.len()));
    }
    if first == '\'' {
        // 'a' is a character, 'a without the closing quote is a lifetime.
        let mut chars = s[1..].chars();
        let (a, b) = (chars.next(), chars.next());
        if a == Some('\\') || b == Some('\'') {
            return ("s", quoted(s, 1, '\'').unwrap_or(s.len()));
        }
        let len = s[1..].find(|c| !is_word(c)).unwrap_or(s.len() - 1);
        return if len == 0 { ("", 1) } else { ("l", len + 1) };
    }
    if first.is_ascii_digit() {
        let mut len = word;
        // 1.5, but neither 1..5 nor 1.max(2)
        let tail = &s[word..];
        if tail.starts_with('.') && tail[1..].starts_with(|c: char| c.is_ascii_digit()) {
            len += 1 + tail[1..].find(|c| !is_word(c)).unwrap_or(tail.len() - 1);
        }
        return ("n", len);
    }
    if word > 0 {
        let text = &s[..word];
        let tail = &s[word..];
        let class = if KEYWORDS.contains(&text) {
            "k"
        } else if tail.starts_with('!') && !tail.starts_with("!=") {
            return ("m", word + 1);
        } else if first.is_uppercase() || PRIMITIVES.contains(&text) {
            "t"
        } else if tail.starts_with('(') {
            "f"
        } else {
            ""
        };
        return (class, word);
    }
    if s.starts_with("#[") || s.starts_with("#![") {
        return ("m", s.find(']').map_or(s.len(), |n| n + 1));
    }
    ("", first.len_utf8())
}

const PRIMITIVES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize",
];

/// Where a literal ends that started just before `from`.
fn quoted(s: &str, from: usize, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (i, c) in s[from..].char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return Some(from + i + c.len_utf8()),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "\
// demo: Title
//
// A `Vec<T>` grows & shrinks:
//
//     let v: Vec<u8> = vec![1]; // <b>
//
//     v.len()
//
// - one, which
//   goes on
// - two
//
// YOUR TASK: print
//
//     Let's go <now>
//
// Check it:  cargo run -- check demo
// Stuck?     cargo run -- hint demo

fn main() {}
";

    #[test]
    fn splits_the_comment_into_idea_and_task() {
        let i = intro(SOURCE);
        assert!(
            i.idea.starts_with("<p>A <code>Vec&lt;T&gt;</code> grows &amp; shrinks:</p>"),
            "{}",
            i.idea
        );
        assert!(i.idea.contains("<li>one, which goes on</li>\n<li>two</li>"), "{}", i.idea);
        assert_eq!(i.idea.matches("<pre").count(), 1, "a blank line doesn't end a code block");
        assert!(i.task.starts_with("<p>Print</p>"), "{}", i.task);
        assert!(i.task.contains("&lt;now&gt;</code>"), "output isn't coloured: {}", i.task);
        for gone in ["Title", "Check it", "Stuck", "YOUR TASK", "fn main", "<b>"] {
            assert!(!i.idea.contains(gone) && !i.task.contains(gone), "{gone} is still there");
        }
    }

    #[test]
    fn reads_comments_of_config_files() {
        let i =
            intro("# ci: Title\n#\n# Steps run in order.\n#\n# YOUR TASK: add one.\nname: CI\n");
        assert_eq!(
            i,
            Intro { idea: "<p>Steps run in order.</p>\n".into(), task: "<p>Add one.</p>\n".into() }
        );
    }

    #[test]
    fn highlighting_keeps_the_text() {
        let code = "fn a<'x>(s: &'x str) -> char { let r = r#\"a\"b\"#; '\\'' } // é\nlet n = 1..5; x != y; 1.5; \"open";
        let html = highlight(code);
        let mut plain = String::new();
        let mut tag = false;
        for c in html.chars() {
            match c {
                '<' => tag = true,
                '>' => tag = false,
                c if !tag => plain.push(c),
                _ => {}
            }
        }
        assert_eq!(plain, escape(code));
        for part in [
            "<span class=\"l\">&#39;x</span>",
            "<span class=\"n\">1.5</span>",
            "<span class=\"f\">a</span>",
        ] {
            assert!(html.contains(part), "{part} in {html}");
        }
    }
}
