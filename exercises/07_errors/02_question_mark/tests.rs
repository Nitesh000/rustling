use question_mark::{average, ending, minutes, sum_lines};

#[test]
fn sums() {
    assert_eq!(sum_lines("1\n 2 \n3\n"), Ok(6));
    assert_eq!(sum_lines(""), Ok(0));
}

#[test]
fn a_broken_line_is_an_error() {
    let error = "two".parse::<u32>().unwrap_err();
    assert_eq!(sum_lines("1\ntwo\n3"), Err(error), "the caller must learn that a line is broken");
}

#[test]
fn endings() {
    assert_eq!(ending("Photo.JPG").as_deref(), Some("jpg"));
    assert_eq!(ending("backup.tar.gz").as_deref(), Some("gz"));
    assert_eq!(ending("README"), None, "a name without a dot has no ending, and must not crash");
}

#[test]
fn times() {
    assert_eq!(minutes("12:45"), Ok(765));
    assert_eq!(minutes("00:00"), Ok(0));
    assert_eq!(minutes("23:59"), Ok(1439));
}

#[test]
fn broken_times_say_what_is_wrong() {
    assert_eq!(minutes("1245"), Err("no colon"));
    assert_eq!(minutes("noon:45"), Err("bad hours"));
    assert_eq!(minutes("24:00"), Err("bad hours"));
    assert_eq!(minutes("12:xx"), Err("bad minutes"));
    assert_eq!(minutes("12:60"), Err("bad minutes"));
}

#[test]
fn averages() {
    assert_eq!(average("1\n2\n6"), Ok(Some(3)));
    assert_eq!(average(""), Ok(None), "no numbers: nothing is broken, but there is no average");
    assert!(average("1\nx").is_err());
}
