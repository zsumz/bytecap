//! Tests for typed limit and operation errors.

use std::error::Error as StdError;

use crate::{Error, LimitExceeded};

#[test]
fn limit_error_reports_inclusive_boundary() {
    let limit = LimitExceeded::new(12);
    assert_eq!(limit.max_bytes(), 12);
    assert_eq!(limit.minimum_observed_bytes(), 13);
    assert_eq!(
        limit.to_string(),
        "input exceeds the inclusive limit of 12 bytes"
    );
}

#[test]
fn maximum_limit_reports_observation_without_overflow() {
    let limit = LimitExceeded::new(u64::MAX);
    assert_eq!(limit.minimum_observed_bytes(), u128::from(u64::MAX) + 1);
}

#[test]
fn operation_error_exposes_limit_details_and_source() {
    let error = Error::from(LimitExceeded::new(7));
    assert!(error.is_limit_exceeded());
    assert_eq!(
        error.limit_exceeded().map(|limit| limit.max_bytes()),
        Some(7)
    );
    assert!(error.source().is_some());
}
