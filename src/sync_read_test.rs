//! Contract tests for synchronous in-memory reads.

use std::io::{self, Read};

use crate::{
    Error,
    buffer::BUFFER_BYTES,
    read_to_end, read_to_string,
    test_support::{ReadStep, ScriptedReader},
};

#[test]
fn accepts_empty_short_and_exact_inputs() -> Result<(), Error> {
    let cases: &[(&[u8], u64)] = &[(b"", 0), (b"a", 3), (b"abc", 3)];
    for &(input, limit) in cases {
        let output = read_to_end(input, limit)?;
        assert_eq!(output.as_slice(), input);
    }
    Ok(())
}

#[test]
fn zero_limit_rejects_nonempty_input_after_one_probe() {
    let mut reader = ScriptedReader::new(b"x", []);
    let result = read_to_end(&mut reader, 0);
    match result {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 0),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    assert_eq!(reader.position(), 1);
    assert_eq!(reader.reads(), 1);
}

#[test]
fn overflow_consumes_only_the_first_forbidden_byte() {
    let mut reader = ScriptedReader::new(b"abcdef", []);
    let result = read_to_end(&mut reader, 3);
    match result {
        Err(Error::LimitExceeded(limit)) => {
            assert_eq!(limit.max_bytes(), 3);
            assert_eq!(limit.minimum_observed_bytes(), 4);
        }
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    assert_eq!(reader.position(), 4);
}

#[test]
fn exact_limit_requires_a_real_eof_read() -> Result<(), Error> {
    let mut reader = ScriptedReader::new(b"abc", [ReadStep::Bytes(3), ReadStep::Eof]);
    let output = read_to_end(&mut reader, 3)?;
    assert_eq!(output.as_slice(), b"abc");
    assert_eq!(reader.reads(), 2);
    Ok(())
}

#[test]
fn interrupted_exact_limit_probe_is_retried() -> Result<(), Error> {
    let mut reader = ScriptedReader::new(
        b"abc",
        [ReadStep::Bytes(3), ReadStep::Interrupted, ReadStep::Eof],
    );
    let output = read_to_end(&mut reader, 3)?;
    assert_eq!(output.as_slice(), b"abc");
    assert_eq!(reader.reads(), 3);
    Ok(())
}

#[test]
fn interrupted_and_irregular_reads_are_retried() -> Result<(), Error> {
    let steps = [
        ReadStep::Interrupted,
        ReadStep::Bytes(1),
        ReadStep::Bytes(2),
        ReadStep::Interrupted,
        ReadStep::Bytes(2),
        ReadStep::Eof,
    ];
    let reader = ScriptedReader::new(b"abcde", steps);
    let output = read_to_end(reader, 8)?;
    assert_eq!(output.as_slice(), b"abcde");
    Ok(())
}

#[test]
fn probe_read_error_is_not_replaced_by_limit_exceeded() {
    let reader = ScriptedReader::new(
        b"abc",
        [ReadStep::Bytes(3), ReadStep::Error(io::ErrorKind::Other)],
    );
    match read_to_end(reader, 3) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::Other),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
}

#[test]
fn read_error_before_the_limit_preserves_its_kind_and_progress() {
    let mut reader = ScriptedReader::new(
        b"abcdef",
        [
            ReadStep::Bytes(2),
            ReadStep::Error(io::ErrorKind::ConnectionReset),
        ],
    );
    match read_to_end(&mut reader, 8) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::ConnectionReset),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
    assert_eq!(reader.position(), 2);
}

#[test]
fn size_is_enforced_before_utf8_validation() {
    let invalid = [0xff_u8, b'a'];
    match read_to_string(&invalid[..], 1) {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 1),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    match read_to_string(&invalid[..1], 1) {
        Err(Error::InvalidUtf8(_)) => {}
        other => assert!(matches!(other, Err(Error::InvalidUtf8(_)))),
    }
}

#[test]
fn maximum_limit_accepts_ordinary_finite_input() -> Result<(), Error> {
    let output = read_to_end(&b"small"[..], u64::MAX)?;
    assert_eq!(output.as_slice(), b"small");
    Ok(())
}

#[test]
fn internal_chunk_boundaries_preserve_the_inclusive_contract() -> Result<(), Error> {
    for length in [BUFFER_BYTES - 1, BUFFER_BYTES, BUFFER_BYTES + 1] {
        let input = vec![b'x'; length];
        let limit = u64::try_from(length).unwrap_or(u64::MAX);
        let output = read_to_end(&input[..], limit)?;
        assert_eq!(output.len(), length);
    }

    let oversized = vec![b'x'; BUFFER_BYTES + 1];
    let limit = u64::try_from(BUFFER_BYTES).unwrap_or(u64::MAX);
    assert!(matches!(
        read_to_end(&oversized[..], limit),
        Err(Error::LimitExceeded(_))
    ));
    Ok(())
}

#[test]
fn misbehaving_reader_count_is_rejected_before_buffer_access() {
    struct OverReportingReader;

    impl Read for OverReportingReader {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            Ok(output.len().saturating_add(1))
        }
    }

    match read_to_end(OverReportingReader, 1) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::InvalidData),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
}
