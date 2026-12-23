# Bare-bones Neovim-style editor in Rust

**Assumes** you have raw mode, the input state machine and the piece tree.

**Verified** behavior comes from running Neovim 0.13.0 with `--clean`. Everything labeled **Choice** is my recommendation, not Neovim behavior.

## 1. Scope

| Area | Build |
|---|---|
| Modes | Normal, Insert, Command line (`:` `/` `?`) |
| Motions | `h j k l` `w b e` `0 ^ $` `gg G`, counts |
| Operators | `d c y` + motion, `dd cc yy` |
| Normal edits | `x D C r J p P u Ctrl-r` |
| Enter insert | `i a I A o O` |
| Insert keys | text, `Enter`, `Tab`, `Backspace`, `Delete`, `Esc` |
| Search | `/ ? n N` |
| Commands | `:w [path]` `:q` `:q!` `:wq` |

**Left out:** visual mode, `.` repeat, macros, named registers, text objects, `f/t`, splits, multiple files, syntax highlighting, plugins, config.

## 2. Core state

```rust
struct Editor {
    buf: PieceTree,
    cursor: Position,     // line + byte offset in line
    want_col: usize,      // display column that j/k aim for
    mode: Mode,
    register: Register,   // text + linewise flag
    undo: Vec<Change>,
    redo: Vec<Change>,
    view: Viewport,       // top line, left column
    path: Option<PathBuf>,
    saved_at: ChangeId,   // tells you if the buffer is modified
}
```

One key flows like this: **key → state machine → command → resolve range → edit buffer → fix cursor → scroll → draw**.

**Choice:** only one function edits the buffer. It records undo, so no command can skip it.

### What the piece tree must provide

- `insert(offset, text)` and `delete(range)`
- `line_count()` and `line(n)`
- Offset ↔ (line, column) conversion

## 3. Behavior

### Cursor

- Normal mode: the cursor sits **on** a character. It can't go past the last one. On an empty line it sits at column 0.
- Insert mode: it can sit one past the last character.
- `Esc` from insert moves it left one, unless it is at column 0.
- `j k` keep the **display** column (`want_col`), even across shorter lines and tabs.
- `$` sets `want_col` to "end of line", so `j k` stay at each line's end.
- `h l` stop at line edges.

### Motion types

