// snapshots: Checking a whole page at once (one possible solution)

use snapshots::{Line, receipt};

/// Replaces the time after "Printed: " with `[time]`.
fn scrub(text: &str) -> String {
    // The label stays in the text, so the test notices if it goes missing.
    let (before, _) = text.split_once("Printed: ").expect("a receipt shows its time");
    format!("{before}Printed: [time]")
}

#[test]
fn a_full_receipt() {
    // Every line has a job: a count above 1, a count with two digits, cents
    // below 10, a name that is too long.
    let lines = [
        Line { name: "Bread", count: 1, cents: 320 },
        Line { name: "Yoghurt", count: 2, cents: 99 },
        Line { name: "Egg", count: 12, cents: 25 },
        Line { name: "Candy", count: 1, cents: 5 },
        Line { name: "Extra dark chocolate", count: 1, cents: 1049 },
    ];
    insta::assert_snapshot!(scrub(&receipt(&lines, 100)), @r"
    ====== CORNER  SHOP ======
     1 x Bread            3.20
     2 x Yoghurt          1.98
    12 x Egg              3.00
     1 x Candy            0.05
     1 x Extra dark cho  10.49
    Discount             -1.00
    TOTAL                17.72
    Printed: [time]
    ");
}

#[test]
fn no_discount_no_line() {
    let lines = [Line { name: "Bread", count: 1, cents: 320 }];
    insta::assert_snapshot!(scrub(&receipt(&lines, 0)), @r"
    ====== CORNER  SHOP ======
     1 x Bread            3.20
    TOTAL                 3.20
    Printed: [time]
    ");
}
