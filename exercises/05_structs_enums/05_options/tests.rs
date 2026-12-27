use options::{first_free, middle_initial, seat_label};

#[test]
fn finds_the_first_free_seat() {
    assert_eq!(first_free(&[true, true, false, false]), Some(2));
    assert_eq!(first_free(&[false]), Some(0), "index 0 is a real answer, not \"nothing\"");
}

#[test]
fn no_free_seat() {
    assert_eq!(first_free(&[true, true]), None);
    assert_eq!(first_free(&[]), None, "a room without seats has no free seat");
}

#[test]
fn labels_count_from_one() {
    assert_eq!(seat_label(&[false, true]), "seat 1");
    assert_eq!(seat_label(&[true, true, false]), "seat 3");
}

#[test]
fn label_when_sold_out() {
    assert_eq!(seat_label(&[true]), "sold out");
    assert_eq!(seat_label(&[]), "sold out");
}

#[test]
fn initial_of_a_middle_name() {
    assert_eq!(middle_initial(Some("Maria")), Some('M'));
    assert_eq!(middle_initial(Some("Émile")), Some('É'));
}

#[test]
fn no_middle_name() {
    assert_eq!(middle_initial(None), None);
    assert_eq!(middle_initial(Some("")), None, "an empty text has no first letter and must not crash");
}
