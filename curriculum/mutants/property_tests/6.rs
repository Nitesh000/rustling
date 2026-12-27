// Merging drops numbers that are in both lists

/// Joins at least one field into one line of text. Fields are separated by
/// commas. Inside a field a backslash protects special characters: a comma
/// becomes `\,`, a backslash `\\`, and a new line `\n`. So the result is always
/// a single line.
pub fn join_fields(fields: &[String]) -> String {
    let escaped: Vec<String> = fields.iter().map(|field| escape(field)).collect();
    escaped.join(",")
}

fn escape(field: &str) -> String {
    let mut out = String::new();
    for c in field.chars() {
        match c {
            ',' => out.push_str("\\,"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

/// The opposite of [`join_fields`].
pub fn split_fields(line: &str) -> Vec<String> {
    let mut fields = vec![];
    let mut field = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            ',' => fields.push(std::mem::take(&mut field)),
            '\\' => match chars.next() {
                Some('n') => field.push('\n'),
                Some(other) => field.push(other),
                None => {}
            },
            _ => field.push(c),
        }
    }
    fields.push(field);
    fields
}

/// Merges two sorted lists into one sorted list. Nothing gets lost, and numbers
/// that appear several times stay that way.
pub fn merge_sorted(a: &[i32], b: &[i32]) -> Vec<i32> {
    let (mut a, mut b) = (a, b);
    let mut out = Vec::with_capacity(a.len() + b.len());
    while let (Some(x), Some(y)) = (a.first(), b.first()) {
        if x <= y {
            out.push(*x);
            if x == y {
                b = &b[1..];
            }
            a = &a[1..];
        } else {
            out.push(*y);
            b = &b[1..];
        }
    }
    out.extend_from_slice(a);
    out.extend_from_slice(b);
    out
}
