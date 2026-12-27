/// The code blocks in the documentation of one function: (words after ```, code).
fn examples(function: &str) -> Vec<(String, String)> {
    let source = include_str!("doc_tests.rs");
    let end = source.find(&format!("pub fn {function}(")).expect("keep the functions");
    let mut docs: Vec<&str> = source[..end]
        .lines()
        .rev()
        .take_while(|line| line.starts_with("//") || line.starts_with("#["))
        .filter_map(|line| line.strip_prefix("///"))
        .collect();
    docs.reverse();

    let mut found = vec![];
    let mut lines = docs.into_iter();
    while let Some(line) = lines.next() {
        if let Some(words) = line.trim().strip_prefix("```") {
            let code: Vec<&str> = lines.by_ref().take_while(|l| !l.trim().starts_with("```")).collect();
            found.push((words.to_string(), code.join("\n")));
        }
    }
    found
}

#[test]
fn every_function_has_an_example_that_checks_something() {
    for function in ["parse_reading", "celsius", "average"] {
        let checks = examples(function).iter().any(|(words, code)| {
            code.contains("assert") && code.contains(function) && !words.contains("ignore")
        });
        assert!(checks, "`{function}` needs an example that calls it and has an `assert`");
    }
}

#[test]
fn parse_reading_shows_the_question_mark() {
    let all = examples("parse_reading");
    assert!(
        all.iter().any(|(_, code)| code.contains(")?;")),
        "people copy examples. Show them `?` and not `unwrap()`",
    );
}

#[test]
fn average_documents_its_panic() {
    let all = examples("average");
    assert!(
        all.iter().any(|(words, code)| words.contains("should_panic") && code.contains("average(")),
        "the example of the panic should be marked, so that it is checked too",
    );
}
