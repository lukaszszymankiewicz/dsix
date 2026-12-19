#![allow(dead_code)]

use std::io::{self, BufRead, Write};
use std::mem;

pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Quit,
    Other,
}

pub struct TermRend {
    stdout: io::Stdout,
    buffer: Vec<u8>,
    frame: Vec<u8>, // bytes of one frame, reused between renders
    rows: usize,
    cols: usize,
    original_termios: Option<libc::termios>, // settings from before raw mode
}

impl TermRend {
    pub fn new(rows: usize, cols: usize) -> TermRend {
        return TermRend {
            stdout: io::stdout(),
            buffer: vec![b' '; rows * cols], // one space per screen cell
            frame: Vec::new(),
            rows: rows,
            cols: cols,
            original_termios: None,
        };
    }

    pub fn add_char(&mut self, row: usize, col: usize, c: char) -> io::Result<()> {
        let idx = row * self.cols + col;

        if idx >= self.buffer.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "position out of range"));
        }

        if !c.is_ascii() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "character is not ASCII"));
        }

        self.buffer[idx] = c as u8;
        return Ok(());
    }

    pub fn add_str(&mut self, row: usize, col: usize, s: &str) -> io::Result<()> {
        let start = row * self.cols + col;
        let end = start + s.len();

        if end > self.buffer.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "position out of range"));
        }

        if !s.is_ascii() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "character is not ASCII"));
        }

        self.buffer[start..end].copy_from_slice(s.as_bytes());
        return Ok(());
    }

    pub fn render(&mut self) -> io::Result<()> {
        let mut frame = mem::take(&mut self.frame);
        frame.clear();

        for (row, line) in self.buffer.chunks(self.cols).enumerate() {
            self.jump_to_row(&mut frame, row)?;
            frame.extend_from_slice(line);
        }

        (&self.stdout).write_all(&frame)?;
        self.frame = frame;
        (&self.stdout).flush()?;
        self.buffer.fill(b' ');
        return Ok(());
    }

    pub fn clear(&mut self) -> io::Result<()> {
        // erase the whole screen (ESC[2J), the cursor does not move
        (&self.stdout).write_all(b"\x1b[2J")?;
        self.jump_to_row(&mut &self.stdout, 0)?;
        (&self.stdout).flush()?;
        self.buffer.fill(b' ');
        return Ok(());
    }

    pub fn hide_cursor(&self) -> io::Result<()> {
        // hide the cursor (ESC[?25l)
        (&self.stdout).write_all(b"\x1b[?25l")?;
        (&self.stdout).flush()?;
        return Ok(());
    }

    pub fn show_cursor(&self) -> io::Result<()> {
        // show the cursor (ESC[?25h)
        (&self.stdout).write_all(b"\x1b[?25h")?;
        (&self.stdout).flush()?;
        return Ok(());
    }

    pub fn enter_alt_screen(&self) -> io::Result<()> {
        // switch to the alternate screen (ESC[?1049h)
        (&self.stdout).write_all(b"\x1b[?1049h")?;
        (&self.stdout).flush()?;
        return Ok(());
    }

    pub fn leave_alt_screen(&self) -> io::Result<()> {
        // switch back to the normal screen (ESC[?1049l)
        (&self.stdout).write_all(b"\x1b[?1049l")?;
        (&self.stdout).flush()?;
        return Ok(());
    }

    pub fn enable_raw_mode(&mut self) -> io::Result<()> {
        unsafe {
            let mut original: libc::termios = mem::zeroed();
            if libc::tcgetattr(libc::STDIN_FILENO, &mut original) != 0 {
                return Err(io::Error::last_os_error());
            }

            let mut raw = original;
            libc::cfmakeraw(&mut raw);
            if libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) != 0 {
                return Err(io::Error::last_os_error());
            }

            self.original_termios = Some(original);
        }
        return Ok(());
    }

    pub fn disable_raw_mode(&mut self) -> io::Result<()> {
        if let Some(original) = self.original_termios.take() {
            unsafe {
                if libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &original) != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
        }
        return Ok(());
    }

    fn jump_to_row(&self, out: &mut impl Write, row: usize) -> io::Result<()> {
        if row >= self.rows {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "row out of range"));
        }

        write!(out, "\x1b[{};1H", row + 1)?;
        return Ok(());
    }
}

pub fn read_key() -> io::Result<Key> {
    let mut stdin = io::stdin().lock();
    let bytes = stdin.fill_buf()?; // waits for at least one byte

    let (key, used) = match bytes {
        [0x1b, b'[', b'A', ..] => (Key::Up, 3),
        [0x1b, b'[', b'B', ..] => (Key::Down, 3),
        [0x1b, b'[', b'C', ..] => (Key::Right, 3),
        [0x1b, b'[', b'D', ..] => (Key::Left, 3),
        [b'q' | b'Q', ..] => (Key::Quit, 1),
        _ => (Key::Other, bytes.len()),
    };

    stdin.consume(used);
    return Ok(key);
}
