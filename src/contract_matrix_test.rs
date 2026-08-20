//! Deterministic boundary matrices shared by the synchronous and Tokio surfaces.

use crate::{Error, copy, read_to_end};

#[cfg(feature = "tokio")]
use crate::{test_support::block_on, tokio};

const MAX_MATRIX_BYTES: usize = 64;

#[test]
fn synchronous_read_matches_the_length_oracle() -> Result<(), Error> {
    for length in 0..=MAX_MATRIX_BYTES {
        let input = vec![b'x'; length];
        for maximum in 0..=MAX_MATRIX_BYTES {
            let limit = u64::try_from(maximum).unwrap_or(u64::MAX);
            let result = read_to_end(&input[..], limit);
            if length <= maximum {
                let output = result?;
                assert_eq!(output, input);
            } else {
                assert!(matches!(result, Err(Error::LimitExceeded(_))));
            }
        }
    }
    Ok(())
}

#[test]
fn synchronous_copy_matches_the_length_oracle() -> Result<(), Error> {
    for length in 0..=MAX_MATRIX_BYTES {
        let input = vec![b'x'; length];
        for maximum in 0..=MAX_MATRIX_BYTES {
            let limit = u64::try_from(maximum).unwrap_or(u64::MAX);
            let mut output = Vec::new();
            let result = copy(&input[..], &mut output, limit);
            if length <= maximum {
                assert_eq!(result?, u64::try_from(length).unwrap_or(u64::MAX));
                assert_eq!(output, input);
            } else {
                assert!(matches!(result, Err(Error::LimitExceeded(_))));
                assert_eq!(output.len(), maximum);
            }
        }
    }
    Ok(())
}

#[cfg(feature = "tokio")]
#[test]
fn tokio_read_matches_the_length_oracle() -> Result<(), Error> {
    for length in 0..=MAX_MATRIX_BYTES {
        let input = vec![b'x'; length];
        for maximum in 0..=MAX_MATRIX_BYTES {
            let limit = u64::try_from(maximum).unwrap_or(u64::MAX);
            let result = block_on(tokio::read_to_end(&input[..], limit));
            if length <= maximum {
                let output = result?;
                assert_eq!(output, input);
            } else {
                assert!(matches!(result, Err(Error::LimitExceeded(_))));
            }
        }
    }
    Ok(())
}

#[cfg(feature = "tokio")]
#[test]
fn tokio_copy_matches_the_length_oracle() -> Result<(), Error> {
    for length in 0..=MAX_MATRIX_BYTES {
        let input = vec![b'x'; length];
        for maximum in 0..=MAX_MATRIX_BYTES {
            let limit = u64::try_from(maximum).unwrap_or(u64::MAX);
            let mut output = Vec::new();
            let result = block_on(tokio::copy(&input[..], &mut output, limit));
            if length <= maximum {
                assert_eq!(result?, u64::try_from(length).unwrap_or(u64::MAX));
                assert_eq!(output, input);
            } else {
                assert!(matches!(result, Err(Error::LimitExceeded(_))));
                assert_eq!(output.len(), maximum);
            }
        }
    }
    Ok(())
}
