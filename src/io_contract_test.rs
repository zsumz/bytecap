//! Tests for the contract shared by synchronous and asynchronous operations.

use std::io;

use crate::{
    Error,
    budget::Budget,
    io_contract::{accept_read, invalid_write_count, observe_probe},
};

#[test]
fn probe_observation_distinguishes_eof_overflow_and_invalid_counts() {
    assert!(observe_probe(0, 7).is_ok());
    assert!(matches!(
        observe_probe(1, 7),
        Err(Error::LimitExceeded(limit)) if limit.max_bytes() == 7
    ));
    assert!(matches!(
        observe_probe(2, 7),
        Err(Error::Read(error)) if error.kind() == io::ErrorKind::InvalidData
    ));
}

#[test]
fn accepted_reads_cannot_exceed_the_offered_buffer_or_budget() {
    let mut budget = Budget::new(3);
    assert!(accept_read(&mut budget, 2, 2).is_ok());
    assert_eq!(budget.consumed(), 2);
    assert_eq!(
        accept_read(&mut budget, 2, 2)
            .err()
            .map(|error| error.kind()),
        Some(io::ErrorKind::InvalidData)
    );
    assert_eq!(budget.consumed(), 2);
}

#[test]
fn writer_overreporting_is_invalid_data() {
    assert_eq!(invalid_write_count(4, 3).kind(), io::ErrorKind::InvalidData);
}
