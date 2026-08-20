//! Tests for inclusive byte-budget arithmetic.

use crate::budget::Budget;

#[test]
fn zero_budget_starts_full() {
    let budget = Budget::new(0);
    assert!(budget.is_full());
    assert_eq!(budget.remaining(), 0);
    assert_eq!(budget.allowance(8), 0);
}

#[test]
fn consumption_is_checked_and_inclusive() {
    let mut budget = Budget::new(5);
    assert!(budget.consume(2).is_ok());
    assert_eq!(budget.consumed(), 2);
    assert_eq!(budget.allowance(8), 3);
    assert!(budget.consume(3).is_ok());
    assert!(budget.is_full());
    assert!(budget.consume(1).is_err());
    assert_eq!(budget.consumed(), 5);
}

#[test]
fn allowance_is_capped_by_the_destination_buffer() {
    let budget = Budget::new(u64::MAX);
    assert_eq!(budget.allowance(17), 17);
}
