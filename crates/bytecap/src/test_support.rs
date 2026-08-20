//! Scripted synchronous I/O used by sibling contract tests.

use std::{
    collections::VecDeque,
    io::{self, Read, Write},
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

#[derive(Clone, Copy, Debug)]
pub(crate) enum WriteStep {
    Bytes(usize),
    Interrupted,
    Error(io::ErrorKind),
    Zero,
}

#[derive(Debug, Default)]
pub(crate) struct ScriptedWriter {
    output: Vec<u8>,
    flushes: usize,
    steps: VecDeque<WriteStep>,
}

impl ScriptedWriter {
    pub(crate) fn new(steps: impl IntoIterator<Item = WriteStep>) -> Self {
        Self {
            output: Vec::new(),
            flushes: 0,
            steps: steps.into_iter().collect(),
        }
    }

    pub(crate) fn output(&self) -> &[u8] {
        &self.output
    }

    pub(crate) fn flushes(&self) -> usize {
        self.flushes
    }

    fn write_next(&mut self, input: &[u8]) -> io::Result<usize> {
        let step = self
            .steps
            .pop_front()
            .unwrap_or(WriteStep::Bytes(usize::MAX));
        match step {
            WriteStep::Bytes(maximum) => {
                let count = maximum.min(input.len());
                self.output.extend_from_slice(&input[..count]);
                Ok(count)
            }
            WriteStep::Interrupted => Err(io::Error::from(io::ErrorKind::Interrupted)),
            WriteStep::Error(kind) => Err(io::Error::from(kind)),
            WriteStep::Zero => Ok(0),
        }
    }
}

impl Write for ScriptedWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        self.write_next(input)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushes = self.flushes.saturating_add(1);
        Ok(())
    }
}
