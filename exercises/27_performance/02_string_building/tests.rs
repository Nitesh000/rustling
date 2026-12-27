mod counter;

use counter::count;
use string_building::{Sale, to_csv};

fn sale(id: u32, product: &str, cents: u64) -> Sale {
    Sale { id, product: product.to_string(), cents }
}

#[test]
fn the_text_stays_the_same() {
    let sales = [sale(1, "Tea", 350), sale(2, "Cup, blue", 1205), sale(3, "5\" plate", 7)];
    assert_eq!(to_csv(&sales), "id,product,price\n1,Tea,3.50\n2,\"Cup, blue\",12.05\n3,\"5\"\" plate\",0.07\n");
}

#[test]
fn special_texts() {
    assert_eq!(to_csv(&[]), "id,product,price\n");
    assert_eq!(to_csv(&[sale(1, "", 0)]), "id,product,price\n1,,0.00\n");
    assert_eq!(to_csv(&[sale(1, "\"", 100)]), "id,product,price\n1,\"\"\"\",1.00\n");
    assert_eq!(to_csv(&[sale(1, "a\nb\"é\"", 100)]), "id,product,price\n1,\"a\nb\"\"é\"\"\",1.00\n");
}

#[test]
fn two_thousand_rows_need_few_allocations() {
    let sales: Vec<Sale> = (0..2000).map(|n| sale(n, if n % 3 == 0 { "Pan, \"big\"" } else { "Tea" }, 995)).collect();
    let (text, work) = count(|| to_csv(&sales));

    assert_eq!(text.lines().count(), 2001);
    assert!(
        work.allocations <= 25,
        "{} allocations for 2000 rows. One buffer that doubles needs about 15, so something still allocates in every row",
        work.allocations
    );
    assert!(
        work.bytes <= text.len() * 10,
        "asked for {} bytes to write {}: a new buffer for the same text over and over",
        work.bytes,
        text.len()
    );
}
