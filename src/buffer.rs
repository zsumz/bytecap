//! Bounded output-buffer growth for in-memory operations.

use std::collections::TryReserveError;

pub(crate) const BUFFER_BYTES: usize = 8 * 1024;

#[derive(Debug)]
pub(crate) enum BufferError {
    Allocation(TryReserveError),
    Limit,
}

pub(crate) fn append_bounded(
    output: &mut Vec<u8>,
    bytes: &[u8],
    max_bytes: u64,
) -> Result<(), BufferError> {
    let maximum = usize::try_from(max_bytes).unwrap_or(usize::MAX);
    let required = output
        .len()
        .checked_add(bytes.len())
        .ok_or(BufferError::Limit)?;
    if required > maximum {
        return Err(BufferError::Limit);
    }
    if required > output.capacity() {
        let grown = if output.capacity() == 0 {
            BUFFER_BYTES
        } else {
            output.capacity().saturating_mul(2)
        };
        let target = required.max(grown).min(maximum);
        output
            .try_reserve_exact(target.saturating_sub(output.len()))
            .map_err(BufferError::Allocation)?;
    }
    output.extend_from_slice(bytes);
    Ok(())
}

#[cfg(feature = "tokio")]
pub(crate) fn heap_buffer(max_bytes: u64) -> Result<Vec<u8>, TryReserveError> {
    let length = usize::try_from(max_bytes)
        .unwrap_or(usize::MAX)
        .min(BUFFER_BYTES);
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(length)?;
    buffer.resize(length, 0);
    Ok(buffer)
}
