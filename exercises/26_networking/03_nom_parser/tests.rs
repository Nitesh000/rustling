use nom_parser::{Sample, parse_line};

fn sample(name: &str, tags: &[(&str, &str)], value: f64, time: Option<u64>) -> Sample {
    let tags = tags.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Sample { name: name.into(), tags, value, time }
}

fn good(line: &str, expected: Sample) {
    assert_eq!(parse_line(line), Ok(expected), "{line}");
}

fn bad(line: &str, column: usize) {
    match parse_line(line) {
        Ok(s) => panic!("this line is wrong, but it gave {s:?}: {line:?}"),
        Err(e) => assert_eq!(e.column, column, "column of the error in {line:?}"),
    }
}

#[test]
fn a_complete_line() {
    good(
        r#"http.requests,method=GET,path="/a b" 12.5 1700000000"#,
        sample("http.requests", &[("method", "GET"), ("path", "/a b")], 12.5, Some(1_700_000_000)),
    );
}

#[test]
fn tags_and_time_can_be_missing() {
    good("cpu 1", sample("cpu", &[], 1.0, None));
    good("cpu 1 2", sample("cpu", &[], 1.0, Some(2)));
    good("cpu_2,host=a-1.b 0.5", sample("cpu_2", &[("host", "a-1.b")], 0.5, None));
}

#[test]
fn numbers() {
    good("t -3.25", sample("t", &[], -3.25, None));
    good("t 1e3", sample("t", &[], 1000.0, None));
}

#[test]
fn quoted_values() {
    good(r#"a,k="" 1"#, sample("a", &[("k", "")], 1.0, None));
    good(r#"a,k="x,y=z 1" 2"#, sample("a", &[("k", "x,y=z 1")], 2.0, None));
    good(r#"a,k="say \"hi\"",p="C:\\x\\" 1"#, sample("a", &[("k", "say \"hi\""), ("p", r"C:\x\")], 1.0, None));
    good(r#"a,k="Köln" 1"#, sample("a", &[("k", "Köln")], 1.0, None));
}

#[test]
fn wrong_names() {
    bad("", 1);
    bad("9lives 1", 1);
    bad("ä 1", 1);
}

#[test]
fn wrong_values_and_times() {
    bad("cpu", 4);
    bad("cpu ", 5);
    bad("cpu abc", 5);
    bad("cpu  1", 5);
    bad("cpu 1 x", 7);
    bad("cpu 1 -5", 7);
}

#[test]
fn nothing_may_follow() {
    bad("cpu 1 2 3", 8);
    bad("cpu 1 2\n", 8);
    bad("cpu 12abc", 7);
}

#[test]
fn wrong_tags() {
    bad("cpu, 1", 5);
    bad("cpu,host 1", 9);
    bad("cpu,host= 1", 10);
    bad("cpu,a=1,=2 1", 9);
    bad("cpu,a=b=c 1", 8);
}

#[test]
fn wrong_quotes() {
    bad(r#"cpu,a="b 1"#, 11); // the closing quote is missing
    bad(r#"cpu,a="b"c 1"#, 10);
    bad(r#"cpu,ö="b" 1"#, 5);
}
