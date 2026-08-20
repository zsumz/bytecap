//! Inclusive byte-budget state shared by synchronous and asynchronous operations.

#[derive(Clone, Copy, Debug)]
pub(crate) struct Budget {
    max: u64,
    consumed: u64,
}

impl Budget {
    pub(crate) const fn new(max: u64) -> Self {
        Self { max, consumed: 0 }
    }

    pub(crate) const fn consumed(self) -> u64 {
        self.consumed
    }

    pub(crate) const fn is_full(self) -> bool {
        self.consumed == self.max
    }

    pub(crate) const fn remaining(self) -> u64 {
        self.max - self.consumed
    }

    pub(crate) fn allowance(self, buffer_len: usize) -> usize {
        usize::try_from(self.remaining())
            .unwrap_or(usize::MAX)
            .min(buffer_len)
    }

    pub(crate) fn consume(&mut self, bytes: usize) -> Result<(), BudgetViolation> {
        let bytes = u64::try_from(bytes).map_err(|_| BudgetViolation)?;
        let consumed = self.consumed.checked_add(bytes).ok_or(BudgetViolation)?;
        if consumed > self.max {
            return Err(BudgetViolation);
        }
        self.consumed = consumed;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BudgetViolation;
