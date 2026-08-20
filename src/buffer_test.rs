//! Tests for bounded in-memory buffer growth.

#[cfg(feature = "tokio")]
use std::collections::TryReserveError;

#[cfg(feature = "tokio")]
use crate::buffer::BUFFER_BYTES;
use crate::buffer::{BufferError, append_bounded};

#[test]
fn appends_without_changing_byte_order() {
    let mut output = Vec::new();
    assert!(append_bounded(&mut output, b"ab", 4).is_ok());
    assert!(append_bounded(&mut output, b"cd", 4).is_ok());
    assert_eq!(output, b"abcd");
}

#[test]
fn empty_append_needs_no_capacity() {
    let mut output = Vec::new();
    assert!(append_bounded(&mut output, b"", 0).is_ok());
    assert!(output.is_empty());
}

#[test]
fn append_refuses_to_cross_the_configured_limit() {
    let mut output = b"ab".to_vec();
    assert!(matches!(
        append_bounded(&mut output, b"cd", 3),
        Err(BufferError::Limit)
    ));
    assert_eq!(output, b"ab");
}

#[cfg(feature = "tokio")]
#[test]
fn heap_buffer_is_capped_by_the_active_limit() -> Result<(), TryReserveError> {
    assert!(crate::buffer::heap_buffer(0)?.is_empty());
    assert_eq!(crate::buffer::heap_buffer(3)?.len(), 3);
    assert_eq!(crate::buffer::heap_buffer(u64::MAX)?.len(), BUFFER_BYTES);
    Ok(())
}
