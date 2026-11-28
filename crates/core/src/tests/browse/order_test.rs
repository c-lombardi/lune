use super::*;

/// No wildcard arm, so a new order doesn't compile until it's counted here.
fn order_count() -> usize {
    match Order::Catalog {
        Order::Catalog | Order::Year | Order::Added | Order::Played => 4,
    }
}

#[test]
fn all_has_every_order_once_in_declaration_order() {
    assert_eq!(Order::ALL.len(), order_count());
    for (i, order) in Order::ALL.into_iter().enumerate() {
        assert_eq!(order as usize, i);
    }
}