This decides what an operator removes ([motion docs](https://neovim.io/doc/user/motion/)).

| Type | Motions | Operator affects |
|---|---|---|
| Exclusive | `h l w b 0 ^` | Up to, not including, the target |
| Inclusive | `e $` | Including the target |
| Linewise | `j k gg G` | Whole lines |

A **word** is a run of letters, digits and `_`, or a run of other non-blank characters. An empty line counts as a word for `w` and `b`, but `e` skips it.

### Special cases

- `cw` on a word changes to the word's end and keeps the trailing space ([change docs](https://neovim.io/doc/user/change/)).
- `dw` on the last word of a line does not join the next line.
- `dw` on an empty line removes that line.
- `cc` keeps the indent.
- `o O Enter` copy the indent. If you type nothing and press `Esc`, the copied indent is removed.
- `J` replaces the line break and the next line's indent with one space.
- `u` treats a whole insert session as one change. So do `3x`, and `cw` plus the typed text.
- `d c x` fill the register, not only `y`.

### Test cases (verified)

`[x]` marks the cursor. `⏎` separates lines.

| Start | Keys | Result |
|---|---|---|
| `foo [b]ar baz` | `dw` | `foo [b]az` |
| `foo bar [b]az` | `dw` | `foo bar[ ]` |
| `[f]oo.bar` | `cwX Esc` | `[X].bar` |
| `[f]oo bar baz` | `de` | `[ ]bar baz` |
| `foo [b]ar baz` | `D` | `foo[ ]` |
| `foo bar ba[z]` | `x` | `foo bar b[a]` |
| `foo[ ]bar` | `i Esc` | `fo[o] bar` |
| `[f]oo bar` | `xp` | `o[f]o bar` |
| `foo [b]ar baz` | `ywP` | `foo bar[ ]bar baz` |
| `[a]b⏎cd` | `2yy G p` | `ab⏎cd⏎[a]b⏎cd` |
| `[a].⏎  b` | `J` | `a.[ ]b` |
| `[a]bc⏎de` | `$ j x` | `abc⏎[d]` |
| `    ab[c]d` | `i Enter Esc` | `    ab⏎   [ ]cd` |
| `[f]oo bar baz` | `3x u` | `[f]oo bar baz` |
| `[f]oo bar baz` | `xx u` | `[o]o bar baz` |

### Registers and paste

| Register holds | `p` | `P` | Cursor lands on |
|---|---|---|---|
| Characters (one line) | After cursor | Before cursor | Last pasted character |
| Lines | Below | Above | First non-blank of first pasted line |

### Search and commands

- Search wraps around the file and is case-sensitive by default.
- A failed search leaves the cursor where it was.
- **Choice:** match plain text first. Neovim uses patterns; add regex later.
- `:q` with unsaved changes must refuse. Neovim shows `E37: No write since last change`.
- `Esc` cancels the command line.

## 4. Drawing

Draw one full frame after each handled event, including resize. No timer is needed.

### What a frame is

A frame is **one complete picture of the screen**: every text row, the status line, the command line and the cursor, all from the same editor state.

- The terminal has no idea what a frame is. It just receives bytes: move, clear, print.
- In `draw.rs`, a frame is that batch of bytes, from "begin sync" to "end sync". It isn't stored anywhere.
- Handle a key, update the state, then build the next frame. Don't draw from inside editing commands.
- If you add diffing later, the frame becomes a grid of cells that you keep and compare with the previous one.

```text
ESC[?2026h          begin sync
ESC[?25l            hide cursor
ESC[1;1H ESC[2K …   row 1: move, clear, print
…                   every other row
ESC[1;8H ESC[?25h   place and show cursor
ESC[?2026l          end sync
```

**Buffer the whole frame.** Rust's `stdout` has a small buffer, so a large frame goes out in pieces even if you flush only once. In a 200×60 test, one frame took 15 writes. Wrapped in `BufWriter::with_capacity(1 << 16, io::stdout())`, it took 1. Raise the capacity if your frames exceed 64 KB.

### Screen layout

| Rows | Content |
|---|---|
| `0 .. height-2` | Text. Rows past the end of the file show `~` |
| `height-2` | Status line |
| `height-1` | Command line and messages |

### Frame order

1. Read the terminal size. Stop if there is no room for text.
2. Find the cursor's **display column**.
3. Scroll so the cursor is visible.
4. Queue: begin sync, hide cursor.
5. For each text row: move, clear the row, print the visible slice.
6. Draw the status and command lines.
7. Queue: cursor shape and position, show cursor, end sync.
8. Flush **once**.

Scroll **before** printing rows, or the frame lags one key behind.

### Three coordinates

| Coordinate | Meaning | How to get it |
|---|---|---|
| Byte offset | Position in the line's text | Your cursor |
| Display column | Cells from the line's start | Add up cell widths up to that byte |
| Screen x | Cell on the terminal | Display column − `left` |

Screen y is `cursor line − top`. All the Unicode trouble is in the first conversion.

### Cell widths

| Character | Draw | Cells |
|---|---|---|
| Normal | Itself | 1 |
| CJK, most emoji | Itself | 2 |
| Combining mark | With its base letter | 0 extra |
| Tab | Spaces to the next multiple of 8 | 1 to 8 |
| ASCII control | `^A` style | 2 |
| C1 control (U+0080 to U+009F) | `<9b>` style | 4 |

**Never print file text raw.** A file containing escape sequences could take over the screen.

Use one function for widths, and call it from drawing, `j k` and scrolling. If they disagree, the cursor drifts.

### Scrolling

Move the view as little as possible (`first` is `top` or `left`, `len` is the text height or width):

```text
if pos < first            -> first = pos
if pos >= first + len     -> first = pos - len + 1
otherwise                 -> unchanged
```

- Vertically, `pos` is the cursor line.
- Horizontally, first fit the character's **last** cell, then the cursor's cell. A wide character is then never cut under the cursor.
- With wrapping off, `left` applies to every row.
- This matches Neovim with `--clean` and `nowrap`: no scroll margin.

### Edge cases (checked in Neovim)

| Case | What shows |
|---|---|
| Normal mode, cursor on a tab | Cursor on the tab's **last** cell |
| Cursor on a wide character | Cursor on its first cell |
| Wide character cut by the left edge | `<` in the visible half |
| Wide character cut by the right edge | `>` in the visible half |

**Choice:** in Insert mode, put the cursor on a tab's first cell. In command-line mode, put it after the typed command.

### Flicker

- Queue everything into a large buffer and write once. `queue!` waits for `flush`, while `execute!` flushes every time ([crossterm](https://docs.rs/crossterm)).
- Hide the cursor while painting ([kilo](https://viewsourcecode.org/snaptoken/kilo/03.rawInputAndOutput.html)).
- Clear row by row, not the whole screen.
- Wrap the frame in [synchronized output](https://github.com/contour-terminal/vt-extensions/blob/master/synchronized-output.md), so supporting terminals show it all at once.

### Speed

- Fetch only the visible lines from the piece tree.
- Redraw every visible row at first. It is simple and hard to get wrong.
- If it feels slow (over SSH, say), keep the previous frame and write only what changed. [Ratatui does this](https://ratatui.rs/concepts/rendering/under-the-hood) cell by cell.
- Very long lines cost the most, because widths are counted from the line's start.

`draw.rs` has a working version of this section.

## 5. Traps

**Text**
- Bytes, characters and screen cells are three different counts. Never mix them.
- **Choice:** move the cursor by grapheme cluster ([unicode-segmentation](https://docs.rs/unicode-segmentation)).
- [unicode-width](https://docs.rs/unicode-width/) follows Unicode rules, so a terminal may disagree. Expand tabs yourself (Neovim's default tab stop is 8).

**Line endings**
- Neovim keeps CRLF when a file uses it throughout. A file with mixed endings opens as LF, keeping the stray `\r`.
- Neovim adds a missing final newline on save.
- **Choice:** store only `\n` in the tree, remember the file's style, convert on save. This avoids edits splitting a CRLF pair, which [VS Code's team](https://code.visualstudio.com/blogs/2018/03/23/text-buffer-reimplementation) found hard to handle.
- An empty buffer still shows one line.

**Saving (Choice)**
1. Resolve symlinks, so you don't replace the link itself.
2. Write a temp file in the **same directory**. [`rename`](https://doc.rust-lang.org/beta/std/fs/fn.rename.html) fails across mount points.
3. Copy the original permissions.
4. Call `sync_all`, then `rename` over the target.
5. Clear the modified flag only if every step worked.

**Terminal**
- On Windows, handle only `KeyEventKind::Press`, or keys [fire twice](https://ratatui.github.io/ratatui-website/faq/duplicate-key-events-windows.html).
- Restore the terminal on panic too.
- Restore the cursor shape on exit.
- **Choice:** scroll long lines sideways. Neovim wraps by default, but wrapping is much more work.

## 6. Build order

| Stage | Build | Done when |
|---|---|---|
| 1 | Open, draw, scroll, `:q` | A file larger than the screen scrolls correctly |
| 2 | `h j k l 0 ^ $ gg G` | Cursor is right on empty, short, tabbed and wide-character lines |
| 3 | Insert mode, `:w` | Open and save without edits keeps CRLF files identical |
| 4 | Undo/redo | Undoing everything restores the original text |
| 5 | `w b e`, counts | Word tests pass on punctuation and empty lines |
| 6 | Operators, registers, paste | All test cases above pass |
| 7 | `r J C D`, search | Wrap-around and failed searches behave |

## 7. Testing

- **Buffer:** apply thousands of random inserts and deletes to both your piece tree and a `String`. Compare text and line count after each one. `proptest` suits this.
- **Editor:** write tests as `(start text, cursor, keys) → (text, cursor)`, with no terminal involved.
- **New behavior:** try it in `nvim --clean` first, then copy the result into a test.
