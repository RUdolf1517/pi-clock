//! Интерактивный полноэкранный интерфейс терминала.
use crate::{clock, display};
use std::fmt::Write as _;
use std::io::{self, IsTerminal, Write};

#[cfg_attr(unix, path = "tui/unix.rs")]
#[cfg_attr(not(unix), path = "tui/console.rs")]
mod platform;

struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let mut stdout = io::stdout().lock();
        #[cfg(not(unix))]
        let _ = crossterm::execute!(
            stdout,
            crossterm::style::ResetColor,
            crossterm::cursor::Show,
            crossterm::terminal::LeaveAlternateScreen
        );
        #[cfg(unix)]
        let _ = stdout.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = stdout.flush();
    }
}

pub fn run() {
    if let Err(error) = try_run() {
        eprintln!("Не удалось запустить π-clock TUI: {error}");
    }
}

pub fn try_run() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::new(
            io::ErrorKind::NotConnected,
            "запустите pi-clock в интерактивном терминале",
        ));
    }
    let _mode = platform::Mode::enter()?;
    let _screen = Screen;
    #[cfg(not(unix))]
    crossterm::execute!(
        io::stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    )?;
    #[cfg(unix)]
    io::stdout().write_all(b"\x1b[?1049h\x1b[?25l")?;
    let mut colored = true;
    let mut help = false;
    let mut last = None;
    loop {
        let now = clock::local_time().map_err(io::Error::other)?;
        let size = platform::size()?;
        if last != Some((now, size)) {
            let frame = render(
                now,
                size,
                colored,
                help,
                last.is_none_or(|(_, old)| old != size),
            );
            let mut out = io::stdout().lock();
            out.write_all(frame.as_bytes())?;
            out.flush()?;
            last = Some((now, size));
        }
        match platform::key() {
            Ok(Some('q' | 'Q' | '\x1b' | '\x03')) => return Ok(()),
            Ok(Some('c' | 'C')) => colored = !colored,
            Ok(Some('?')) => help = !help,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
            _ => continue,
        }
        last = None;
    }
}

fn render(
    (h, m, s): (u32, u32, u32),
    (width, height): (u16, u16),
    color: bool,
    help: bool,
    clear: bool,
) -> String {
    let fraction = clock::full_time_to_pi_fraction(h, m, s);
    let time = format!("{h:02}:{m:02}:{s:02}");
    let mut out = String::with_capacity(4096);
    if clear {
        out.push_str("\x1b[2J");
    }
    let w = usize::from(width);
    let full = w >= 45 && height >= 23;
    let rows = if full { 23 } else { height.min(5) };
    let mut row = 1 + (height - rows) / 2;
    let mut line = |text: &str, cells: usize, style: &str| {
        let col = 1 + w.saturating_sub(cells) / 2;
        write!(out, "\x1b[{row};{col}H\x1b[2K").unwrap();
        if color && !style.is_empty() {
            out.push_str(style);
        }
        out.push_str(text);
        if color && !style.is_empty() {
            out.push_str("\x1b[0m");
        }
        row += 1;
    };
    let cyan = "\x1b[1;96m";
    let gold = "\x1b[1;93m";
    let keys = if help {
        "Esc выход · c цвет · ? скрыть"
    } else {
        "q выход · c цвет · ? справка"
    };
    if !full {
        let pi = fraction.to_string();
        let title = if rows == 1 && w >= 22 {
            format!("{time}  {pi}")
        } else {
            time
        };
        let footer = if w >= keys.chars().count() {
            keys
        } else {
            "q выход"
        };
        let label = clock::pi_label(h, m, s);
        let mut compact = |text: &str, style: &str| {
            let cells = text.chars().count();
            if cells <= w {
                line(text, cells, style);
            } else {
                line("", 0, "");
            }
        };
        if rows > 0 {
            let title = if w >= 8 {
                &title
            } else if w >= 5 {
                &title[..5]
            } else if w >= 2 {
                &title[..2]
            } else {
                ""
            };
            compact(title, cyan);
        }
        if rows >= 2 {
            compact(&pi, gold);
        }
        if rows == 5 {
            compact(&label, "");
        }
        if rows >= 4 {
            compact("", "");
        }
        if rows >= 3 {
            compact(footer, "");
        }
        return out;
    }
    let header = format!("π-ЧАСЫ    {time}    24 ч");
    line(&header, header.chars().count(), cyan);
    let value = format!("{} = {fraction}", clock::pi_label(h, m, s));
    line(&value, value.chars().count(), gold);
    line("", 0, "");
    for face_row in display::dial(h, m, s, color).lines() {
        line(face_row, 43, "");
    }
    let legend = "◆ часовая    ◇ минутная    ◦ секундная";
    let styled = if color {
        "\x1b[1;38;5;213m◆\x1b[0m часовая    \x1b[1;38;5;45m◇\x1b[0m минутная    \x1b[1;38;5;220m◦\x1b[0m секундная"
    } else {
        legend
    };
    line(styled, legend.chars().count(), "");
    let hint = if help {
        "12 ч = 2π   ·   24 ч = 4π"
    } else {
        ""
    };
    line(hint, hint.chars().count(), "");
    line(keys, keys.chars().count(), "");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_switches_at_dial_bounds() {
        for (size, full) in [
            ((45, 23), true),
            ((44, 23), false),
            ((45, 22), false),
            ((80, 24), true),
        ] {
            let frame = render((23, 59, 59), size, false, false, true);
            assert_eq!(frame.contains('⊙'), full);
            assert!(frame.contains("86399π/21600"));
            assert!(frame.contains("23:59:59"));
            assert!(!frame.contains("\x1b[1;96m"));
        }
    }

    #[test]
    fn narrow_layout_never_shows_a_partial_fraction() {
        let frame = render((23, 59, 59), (10, 3), false, false, true);
        assert!(frame.contains("23:59:59"));
        assert!(!frame.contains("86399"));
    }
}
