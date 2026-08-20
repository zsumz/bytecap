//! Shared validation for the synchronous and asynchronous I/O state machines.

use std::io;

use crate::{
    Error, LimitExceeded,
    budget::{Budget, BudgetViolation},
    buffer::BufferError,
};

pub(crate) fn accept_read(budget: &mut Budget, read: usize, offered: usize) -> io::Result<()> {
    if read > offered {
        return Err(invalid_read_count(read, offered));
    }
    budget.consume(read).map_err(invalid_budget)
}

pub(crate) fn observe_probe(read: usize, max_bytes: u64) -> Result<(), Error> {
    match read {
        0 => Ok(()),
        1 => Err(LimitExceeded::new(max_bytes).into()),
        count => Err(Error::Read(invalid_read_count(count, 1))),
    }
}

pub(crate) fn buffer_error(error: BufferError) -> Error {
    match error {
        BufferError::Allocation(error) => Error::Allocation(error),
        BufferError::Limit => Error::Read(io::Error::new(
            io::ErrorKind::InvalidData,
            "accepted bytes exceeded the configured output limit",
        )),
    }
}

pub(crate) fn invalid_read_count(read: usize, offered: usize) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("reader reported {read} bytes after receiving a {offered}-byte buffer"),
    )
}

pub(crate) fn invalid_write_count(written: usize, offered: usize) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("writer reported {written} bytes after receiving {offered} bytes"),
    )
}

fn invalid_budget(_: BudgetViolation) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "reader exceeded the active byte budget",
    )
}
