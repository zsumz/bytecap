//! Scripted synchronous I/O used by sibling contract tests.

use std::{
    collections::VecDeque,
    io::{self, Read},
};

#[derive(Clone, Copy, Debug)]
pub(crate) enum ReadStep {
    Bytes(usize),
    Interrupted,
    Error(io::ErrorKind),
    Eof,
}

#[derive(Debug)]
pub(crate) struct ScriptedReader {
    input: Vec<u8>,
    position: usize,
    reads: usize,
    steps: VecDeque<ReadStep>,
}

impl ScriptedReader {
    pub(crate) fn new(input: &[u8], steps: impl IntoIterator<Item = ReadStep>) -> Self {
        Self {
            input: input.to_vec(),
            position: 0,
            reads: 0,
            steps: steps.into_iter().collect(),
        }
    }

    pub(crate) fn position(&self) -> usize {
        self.position
    }

    pub(crate) fn reads(&self) -> usize {
        self.reads
    }

    fn read_next(&mut self, output: &mut [u8]) -> io::Result<usize> {
        self.reads = self.reads.saturating_add(1);
        let step = self
            .steps
            .pop_front()
            .unwrap_or(ReadStep::Bytes(usize::MAX));
        match step {
            ReadStep::Bytes(maximum) => {
                let available = self.input.len().saturating_sub(self.position);
                let count = maximum.min(output.len()).min(available);
                let end = self.position.saturating_add(count);
                output[..count].copy_from_slice(&self.input[self.position..end]);
                self.position = end;
                Ok(count)
            }
            ReadStep::Interrupted => Err(io::Error::from(io::ErrorKind::Interrupted)),
            ReadStep::Error(kind) => Err(io::Error::from(kind)),
            ReadStep::Eof => Ok(0),
        }
    }
}

impl Read for ScriptedReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        self.read_next(output)
    }
}
