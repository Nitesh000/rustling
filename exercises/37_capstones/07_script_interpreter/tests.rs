use script_interpreter::lexer::{Token, tokens};
use script_interpreter::{ScriptError, run};

const STEPS: u64 = 1_000_000;

#[track_caller]
fn prints(source: &str, want: &str) {
    let (output, result) = run(source, STEPS);
    assert_eq!(
        result,
        Ok(()),
        "script:\n{source}\noutput so far:\n{output}"
    );
    assert_eq!(output.trim_end(), want, "script:\n{source}");
}

#[track_caller]
fn fails(source: &str, line: usize, message: &str) {
    let (_, result) = run(source, STEPS);
    assert_eq!(
        result,
        Err(ScriptError {
            line,
            message: message.into()
        }),
        "script:\n{source}"
    );
}

fn lex(source: &str) -> Vec<Token> {
    tokens(source)
        .unwrap()
        .into_iter()
        .map(|(token, _)| token)
        .collect()
}

#[test]
fn lexer_splits_the_text() {
    use Token::*;
    let want = vec![
        Keyword("let"),
        Name("fnord_1".into()),
        Symbol("="),
        Number(1.5),
        Symbol("<="),
        Number(20.0),
        Symbol(";"),
        End,
    ];
    assert_eq!(lex("let fnord_1=1.5<=20; # comment = 1"), want);
    assert_eq!(
        lex("!a!=b==c"),
        [
            Symbol("!"),
            Name("a".into()),
            Symbol("!="),
            Name("b".into()),
            Symbol("=="),
            Name("c".into()),
            End
        ]
    );
    assert_eq!(
        lex(r#""a \"b\" \\ \n#" "größe""#),
        [Text("a \"b\" \\ \n#".into()), Text("größe".into()), End]
    );
    assert_eq!(lex(""), [End]);
}

#[test]
fn lexer_counts_lines() {
    let lines: Vec<_> = tokens("a # x\n\"b\nb\" c\r\n\nd")
        .unwrap()
        .into_iter()
        .map(|(_, line)| line)
        .collect();
    assert_eq!(
        lines,
        [1, 2, 3, 5, 5],
        "a text starts in line 2 and ends in line 3"
    );
}

#[test]
fn lexer_errors() {
    let err = |source: &str| tokens(source).map_err(|e| (e.line, e.message));
    assert_eq!(err("a\n b ?"), Err((2, "unexpected character '?'".into())));
    assert_eq!(err("\n\"abc\n\n"), Err((2, "text without end".into())));
    assert_eq!(err("\"abc\\"), Err((1, "text without end".into())));
    assert_eq!(err(r#""a\q""#), Err((1, r"unknown escape '\q'".into())));
}

#[test]
fn values_and_operators() {
    prints(
        "print 1, 2.50, \"a\", true, nil, fn() {};",
        "1 2.5 a true nil <function>",
    );
    prints(
        "print 1 + 2 * 3, (1 + 2) * 3, 10 - 3 - 2, 16 / 4 / 2, 7 % 4;",
        "7 9 5 2 3",
    );
    prints(
        "print -2 * -3, --4, !true, !nil, !0;",
        "6 4 false true false",
    );
    prints(
        "print 1 < 2 == true, 1 + 1 >= 2, 2 != 2, 1 < 1;",
        "true true false false",
    );
    prints(
        "print \"a\" + \"b\" == \"ab\", 1 == \"1\", nil == nil, nil == false;",
        "true false true false",
    );
    prints(
        "print true or false and false, false or 5, nil and 1;",
        "true 5 nil",
    );
    prints("print;", "");
}

#[test]
fn and_or_stop_early() {
    prints(
        "fn f() { print \"called\"; return true; }\nprint false and f(), true or f();\nprint true and f();",
        "false true\ncalled\ntrue",
    );
}

#[test]
fn blocks_have_their_own_variables() {
    prints(
        "let x = 1; if true { let x = 2; print x; } print x;",
        "2\n1",
    );
    prints("let x = 1; if true { x = 2; } print x;", "2");
    prints("let x = 1; let x = x + 1; print x;", "2");
    fails(
        "if true {\n let x = 1; }\nprint x;",
        3,
        "unknown variable 'x'",
    );
    fails("y = 1;", 1, "unknown variable 'y'");
}

#[test]
fn if_and_while() {
    let source = "fn size(n) { if n < 10 { return \"small\"; } else if n < 100 { return \"medium\"; } else { return \"big\"; } }
        print size(1), size(10), size(100);";
    prints(source, "small medium big");
    prints(
        "let i = 0; let sum = 0; while i < 10 { i = i + 1; sum = sum + i; } print sum;",
        "55",
    );
    prints(
        "fn first() { let i = 0; while true { i = i + 1; if i * i > 50 { return i; } } } print first();",
        "8",
    );
}

#[test]
fn functions_and_recursion() {
    prints(
        "fn fib(n) { if n < 2 { return n; } return fib(n - 1) + fib(n - 2); } print fib(15);",
        "610",
    );
    prints(
        "fn nothing() { 1 + 1; } print nothing(); fn empty() { return; } print empty();",
        "nil\nnil",
    );
    prints("print (fn(a, b) { return a - b; })(5, 3);", "2");
    prints("print 1; return; print 2;", "1");
}

#[test]
fn closures_keep_their_variables() {
    let source = "fn counter() { let n = 0; return fn() { n = n + 1; return n; }; }
        let a = counter(); let b = counter();
        a(); a();
        print a(), b();";
    prints(source, "3 1");
    prints(
        "fn add(a) { return fn(b) { return a + b; }; } print add(1)(2);",
        "3",
    );
    prints(
        "let x = \"outer\"; fn show() { print x; } fn test() { let x = \"inner\"; show(); } test();",
        "outer",
    );
    let source = "let f = nil; let i = 0; while i < 3 { let j = i; if i == 1 { f = fn() { return j; }; } i = i + 1; } print f();";
    prints(source, "1");
}

#[test]
fn parse_errors_name_the_line_and_nothing_runs() {
    fails("print 1;\nlet = 2;", 2, "expected a name, found '='");
    fails("print 1\nprint 2;", 2, "expected ';', found 'print'");
    fails("print (1;", 1, "expected ')', found ';'");
    fails("if true {", 1, "expected a value, found the end");
    fails("\n\n1 + ;", 3, "expected a value, found ';'");
    fails("f() = 1;", 1, "can't assign to this");
    fails("print 1,;", 1, "expected a value, found ';'");
    assert_eq!(
        run("print 1; print", STEPS).0,
        "",
        "the whole script is checked before the first line runs"
    );
}

#[test]
fn runtime_errors_name_the_line() {
    fails(
        "print 1 +\n\"a\";",
        1,
        "can't use '+' with a number and a text",
    );
    fails("let a = \"x\";\nprint -a;", 2, "can't use '-' with a text");
    fails(
        "print \"a\" < \"b\";",
        1,
        "can't use '<' with a text and a text",
    );
    fails("print 1 / 0;", 1, "division by zero");
    fails("print 1 % 0;", 1, "division by zero");
    fails("let f = 5;\n\nf();", 3, "can't call a number");
    fails(
        "fn f(a, b) {}\nf(1, 2, 3);",
        2,
        "expected 2 arguments, got 3",
    );
    let (output, result) = run("print \"before\"; print x; print \"after\";", STEPS);
    assert_eq!(
        (output.as_str(), result.is_err()),
        ("before\n", true),
        "the output before the error is kept"
    );
}

#[test]
fn hostile_scripts_end_with_an_error() {
    fails("while true {}", 1, "too many steps");
    fails("fn f() { return f(); }\nf();", 1, "too much recursion");
    fails(
        "fn f(n) { if n == 0 { return 0; } return 1 + f(n - 1); } f(100000);",
        1,
        "too much recursion",
    );
    let deep = |open: &str, close: &str| {
        format!("print {}1{};", open.repeat(100_000), close.repeat(100_000))
    };
    for source in [
        deep("(", ")"),
        deep("-", ""),
        deep("1+", ""),
        format!("let f = nil; f{};", "()".repeat(100_000)),
        "if true {".repeat(100_000),
        format!(
            "print {}1{};",
            "(".repeat(90),
            "+1)"
                .repeat(90)
                .replace("+1)", &format!("{})", "+1".repeat(90)))
        ),
    ] {
        let (_, result) = run(&source, STEPS);
        let message = result.expect_err("this must be refused").message;
        assert_eq!(message, "too deeply nested", "{}...", &source[..20]);
    }
}

#[test]
fn a_useful_depth_is_possible() {
    prints(
        "fn sum(n) { if n == 0 { return 0; } return n + sum(n - 1); } print sum(500);",
        "125250",
    );
    prints(
        &format!("print {}1{};", "(".repeat(50), ")".repeat(50)),
        "1",
    );
}
