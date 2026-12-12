# Terminal Raw Mode Key Sequences

**Disclaimer:** Tables below were generated with help of AI

When a terminal is set to **raw mode** via `termios`, each key or key combination sends one or more raw bytes. The table below documents the most common keys and their corresponding escape sequences.

## Key Reference Table

| Key | String | Hex | Decimal |
|:---|:---|:---|:---|
| **Printable** | `' '` – `'~'` | `20`–`7E` | `32`–`126` |
| **A–Z** | `A` – `Z` | `41`–`5A` | `65`–`90` |
| **a–z** | `a` – `z` | `61`–`7A` | `97`–`122` |
| **0–9** | `0` – `9` | `30`–`39` | `48`–`57` |
| **Exclamation** | `!` | `21` | `33` |
| **Double quote** | `"` | `22` | `34` |
| **Hash** | `#` | `23` | `35` |
| **Dollar** | `$` | `24` | `36` |
| **Percent** | `%` | `25` | `37` |
| **Ampersand** | `&` | `26` | `38` |
| **Single quote** | `'` | `27` | `39` |
| **Left paren** | `(` | `28` | `40` |
| **Right paren** | `)` | `29` | `41` |
| **Asterisk** | `*` | `2A` | `42` |
| **Plus** | `+` | `2B` | `43` |
| **Comma** | `,` | `2C` | `44` |
| **Hyphen** | `-` | `2D` | `45` |
| **Period** | `.` | `2E` | `46` |
| **Slash** | `/` | `2F` | `47` |
| **Colon** | `:` | `3A` | `58` |
| **Semicolon** | `;` | `3B` | `59` |
| **Less than** | `<` | `3C` | `60` |
| **Equals** | `=` | `3D` | `61` |
| **Greater than** | `>` | `3E` | `62` |
| **Question** | `?` | `3F` | `63` |
| **At sign** | `@` | `40` | `64` |
| **Left bracket** | `[` | `5B` | `91` |
| **Backslash** | `\` | `5C` | `92` |
| **Right bracket** | `]` | `5D` | `93` |
| **Caret** | `^` | `5E` | `94` |
| **Underscore** | `_` | `5F` | `95` |
| **Backtick** | `` ` `` | `60` | `96` |
| **Left brace** | `{` | `7B` | `123` |
| **Pipe** | `\|` | `7C` | `124` |
| **Right brace** | `}` | `7D` | `125` |
| **Tilde** | `~` | `7E` | `126` |
| **Enter** | `"\r"` | `0D` | `13` |
| **Backspace** | `"\x7f"` | `7F` | `127` |
| **Backspace (alt)** | `"\x08"` | `08` | `8` |
| **Tab** | `"\t"` | `09` | `9` |
| **Ctrl-A** | `"\x01"` | `01` | `1` |
| **Ctrl-B** | `"\x02"` | `02` | `2` |
| **Ctrl-C** | `"\x03"` | `03` | `3` |
| **Ctrl-D** | `"\x04"` | `04` | `4` |
| **Ctrl-E** | `"\x05"` | `05` | `5` |
| **Ctrl-F** | `"\x06"` | `06` | `6` |
| **Ctrl-G** | `"\x07"` | `07` | `7` |
| **Ctrl-H** | `"\x08"` | `08` | `8` |
| **Ctrl-I** | `"\x09"` | `09` | `9` |
| **Ctrl-J** | `"\x0A"` | `0A` | `10` |
| **Ctrl-K** | `"\x0B"` | `0B` | `11` |
| **Ctrl-L** | `"\x0C"` | `0C` | `12` |
| **Ctrl-M** | `"\x0D"` | `0D` | `13` |
| **Ctrl-N** | `"\x0E"` | `0E` | `14` |
| **Ctrl-O** | `"\x0F"` | `0F` | `15` |
| **Ctrl-P** | `"\x10"` | `10` | `16` |
| **Ctrl-Q** | `"\x11"` | `11` | `17` |
| **Ctrl-R** | `"\x12"` | `12` | `18` |
| **Ctrl-S** | `"\x13"` | `13` | `19` |
| **Ctrl-T** | `"\x14"` | `14` | `20` |
| **Ctrl-U** | `"\x15"` | `15` | `21` |
| **Ctrl-V** | `"\x16"` | `16` | `22` |
| **Ctrl-W** | `"\x17"` | `17` | `23` |
| **Ctrl-X** | `"\x18"` | `18` | `24` |
| **Ctrl-Y** | `"\x19"` | `19` | `25` |
| **Ctrl-Z** | `"\x1A"` | `1A` | `26` |
| **Ctrl-S** | `"\x13"` | `13` | `19` |
| **Esc** | `"\x1b"` | `1B` | `27` |

## Cursor Movement

| Key | String | Hex | Decimal |
|:---|:---|:---|:---|
| **Up** | `"\x1b[A"` | `1B 5B 41` | `27 91 65` |
| **Down** | `"\x1b[B"` | `1B 5B 42` | `27 91 66` |
| **Right** | `"\x1b[C"` | `1B 5B 43` | `27 91 67` |
| **Left** | `"\x1b[D"` | `1B 5B 44` | `27 91 68` |
| **Up (alt)** | `"\x1bOA"` | `1B 4F 41` | `27 79 65` |
| **Down (alt)** | `"\x1bOB"` | `1B 4F 42` | `27 79 66` |
| **Right (alt)** | `"\x1bOC"` | `1B 4F 43` | `27 79 67` |
| **Left (alt)** | `"\x1bOD"` | `1B 4F 44` | `27 79 68` |

## Navigation

| Key | String | Hex | Decimal |
|:---|:---|:---|:---|
| **Home** | `"\x1b[H"` | `1B 5B 48` | `27 91 72` |
| **Home (alt)** | `"\x1b[1~"` | `1B 5B 31 7E` | `27 91 49 126` |
| **End** | `"\x1b[F"` | `1B 5B 46` | `27 91 70` |
| **End (alt)** | `"\x1b[4~"` | `1B 5B 34 7E` | `27 91 52 126` |

## Editing

| Key | String | Hex | Decimal |
|:---|:---|:---|:---|
| **Delete** | `"\x1b[3~"` | `1B 5B 33 7E` | `27 91 51 126` |
| **Page Up** | `"\x1b[5~"` | `1B 5B 35 7E` | `27 91 53 126` |
| **Page Down** | `"\x1b[6~"` | `1B 5B 36 7E` | `27 91 54 126` |

## Notes

- The **Esc** byte (`0x1B` / `27`) is the most common prefix for escape sequences.
- The **CSI** sequence `\x1b[` (`1B 5B`) starts Control-Sequence Introducer codes.
- **Bracketed Paste Mode** uses `\x1b[200~` to `\x1b[201~`.
- Alt-modified keys may send either `\x1b` + `<key>` or a dedicated sequence
  depending on the terminal emulator (e.g., `xterm` uses `\x1bOA` for Alt+Up,
  while `gnome-terminal` may send `\x1b[A` with the Meta bit set).
- Control characters map to ASCII values 0–31 (e.g., `Ctrl-A` = `0x01`,
  `Ctrl-Z` = `0x1A`).
