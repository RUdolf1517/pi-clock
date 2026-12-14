use std::io;

pub(super) struct Mode(libc::termios);

impl Mode {
    pub fn enter() -> io::Result<Self> {
        let mut original = std::mem::MaybeUninit::uninit();
        // SAFETY: tcgetattr initializes the supplied termios on success.
        let saved = unsafe {
            if libc::tcgetattr(0, original.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            original.assume_init()
        };
        let mut raw = saved;
        raw.c_lflag &= !(libc::ECHO | libc::ICANON | libc::ISIG | libc::IEXTEN);
        raw.c_iflag &= !libc::IXON;
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        set_mode(&raw)?;
        Ok(Self(saved))
    }
}

fn set_mode(mode: &libc::termios) -> io::Result<()> {
    // SAFETY: mode points to a termios initialized from this terminal.
    if unsafe { libc::tcsetattr(0, libc::TCSANOW, mode) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

impl Drop for Mode {
    fn drop(&mut self) {
        let _ = set_mode(&self.0);
    }
}

pub(super) fn size() -> io::Result<(u16, u16)> {
    let mut size = std::mem::MaybeUninit::<libc::winsize>::uninit();
    // SAFETY: TIOCGWINSZ fills one winsize on success.
    unsafe {
        if libc::ioctl(1, libc::TIOCGWINSZ, size.as_mut_ptr()) != 0 {
            return Err(io::Error::last_os_error());
        }
        let size = size.assume_init();
        Ok((size.ws_col, size.ws_row))
    }
}

fn byte(timeout: i32) -> io::Result<Option<u8>> {
    let mut fd = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one writable pollfd for the duration of poll.
    match unsafe { libc::poll(&mut fd, 1, timeout) } {
        -1 => Err(io::Error::last_os_error()),
        0 => Ok(None),
        _ => {
            let mut buf = [0u8];
            // SAFETY: read at most one byte. Avoid buffering input past poll.
            match unsafe { libc::read(0, buf.as_mut_ptr().cast(), 1) } {
                1 => (),
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                _ => return Err(io::Error::last_os_error()),
            }
            Ok(Some(buf[0]))
        }
    }
}

pub(super) fn key() -> io::Result<Option<char>> {
    let Some(b) = byte(100)? else { return Ok(None) };
    if b != 27 {
        return Ok(Some(b as char));
    }
    // Distinguish Escape from CSI and SS3 sequences (arrows, function keys).
    match byte(35)? {
        None => return Ok(Some('\x1b')),
        Some(b'[' | b'O') => {
            while let Some(b) = byte(35)? {
                if (0x40..=0x7e).contains(&b) {
                    break;
                }
            }
        }
        _ => {}
    }
    Ok(None)
}
