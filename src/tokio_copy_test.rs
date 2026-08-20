//! Contract tests for Tokio bounded copies.

use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
};

use ::tokio::io::AsyncWrite;

use crate::{
    Error,
    test_support::{ScriptedReader, ScriptedWriter, WriteStep, block_on},
    tokio,
};

#[test]
fn async_copy_handles_pending_interrupted_and_partial_writes() -> Result<(), Error> {
    let steps = [
        WriteStep::Pending,
        WriteStep::Interrupted,
        WriteStep::Bytes(1),
        WriteStep::Bytes(2),
        WriteStep::Bytes(usize::MAX),
    ];
    let mut writer = ScriptedWriter::new(steps);
    let copied = block_on(tokio::copy(&b"abcdef"[..], &mut writer, 6))?;
    assert_eq!(copied, 6);
    assert_eq!(writer.output(), b"abcdef");
    assert_eq!(writer.flushes(), 0);
    Ok(())
}

#[test]
fn async_copy_never_writes_the_probe_byte() {
    let mut reader = ScriptedReader::new(b"abcdef", []);
    let mut writer = ScriptedWriter::new([]);
    match block_on(tokio::copy(&mut reader, &mut writer, 3)) {
        Err(Error::LimitExceeded(limit)) => assert_eq!(limit.max_bytes(), 3),
        other => assert!(matches!(other, Err(Error::LimitExceeded(_)))),
    }
    assert_eq!(reader.position(), 4);
    assert_eq!(writer.output(), b"abc");
}

#[test]
fn async_copy_reports_write_zero() {
    let mut writer = ScriptedWriter::new([WriteStep::Bytes(1), WriteStep::Zero]);
    match block_on(tokio::copy(&b"abc"[..], &mut writer, 3)) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::WriteZero),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
    assert_eq!(writer.output(), b"a");
}

#[test]
fn async_copy_preserves_writer_error_kind() {
    let mut reader = ScriptedReader::new(b"abcd", []);
    let mut writer = ScriptedWriter::new([
        WriteStep::Bytes(2),
        WriteStep::Error(io::ErrorKind::BrokenPipe),
    ]);
    match block_on(tokio::copy(&mut reader, &mut writer, 4)) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::BrokenPipe),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
    assert_eq!(writer.output(), b"ab");
    assert_eq!(reader.position(), 4);
}

#[test]
fn async_copy_rejects_a_writer_that_overreports_progress() {
    #[derive(Debug)]
    struct OverReportingWriter;

    impl AsyncWrite for OverReportingWriter {
        fn poll_write(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            input: &[u8],
        ) -> Poll<io::Result<usize>> {
            Poll::Ready(Ok(input.len().saturating_add(1)))
        }

        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    match block_on(tokio::copy(&b"x"[..], OverReportingWriter, 1)) {
        Err(Error::Write(error)) => assert_eq!(error.kind(), io::ErrorKind::InvalidData),
        other => assert!(matches!(other, Err(Error::Write(_)))),
    }
}
