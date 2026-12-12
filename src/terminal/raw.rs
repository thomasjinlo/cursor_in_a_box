use std::os::fd::RawFd;

use termios::{self, TCSAFLUSH, Termios, cfmakeraw, tcsetattr};

pub struct RawMode {
    fd: RawFd,
    orig: Termios,
}

impl RawMode {
    pub fn enable(fd: RawFd) -> std::io::Result<Self> {
        let orig = Termios::from_fd(fd)?;
        let mut raw: Termios = orig;

        // enable raw mode!
        cfmakeraw(&mut raw);
        tcsetattr(fd, TCSAFLUSH, &raw)?;

        Ok(Self { fd, orig })
    }
}

impl Drop for RawMode {
    // automatically runs drop when RawMode goes out of scope
    // drop raw mode and go to canonical mode
    fn drop(&mut self) {
        let _ = tcsetattr(self.fd, TCSAFLUSH, &self.orig);
    }
}
