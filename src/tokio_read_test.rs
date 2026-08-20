//! Contract tests for Tokio in-memory reads.

use std::io;

use crate::{
    Error,
    buffer::BUFFER_BYTES,
    test_support::{ReadStep, ScriptedReader, block_on},
    tokio,
};

#[test]
fn async_read_accepts_exact_input_after_eof_probe() -> Result<(), Error> {
    let reader = ScriptedReader::new(b"abc", [ReadStep::Bytes(3), ReadStep::Eof]);
    let output = block_on(tokio::read_to_end(reader, 3))?;
    assert_eq!(output.as_slice(), b"abc");
    Ok(())
}

#[test]
fn async_exact_limit_probe_retries_pending_and_interrupted() -> Result<(), Error> {
    let mut reader = ScriptedReader::new(
        b"abc",
        [
            ReadStep::Bytes(3),
            ReadStep::Pending,
            ReadStep::Interrupted,
            ReadStep::Eof,
        ],
    );
    let output = block_on(tokio::read_to_end(&mut reader, 3))?;
    assert_eq!(output.as_slice(), b"abc");
    assert_eq!(reader.reads(), 4);
    Ok(())
}

#[test]
fn async_read_rejects_overflow_and_discards_probe() {
    let mut reader = ScriptedReader::new(b"abcdef", []);
    let result = block_on(tokio::read_to_end(&mut reader, 3));
    match result {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 3),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    assert_eq!(reader.position(), 4);
}

#[test]
fn async_read_survives_pending_interrupted_and_irregular_chunks() -> Result<(), Error> {
    let steps = [
        ReadStep::Pending,
        ReadStep::Interrupted,
        ReadStep::Bytes(1),
        ReadStep::Pending,
        ReadStep::Bytes(2),
        ReadStep::Eof,
    ];
    let reader = ScriptedReader::new(b"abc", steps);
    let output = block_on(tokio::read_to_end(reader, 8))?;
    assert_eq!(output.as_slice(), b"abc");
    Ok(())
}

#[test]
fn async_probe_error_has_read_error_precedence() {
    let reader = ScriptedReader::new(
        b"abc",
        [ReadStep::Bytes(3), ReadStep::Error(io::ErrorKind::TimedOut)],
    );
    match block_on(tokio::read_to_end(reader, 3)) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::TimedOut),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
}

#[test]
fn async_read_error_before_the_limit_preserves_its_kind_and_progress() {
    let mut reader = ScriptedReader::new(
        b"abcdef",
        [
            ReadStep::Bytes(2),
            ReadStep::Error(io::ErrorKind::ConnectionReset),
        ],
    );
    match block_on(tokio::read_to_end(&mut reader, 8)) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::ConnectionReset),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
    assert_eq!(reader.position(), 2);
}

#[test]
fn async_string_checks_size_before_utf8() {
    let reader = ScriptedReader::new(&[0xff, b'a'], []);
    match block_on(tokio::read_to_string(reader, 1)) {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 1),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
}

#[test]
fn async_string_reports_in_limit_invalid_utf8() {
    let reader = ScriptedReader::new(&[0xff], []);
    assert!(matches!(
        block_on(tokio::read_to_string(reader, 1)),
        Err(Error::InvalidUtf8(_))
    ));
}

#[test]
fn async_zero_limit_accepts_only_eof() -> Result<(), Error> {
    let empty = ScriptedReader::new(b"", []);
    let output = block_on(tokio::read_to_end(empty, 0))?;
    assert!(output.is_empty());

    let nonempty = ScriptedReader::new(b"x", []);
    assert!(matches!(
        block_on(tokio::read_to_end(nonempty, 0)),
        Err(Error::LimitExceeded(_))
    ));
    Ok(())
}

#[test]
fn async_read_crosses_the_internal_chunk_boundary() -> Result<(), Error> {
    let input = vec![b'x'; BUFFER_BYTES + 1];
    let limit = u64::try_from(input.len()).unwrap_or(u64::MAX);
    let output = block_on(tokio::read_to_end(&input[..], limit))?;
    assert_eq!(output.len(), input.len());
    Ok(())
}
