//! Contract tests for synchronous bounded copies.

use std::io::{self, Write};

use crate::{
    Error, copy,
    test_support::{ReadStep, ScriptedReader, ScriptedWriter, WriteStep},
};

#[test]
fn copies_short_and_exact_inputs_without_flushing() -> Result<(), Error> {
    let mut writer = ScriptedWriter::new([]);
    let copied = copy(&b"abc"[..], &mut writer, 3)?;
    assert_eq!(copied, 3);
    assert_eq!(writer.output(), b"abc");
    assert_eq!(writer.flushes(), 0);
    Ok(())
}

#[test]
fn overflow_probe_is_never_written() {
    let mut reader = ScriptedReader::new(b"abcdef", []);
    let mut writer = ScriptedWriter::new([]);
    match copy(&mut reader, &mut writer, 3) {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 3),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    assert_eq!(writer.output(), b"abc");
    assert_eq!(reader.position(), 4);
}

#[test]
fn partial_and_interrupted_writes_are_completed() -> Result<(), Error> {
    let steps = [
        WriteStep::Interrupted,
        WriteStep::Bytes(1),
        WriteStep::Bytes(2),
        WriteStep::Bytes(usize::MAX),
    ];
    let mut writer = ScriptedWriter::new(steps);
    let copied = copy(&b"abcdef"[..], &mut writer, 6)?;
    assert_eq!(copied, 6);
    assert_eq!(writer.output(), b"abcdef");
    Ok(())
}

#[test]
fn interrupted_reads_are_retried_during_copy() -> Result<(), Error> {
    let reader = ScriptedReader::new(
        b"abc",
        [ReadStep::Interrupted, ReadStep::Bytes(3), ReadStep::Eof],
    );
    let mut writer = ScriptedWriter::new([]);
    let copied = copy(reader, &mut writer, 4)?;
    assert_eq!(copied, 3);
    assert_eq!(writer.output(), b"abc");
    Ok(())
}

#[test]
fn write_zero_is_reported_with_the_written_prefix_intact() {
    let mut writer = ScriptedWriter::new([WriteStep::Bytes(1), WriteStep::Zero]);
    match copy(&b"abc"[..], &mut writer, 3) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::WriteZero),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
    assert_eq!(writer.output(), b"a");
}

#[test]
fn writer_error_is_not_reclassified() {
    let mut reader = ScriptedReader::new(b"abcd", []);
    let mut writer = ScriptedWriter::new([
        WriteStep::Bytes(2),
        WriteStep::Error(io::ErrorKind::BrokenPipe),
    ]);
    match copy(&mut reader, &mut writer, 4) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::BrokenPipe),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
    assert_eq!(writer.output(), b"ab");
    assert_eq!(reader.position(), 4);
}

#[test]
fn probe_error_leaves_the_complete_allowed_prefix() {
    let reader = ScriptedReader::new(
        b"abc",
        [
            ReadStep::Bytes(3),
            ReadStep::Error(io::ErrorKind::ConnectionReset),
        ],
    );
    let mut writer = ScriptedWriter::new([]);
    match copy(reader, &mut writer, 3) {
        Err(Error::Read(error)) => assert_eq!(error.kind(), io::ErrorKind::ConnectionReset),
        other => assert!(matches!(other, Err(Error::Read(_)))),
    }
    assert_eq!(writer.output(), b"abc");
}

#[test]
fn misbehaving_writer_count_is_rejected() {
    struct OverReportingWriter;

    impl Write for OverReportingWriter {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            Ok(input.len().saturating_add(1))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    match copy(&b"x"[..], OverReportingWriter, 1) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::InvalidData),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
}
