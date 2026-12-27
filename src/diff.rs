//! A small line diff, for comparing your solution with ours.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line<'a> {
    Same(&'a str),
    /// Only in the first text.
    Old(&'a str),
    /// Only in the second text.
    New(&'a str),
    /// Equal lines that were left out.
    Skipped(usize),
}

/// Compares two texts, and keeps `context` equal lines around each change.
pub fn diff<'a>(a: &'a str, b: &'a str, context: usize) -> Vec<Line<'a>> {
    let (a, b): (Vec<_>, Vec<_>) =
        (a.lines().map(str::trim_end).collect(), b.lines().map(str::trim_end).collect());
    // len[i][j]: the longest common subsequence of a[i..] and b[j..]
    let mut len = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            len[i][j] =
                if a[i] == b[j] { len[i + 1][j + 1] + 1 } else { len[i + 1][j].max(len[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut all) = (0, 0, vec![]);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            all.push(Line::Same(a[i]));
            (i, j) = (i + 1, j + 1);
        } else if j == b.len() || i < a.len() && len[i + 1][j] >= len[i][j + 1] {
            all.push(Line::Old(a[i]));
            i += 1;
        } else {
            all.push(Line::New(b[j]));
            j += 1;
        }
    }
    let changed: Vec<usize> =
        (0..all.len()).filter(|&k| !matches!(all[k], Line::Same(_))).collect();
    let mut out = vec![];
    for (k, line) in all.into_iter().enumerate() {
        let near = changed.partition_point(|&c| c + context < k);
        if changed.get(near).is_some_and(|&c| c <= k + context) {
            out.push(line);
        } else if let Some(Line::Skipped(n)) = out.last_mut() {
            *n += 1;
        } else {
            out.push(Line::Skipped(1));
        }
    }
    out
}

/// The code without the comment block at the top, which holds the task.
pub fn without_intro(code: &str) -> &str {
    let mut rest = code;
    while let Some((line, tail)) = rest.split_once('\n') {
        let is_comment = line.starts_with("//") && !line.starts_with("///")
            || line.starts_with("# ")
            || line.trim() == "#";
        if !is_comment && !line.trim().is_empty() {
            break;
        }
        rest = tail;
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use Line::*;

    #[test]
    fn finds_changed_lines() {
        assert_eq!(diff("a\nb\nc", "a\nx\nc", 3), [Same("a"), Old("b"), New("x"), Same("c")]);
        assert_eq!(diff("", "a", 1), [New("a")]);
        assert_eq!(diff("a", "", 1), [Old("a")]);
        assert_eq!(diff("a\nb", "a\nb", 1), [Skipped(2)]);
    }

    #[test]
    fn leaves_out_what_is_far_away() {
        assert_eq!(
            diff("1\n2\n3\n4\n5", "1\n2\n3\n4\nX", 1),
            [Skipped(3), Same("4"), Old("5"), New("X")]
        );
        assert_eq!(
            diff("0\n1\n2\n3", "9\n1\n2\n3", 1),
            [Old("0"), New("9"), Same("1"), Skipped(2)]
        );
    }

    #[test]
    fn drops_the_task_comment() {
        assert_eq!(without_intro("// a: b\n//\n\n/// Doc\nfn x() {}\n"), "/// Doc\nfn x() {}\n");
        assert_eq!(without_intro("# a: b\n#\n[package]\n"), "[package]\n");
    }
}
