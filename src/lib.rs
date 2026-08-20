//! Byte-bounded terminal I/O that rejects oversized inputs instead of truncating them.
//!
//! Success proves that the reader reported EOF after producing no more than the configured
//! inclusive byte limit. When the limit is filled exactly, bytecap performs one additional read
//! into a one-byte buffer. EOF means the input fits; a byte means it is oversized. The probe byte
//! is consumed but never returned or written.
//!
//! The default build provides synchronous [`read_to_end`], [`read_to_string`], and [`copy`]
//! operations without runtime dependencies. Enable the `tokio` feature for matching asynchronous
//! operations in [`tokio`].
//!
//! # Example
//!
//! ```
//! let bytes = bytecap::read_to_end(&b"abc"[..], 3)?;
//! assert_eq!(bytes, b"abc");
//!
//! # Ok::<(), bytecap::Error>(())
//! ```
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
