//! Byte-bounded terminal I/O primitives.
#![deny(missing_docs)]

mod budget;
mod buffer;
mod error;
mod io_contract;

pub use error::{Error, LimitExceeded};

#[cfg(test)]
mod budget_test;
#[cfg(test)]
mod buffer_test;
#[cfg(test)]
mod error_test;
#[cfg(test)]
mod io_contract_test;
