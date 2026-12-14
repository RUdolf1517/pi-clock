use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use std::{io, time::Duration};
pub(super) use terminal::size;
pub(super) struct Mode;
impl Mode {
    pub fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}
impl Drop for Mode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
pub(super) fn key() -> io::Result<Option<char>> {
    if !event::poll(Duration::from_millis(100))? {
        return Ok(None);
    }
    let Event::Key(key) = event::read()? else {
        return Ok(None);
    };
    if key.kind != KeyEventKind::Press {
        return Ok(None);
    }
    Ok(match key.code {
        KeyCode::Esc => Some('\x1b'),
        KeyCode::Char('c' | 'C') if key.modifiers.contains(KeyModifiers::CONTROL) => Some('\x03'),
        KeyCode::Char(c) => Some(c),
        _ => None,
    })
}
