use visitors::{Expr, Visitor, columns, cost, lint, walk};

fn column(name: &str) -> Expr {
    Expr::Column(name.into())
}

fn text(text: &str) -> Expr {
    Expr::Text(text.into())
}

fn compare(left: Expr, op: &str, right: Expr) -> Expr {
    Expr::Compare { op: op.into(), left: Box::new(left), right: Box::new(right) }
}

fn call(name: &str, args: Vec<Expr>) -> Expr {
    Expr::Call { name: name.into(), args }
}

fn not(expr: Expr) -> Expr {
    Expr::Not(Box::new(expr))
}

/// NOT (age > 30 AND lower(city) = 'rome') OR length(lower(name)) > age
fn filter() -> Expr {
    Expr::Or(vec![
        not(Expr::And(vec![
            compare(column("age"), ">", Expr::Number(30)),
            compare(call("lower", vec![column("city")]), "=", text("rome")),
        ])),
        compare(call("length", vec![call("lower", vec![column("name")])]), ">", column("age")),
    ])
}

#[test]
fn walk_reaches_every_child_in_order() {
    struct Log(Vec<String>);
    impl Visitor for Log {
        fn visit(&mut self, expr: &Expr) {
            match expr {
                Expr::Column(s) | Expr::Text(s) => self.0.push(s.clone()),
                Expr::Number(n) => self.0.push(n.to_string()),
                _ => walk(self, expr),
            }
        }
    }
    let mut log = Log(Vec::new());
    log.visit(&filter());
    assert_eq!(log.0, ["age", "30", "city", "rome", "name", "age"]);
}

#[test]
fn walk_stays_at_the_children() {
    struct Count(u32);
    impl Visitor for Count {
        fn visit(&mut self, _expr: &Expr) {
            self.0 += 1;
        }
    }
    let mut count = Count(0);
    walk(&mut count, &filter());
    assert_eq!(count.0, 2, "walk visits the children. Whether to go deeper is the decision of the visitor");
}

#[test]
fn finds_all_columns() {
    let found: Vec<String> = columns(&filter()).into_iter().collect();
    assert_eq!(found, ["age", "city", "name"], "columns also hide in comparisons and in calls");
    assert!(columns(&Expr::Number(1)).is_empty());
}

#[test]
fn adds_up_the_cost() {
    assert_eq!(cost(&compare(call("lower", vec![column("city")]), "=", text("rome"))), 11);
    assert_eq!(cost(&filter()), 3 + 3 * 10, "3 comparisons and 3 calls, one of them inside of another");
    assert_eq!(cost(&column("a")), 0);
}

#[test]
fn a_clean_filter_has_no_problems() {
    assert!(lint(&filter()).is_empty());
    assert!(lint(&compare(column("city"), ">", text(""))).is_empty(), "only `=` is a problem");
}

#[test]
fn finds_problems_everywhere() {
    let filter = not(Expr::And(vec![
        compare(column("city"), "=", text("")),
        compare(call("trim", vec![call("lwoer", vec![column("name")])]), "=", text("")),
        Expr::Or(vec![compare(column("note"), "=", text(""))]),
    ]));
    assert_eq!(
        lint(&filter),
        [
            "compare city with NULL instead of ''",
            "unknown function trim",
            "unknown function lwoer",
            "compare note with NULL instead of ''",
        ]
    );
}
