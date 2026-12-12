use std::{collections::VecDeque, io::Read, os::fd::AsRawFd, time::Duration};

use crate::input::{Key, Parser, Reader, reader::Pollable};

pub struct Streamer<R: Read + AsRawFd> {
    reader: Reader<R>,
    inputs: VecDeque<u8>,
    buf: [u8; 256],
    parser: Parser,
}

impl<R: Read + AsRawFd> Streamer<R> {
    pub fn new(reader: Reader<R>) -> Self {
        Self {
            reader,
            inputs: VecDeque::with_capacity(1024),
            buf: [0u8; 256],
            parser: Parser::new(),
        }
    }
}

impl<R: Read + AsRawFd> Iterator for Streamer<R> {
    type Item = Key;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // parse remaining inputs
            while let Some(b) = self.inputs.pop_front() {
                if let Some(key) = self.parser.parse(Some(b)) {
                    return Some(key);
                }
            }

            // parser requires more input bytes to determine key sequence
            let timeout = match self.parser.incomplete() {
                true => Some(Duration::from_millis(25)),
                false => None,
            };

            let n = self.reader.poll(&mut self.buf, timeout).unwrap();

            match (n, timeout) {
                // timed out waiting for additional inputs after parsing escape/csi inputs
                (0, Some(_)) => {
                    return self.parser.parse(None);
                }
                // new input bytes read, fill inputs buffer to be parsed later
                (n, _) => {
                    self.inputs.extend(&self.buf[..n]);
                }
            }
        }
    }
}
