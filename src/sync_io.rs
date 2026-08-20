//! Synchronous terminal operations over `std::io` traits.

use std::io::{self, Read, Write};

use crate::{
    Error,
    budget::Budget,
    buffer::{BUFFER_BYTES, append_bounded},
    io_contract::{accept_read, buffer_error, invalid_write_count, observe_probe},
};

/// Reads a complete input into memory when it fits within `max_bytes`.
///
/// The limit is inclusive. When the input produces exactly `max_bytes`, this function performs one
/// additional one-byte read to establish EOF. On [`Error::LimitExceeded`], the reader has advanced
/// through at least `max_bytes + 1` bytes and the probe byte is discarded.
pub fn read_to_end<R>(reader: R, max_bytes: u64) -> Result<Vec<u8>, Error>
where
    R: Read,
{
    read_to_end_inner(reader, max_bytes)
}

/// Reads a complete UTF-8 input into memory when it fits within `max_bytes`.
///
/// The byte limit is enforced before UTF-8 validation, so oversized invalid input reports
/// [`Error::LimitExceeded`] rather than [`Error::InvalidUtf8`].
pub fn read_to_string<R>(reader: R, max_bytes: u64) -> Result<String, Error>
where
    R: Read,
{
    String::from_utf8(read_to_end_inner(reader, max_bytes)?).map_err(Error::InvalidUtf8)
}

/// Copies a complete input when it fits within `max_bytes`.
///
/// At most `max_bytes` are written, and the overflow probe byte is never written. The function
/// handles partial writes and retries interrupted I/O. It does not flush the writer. Any error may
/// leave a successfully written prefix in the destination, and a write error may leave the reader
/// ahead of that prefix by the remainder of the current bounded chunk.
pub fn copy<R, W>(mut reader: R, mut writer: W, max_bytes: u64) -> Result<u64, Error>
where
    R: Read,
    W: Write,
{
    let mut budget = Budget::new(max_bytes);
    let mut buffer = [0_u8; BUFFER_BYTES];

    loop {
        if budget.is_full() {
            verify_eof(&mut reader, max_bytes)?;
            return Ok(budget.consumed());
        }

        let offered = budget.allowance(buffer.len());
        let read =
            read_retrying_interrupted(&mut reader, &mut buffer[..offered]).map_err(Error::Read)?;
        if read == 0 {
            return Ok(budget.consumed());
        }
        accept_read(&mut budget, read, offered).map_err(Error::Read)?;
        write_all_retrying_interrupted(&mut writer, &buffer[..read]).map_err(Error::Write)?;
    }
}

fn read_to_end_inner<R>(mut reader: R, max_bytes: u64) -> Result<Vec<u8>, Error>
where
    R: Read,
{
    let mut budget = Budget::new(max_bytes);
    let mut output = Vec::new();
    let mut buffer = [0_u8; BUFFER_BYTES];

    loop {
        if budget.is_full() {
            verify_eof(&mut reader, max_bytes)?;
            return Ok(output);
        }

        let offered = budget.allowance(buffer.len());
        let read =
            read_retrying_interrupted(&mut reader, &mut buffer[..offered]).map_err(Error::Read)?;
        if read == 0 {
            return Ok(output);
        }
        accept_read(&mut budget, read, offered).map_err(Error::Read)?;
        append_bounded(&mut output, &buffer[..read], max_bytes).map_err(buffer_error)?;
    }
}

fn verify_eof<R>(reader: &mut R, max_bytes: u64) -> Result<(), Error>
where
    R: Read,
{
    let mut probe = [0_u8; 1];
    let read = read_retrying_interrupted(reader, &mut probe).map_err(Error::Read)?;
    observe_probe(read, max_bytes)
}

fn read_retrying_interrupted<R>(reader: &mut R, output: &mut [u8]) -> io::Result<usize>
where
    R: Read,
{
    loop {
        match reader.read(output) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            result => return result,
        }
    }
}

fn write_all_retrying_interrupted<W>(writer: &mut W, mut input: &[u8]) -> io::Result<()>
where
    W: Write,
{
    while !input.is_empty() {
        match writer.write(input) {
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
