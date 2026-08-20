//! Byte-bounded terminal I/O primitives.
#![deny(missing_docs)]

mod budget;
mod buffer;

#[cfg(test)]
mod budget_test;
#[cfg(test)]
mod buffer_test;
