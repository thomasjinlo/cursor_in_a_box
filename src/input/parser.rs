/**
 * This is currently a work in progress. See todos for work remaining.
 *
 * TODO: Remaining work I can think of right now...
 * 1. add tests
 * 2. parse other CSIs
 * 3. parse control keys
 */
pub struct Parser {
    state: State,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            state: State::Ground,
        }
    }

    pub fn parse(&mut self, b: Option<u8>) -> Option<Key> {
        let (next_state, maybe_key) = step(self.state, b);
        self.state = next_state;
        maybe_key
    }

    pub fn incomplete(&self) -> bool {
        self.state != State::Ground && self.state != State::Exit
    }
}

// compiler warnings about new without default,
// sounds like we need default behavior when constructor doesn't require args
impl Default for Parser {
    fn default() -> Self {
        Parser::new()
    }
}

/**
 * This state machine was inspired by Paul Williams's
 * DEC/ANSI compatible parser https://vt100.net/emu/dec_ansi_parser
 *
 * control sequence reference
 * https://sources.debian.org/data/main/x/xterm/312-2/ctlseqs.txt
 */
fn step(s: State, b: Option<u8>) -> (State, Option<Key>) {
    match (s, b) {
        (State::Ground, Some(ESC)) => (State::Escape, None),
        (State::Ground, Some(0x03)) => (State::Ground, Some(Key::CtrlC)),
        (State::Ground, Some(c)) => (State::Ground, Some(Key::Char(c as char))),
        (State::Escape, Some(OPEN_BRACKET)) => (State::Csi, None),
        // this is when escape key is pressed and not part of some sequence like up arrow
        (State::Escape, None) => (State::Ground, Some(Key::Esc)),
        (State::Csi, Some(0x41)) => (State::Ground, Some(Key::UpArrow)),
        (State::Csi, Some(0x42)) => (State::Ground, Some(Key::DownArrow)),
        (State::Csi, Some(0x43)) => (State::Ground, Some(Key::RightArrow)),
        (State::Csi, Some(0x44)) => (State::Ground, Some(Key::LeftArrow)),
        (s, _) => (s, None), // bad input - discard byte and remain in state
    }
}

pub enum Key {
    Char(char),
    UpArrow,
    DownArrow,
    LeftArrow,
    RightArrow,
    CtrlC,
    Esc,
}

const ESC: u8 = 0x1b;
const OPEN_BRACKET: u8 = 0x5b;

#[derive(PartialEq, Clone, Copy)]
enum State {
    Ground,
    Escape,
    Csi,
    Exit,
}
