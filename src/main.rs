use std::os::fd::AsRawFd;

pub mod input;
pub mod terminal;

fn main() {
    let stdin = std::io::stdin();
    // enable raw mode
    let _raw_guard = terminal::RawMode::enable(stdin.as_raw_fd());

    let r = input::Reader::new(stdin);
    let s = input::Streamer::new(r);

    for key in s {
        match key {
            input::Key::Char(c) => println!("{c}\r"),
            _ => (),
        }
    }
}
