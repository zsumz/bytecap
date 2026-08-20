//! Byte-bounded terminal I/O primitives.
#![deny(missing_docs)]

mod budget;
mod buffer;
mod error;
mod io_contract;
mod sync_io;

#[cfg(feature = "tokio")]
mod tokio_io;

#[cfg(feature = "tokio")]
pub mod tokio;

pub use error::{Error, LimitExceeded};
pub use sync_io::{copy, read_to_end, read_to_string};

#[cfg(test)]
mod budget_test;
#[cfg(test)]
mod buffer_test;
#[cfg(test)]
mod contract_matrix_test;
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
#[cfg(all(test, feature = "tokio"))]
mod tokio_copy_test;
#[cfg(all(test, feature = "tokio"))]
mod tokio_read_test;
