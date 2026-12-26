// catch_bugs1: Your first bug hunt (one possible solution)

use catch_bugs1::ticket_price;

#[test]
fn children_are_free_until_twelve() {
    assert_eq!(ticket_price(0), 0);
    assert_eq!(ticket_price(11), 0);
    assert_eq!(ticket_price(12), 1200); // both sides of the edge
}

#[test]
fn seniors_pay_half_from_sixty_five() {
    assert_eq!(ticket_price(64), 1200);
    assert_eq!(ticket_price(65), 600);
}
