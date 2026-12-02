use std::{io::{Read, Result, Stdout, Write}, os::fd::{AsRawFd, RawFd}};

use termios::{self, TCSAFLUSH, Termios, cfmakeraw, tcsetattr};

struct RawMode {
    fd: RawFd,
    orig: Termios,
}

impl RawMode {
    fn enable(fd: RawFd) -> std::io::Result<Self> {
        let orig = Termios::from_fd(fd)?;
        let mut raw: Termios = orig;

        // enable raw mode
        cfmakeraw(&mut raw);
        tcsetattr(fd, TCSAFLUSH, &raw)?;
        Ok(Self { fd, orig })
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = tcsetattr(self.fd, TCSAFLUSH, &self.orig);
    }
}

struct Box {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    dirty: bool,
}

impl Box {
    fn render(&mut self, out: &mut Stdout) -> Result<()> {
        // if dirty do nothing
        if !self.dirty {
            return Ok(());
        }

        // TODO: this should be moved to a central location
        // it'll override any previous writes in the new render
        out.write_all(b"\x1b[2J")?;

        // draw a rect - unicode chars ┌ ─ ┐ │ └ ┘
        // draw top border
        write!(out, "\x1b[{};{}H┌{}┐", self.x, self.y, "─".repeat(self.width - 2))?;

        // draw sides
        for i in 1..=self.height {
            write!(out, "\x1b[{};{}H│\x1b[{};{}H│", self.x + i, self.y, self.x + i, self.y + self.width - 1)?;
        }

        // draw bottom border
        write!(out, "\x1b[{};{}H└{}┘", self.x + self.height, self.y, "─".repeat(self.width - 2))?;
        self.dirty = false;
        Ok(())
    }

    fn follow(&mut self, c: &Cursor) {
        // cursor moves below box
        if c.x >= self.x + self.height {
            self.x += 1;
            self.dirty = true;
        }

        // cursor moves above box
        if c.x <= self.x {
            self.x -= 1;
            self.dirty = true;
        }

        // if cursor moves outside the right
        if c.y >= self.y + self.width - 1 {
            self.y += 1;
            self.dirty = true;
        }

        // if cursor moves outside the left
        if c.y <= self.y {
            self.y -= 1;
            self.dirty = true;
        }
    }
}

struct Cursor {
    x: usize,
    y: usize,
    dirty: bool,
}

impl Cursor {
    fn render(&mut self, out: &mut Stdout) -> Result<()> {
        // if dirty, do nothing
        if !self.dirty {
            return Ok(());
        }

        // move cursor to location
        write!(out, "\x1b[{};{}H", self.x, self.y)?;
        self.dirty = false;
        Ok(())
    }

    fn update(&mut self, x: i8, y: i8) {
        // TODO: fix the hardcoded boundaries to using libc::winsize
        // TODO: compress duplication
        if x < 0 && self.x > 2 {
            self.x -= 1;
            self.dirty = true;
        }
        if x > 0 && self.x < 40 {
            self.x += 1;
            self.dirty = true;
        }
        if y < 0 && self.y > 2 {
            self.y -= 1;
            self.dirty = true;
        }
        if y > 0 && self.y < 80 {
            self.y += 1;
            self.dirty = true;
        }
    }
}

fn main() -> Result<()> {
    let mut stdin = std::io::stdin();
    let _raw = RawMode::enable(stdin.as_raw_fd())?;

    // box state
    // let (mut box_x, mut box_y, box_width, box_height) = (0, 0, 50, 15); 

    // init components
    let mut b = Box { x: 1, y: 1, width: 50, height: 15, dirty: true };
    let mut c = Cursor { x: 2, y: 2, dirty: true };

    let mut out = std::io::stdout();

    // clear the screen
    out.write_all(b"\x1b[2J")?;

    // render box + cursor
    b.render(&mut out)?;
    c.render(&mut out)?;
    out.flush()?;

    let mut buf = [0u8;1];
    loop {
        stdin.read_exact(&mut buf)?;
        match buf[0] {
            3 => {
                println!("read: {:?} ({:?})\r", buf[0], buf[0] as char);
                break;
            },

            // uses vim bindings
            107 => { // k == up arrow
                c.update(-1, 0);
                b.follow(&c);
            },
            104 => { // h == left arrow
                c.update(0, -1);
                b.follow(&c);
            },
            108 => { // l == right arrow
                c.update(0, 1);
                b.follow(&c);
            },
            106 => { // j == down arrow
                c.update(1, 0);
                b.follow(&c);
            },
            key => {
                println!("read: {key} ({:?})\r", key as char);
                continue;
            }
        }
        b.render(&mut out)?;
        c.render(&mut out)?;
        out.flush()?;
    }
    Ok(())
}
