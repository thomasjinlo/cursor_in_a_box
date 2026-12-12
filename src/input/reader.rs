use std::{error, io::Read, os::fd::AsRawFd, time::Duration};

use mio::{Events, Interest, Poll, Token, unix::SourceFd};

pub struct Reader<R: Read + AsRawFd> {
    source: R,
    poll: Poll,
    events: Events,
    token: Token,
}

pub trait Pollable {
    fn poll(
        &mut self,
        buf: &mut [u8],
        timeout: Option<Duration>,
    ) -> Result<usize, Box<dyn error::Error>>;
}

impl<R: Read + AsRawFd> Reader<R> {
    pub fn new(source: R) -> Self {
        let poll = Poll::new().unwrap();
        let token = Token(0);
        let events = Events::with_capacity(1);
        let mut event_source = SourceFd(&source.as_raw_fd());

        // registers the source fd for read events
        poll.registry()
            .register(&mut event_source, token, Interest::READABLE)
            .unwrap();

        Self {
            source,
            poll,
            events,
            token,
        }
    }
}

impl<R: Read + AsRawFd> Pollable for Reader<R> {
    fn poll(
        &mut self,
        buf: &mut [u8],
        timeout: Option<Duration>,
    ) -> Result<usize, Box<dyn error::Error>> {
        self.poll.poll(&mut self.events, timeout).unwrap();

        for event in &self.events {
            // bytes are available to read in the input buffer
            if event.token() == self.token && event.is_readable() {
                let n = self.source.read(buf).unwrap();
                return Ok(n);
            }
        }

        Ok(0)
    }
}
