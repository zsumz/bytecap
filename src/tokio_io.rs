//! Tokio terminal operations implemented directly over core asynchronous I/O traits.

use std::{future::poll_fn, io, pin::Pin, task::Poll};

use ::tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::{
    Error,
    budget::Budget,
    buffer::{append_bounded, heap_buffer},
    io_contract::{accept_read, buffer_error, invalid_write_count, observe_probe},
};

/// Reads a complete asynchronous input into memory when it fits within `max_bytes`.
///
/// The inclusive limit and one-byte EOF probe match [`crate::read_to_end`]. No Tokio runtime handle
/// is required; the returned future is driven by the caller's executor. Dropping the future may
/// leave a borrowed reader advanced by bytes already consumed.
pub async fn read_to_end<R>(reader: R, max_bytes: u64) -> Result<Vec<u8>, Error>
where
    R: AsyncRead + Unpin,
{
    read_to_end_inner(reader, max_bytes).await
}

/// Reads a complete asynchronous UTF-8 input when it fits within `max_bytes`.
///
/// The byte limit is enforced before UTF-8 validation. Dropping the future may leave a borrowed
/// reader advanced by bytes already consumed.
pub async fn read_to_string<R>(reader: R, max_bytes: u64) -> Result<String, Error>
where
    R: AsyncRead + Unpin,
{
    String::from_utf8(read_to_end_inner(reader, max_bytes).await?).map_err(Error::InvalidUtf8)
}

/// Copies a complete asynchronous input when it fits within `max_bytes`.
///
/// At most `max_bytes` are written and the overflow probe byte is never written. Partial writes and
/// interrupted I/O are handled. The writer is not flushed or shut down. An error may leave a
/// successfully written prefix, and a write error may leave the reader ahead of that prefix by the
/// remainder of the current bounded chunk. Dropping the future may preserve the same partial
/// progress on borrowed I/O values.
pub async fn copy<R, W>(mut reader: R, mut writer: W, max_bytes: u64) -> Result<u64, Error>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut budget = Budget::new(max_bytes);
    let mut buffer = heap_buffer(max_bytes).map_err(Error::Allocation)?;

    loop {
        if budget.is_full() {
            verify_eof(&mut reader, max_bytes).await?;
            return Ok(budget.consumed());
        }

        let offered = budget.allowance(buffer.len());
        let read = read_retrying_interrupted(&mut reader, &mut buffer[..offered])
            .await
            .map_err(Error::Read)?;
        if read == 0 {
            return Ok(budget.consumed());
        }
        accept_read(&mut budget, read, offered).map_err(Error::Read)?;
        write_all_retrying_interrupted(&mut writer, &buffer[..read])
            .await
            .map_err(Error::Write)?;
    }
}

async fn read_to_end_inner<R>(mut reader: R, max_bytes: u64) -> Result<Vec<u8>, Error>
where
    R: AsyncRead + Unpin,
{
    let mut budget = Budget::new(max_bytes);
    let mut output = Vec::new();
    let mut buffer = heap_buffer(max_bytes).map_err(Error::Allocation)?;

    loop {
        if budget.is_full() {
            verify_eof(&mut reader, max_bytes).await?;
            return Ok(output);
        }

        let offered = budget.allowance(buffer.len());
        let read = read_retrying_interrupted(&mut reader, &mut buffer[..offered])
            .await
            .map_err(Error::Read)?;
        if read == 0 {
            return Ok(output);
        }
        accept_read(&mut budget, read, offered).map_err(Error::Read)?;
        append_bounded(&mut output, &buffer[..read], max_bytes).map_err(buffer_error)?;
    }
}

async fn verify_eof<R>(reader: &mut R, max_bytes: u64) -> Result<(), Error>
where
    R: AsyncRead + Unpin,
{
    let mut probe = [0_u8; 1];
    let read = read_retrying_interrupted(reader, &mut probe)
        .await
        .map_err(Error::Read)?;
    observe_probe(read, max_bytes)
}

async fn read_retrying_interrupted<R>(reader: &mut R, output: &mut [u8]) -> io::Result<usize>
where
    R: AsyncRead + Unpin,
{
    loop {
        let result = poll_fn(|context| {
            let mut buffer = ReadBuf::new(&mut *output);
            match Pin::new(&mut *reader).poll_read(context, &mut buffer) {
                Poll::Ready(Ok(())) => Poll::Ready(Ok(buffer.filled().len())),
                Poll::Ready(Err(error)) => Poll::Ready(Err(error)),
                Poll::Pending => Poll::Pending,
            }
        })
        .await;
        match result {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            other => return other,
        }
    }
}

async fn write_all_retrying_interrupted<W>(writer: &mut W, mut input: &[u8]) -> io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    while !input.is_empty() {
        let result = poll_fn(|context| Pin::new(&mut *writer).poll_write(context, input)).await;
        match result {
            Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
            Ok(written) if written > input.len() => {
                return Err(invalid_write_count(written, input.len()));
            }
            Ok(written) => input = &input[written..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
