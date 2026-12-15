use crossterm::{
    cursor::Show,
    event::{DisableBracketedPaste, EnableBracketedPaste},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, stdout};

pub(super) struct Screen {
    active: bool,
    #[cfg(windows)]
    modes: windows::Modes,
}

impl Screen {
    pub fn enter() -> io::Result<Self> {
        if terminal::is_raw_mode_enabled()? {
            return Err(io::Error::other("Terminal is already in raw mode"));
        }
        let mut screen = Self {
            active: false,
            #[cfg(windows)]
            modes: windows::Modes::capture()?,
        };
        terminal::enable_raw_mode()?;
        // Arm cleanup before writing anything, including partial writes.
        screen.active = true;
        execute!(stdout(), EnterAlternateScreen)?;
        execute!(stdout(), EnableBracketedPaste)?;
        Ok(screen)
    }

    pub fn restore(&mut self) -> io::Result<()> {
        if !self.active {
            return Ok(());
        }
        // Eager evaluation ensures one failure cannot skip later repairs.
        let result = execute!(stdout(), DisableBracketedPaste)
            .and(execute!(stdout(), LeaveAlternateScreen))
            .and(execute!(stdout(), Show))
            .and(terminal::disable_raw_mode());
        #[cfg(windows)]
        let result = result.and(self.modes.restore());
        self.active = false;
        result
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

// Crossterm 0.29 toggles assumed Windows defaults and can enable VT output.
// Preserve both original mode words, including non-default input flags.
#[cfg(windows)]
mod windows {
    use std::{
        io,
        os::windows::io::{AsRawHandle, RawHandle},
    };

    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleMode(handle: RawHandle, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: RawHandle, mode: u32) -> i32;
    }

    pub struct Modes {
        input: u32,
        output: u32,
    }

    impl Modes {
        pub fn capture() -> io::Result<Self> {
            let mut modes = Self {
                input: 0,
                output: 0,
            };
            // SAFETY: live borrowed standard handles and writable DWORDs.
            unsafe {
                if GetConsoleMode(io::stdin().as_raw_handle(), &mut modes.input) == 0
                    || GetConsoleMode(io::stdout().as_raw_handle(), &mut modes.output) == 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(modes)
        }

        pub fn restore(&self) -> io::Result<()> {
            // SAFETY: the same standard streams stay open throughout the session.
            unsafe {
                let input = SetConsoleMode(io::stdin().as_raw_handle(), self.input);
                let output = SetConsoleMode(io::stdout().as_raw_handle(), self.output);
                if input == 0 || output == 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        }
    }
}
