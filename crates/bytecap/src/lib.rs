//! Byte-bounded terminal I/O primitives.
#![deny(missing_docs)]

mod budget;
mod buffer;
mod error;
mod io_contract;
mod sync_io;

pub use error::{Error, LimitExceeded};
pub use sync_io::{copy, read_to_end, read_to_string};

#[cfg(test)]
mod budget_test;
#[cfg(test)]
mod buffer_test;
#[cfg(test)]
mod error_test;
#[cfg(test)]
mod io_contract_test;
#[cfg(test)]
mod sync_copy_test;
#[cfg(test)]
mod sync_read_test;
#[cfg(test)]
mod test_support;
