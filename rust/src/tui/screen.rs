use anyhow::{ensure, Result};
use crossterm::{
    cursor::Show,
    event::{DisableBracketedPaste, EnableBracketedPaste},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::Backend, layout::Rect, Frame, Terminal, TerminalOptions, Viewport};
use std::io::{self, stdout};

pub(super) struct Screen<F: FnOnce() -> io::Result<()>>(Option<F>);

pub(super) fn enter() -> io::Result<Screen<impl FnOnce() -> io::Result<()>>> {
    if terminal::is_raw_mode_enabled()? {
        return Err(io::Error::other("Terminal is already in raw mode"));
    }
    #[cfg(windows)]
    let modes = windows::Modes::capture()?;
    terminal::enable_raw_mode()?;
    // Arm cleanup before writing anything, including partial writes.
    let screen = Screen(Some(move || {
        // Eager evaluation ensures one failure cannot skip later repairs.
        let result = execute!(stdout(), DisableBracketedPaste)
            .and(execute!(stdout(), LeaveAlternateScreen))
            .and(execute!(stdout(), Show))
            .and(terminal::disable_raw_mode());
        #[cfg(windows)]
        let result = result.and(modes.restore());
        result
    }));
    execute!(stdout(), EnterAlternateScreen)?;
    execute!(stdout(), EnableBracketedPaste)?;
    Ok(screen)
}

impl<F: FnOnce() -> io::Result<()>> Screen<F> {
    pub(super) fn run(mut self, work: impl FnOnce() -> Result<()>) -> Result<()> {
        work()?;
        self.restore()?;
        Ok(())
    }

    fn restore(&mut self) -> io::Result<()> {
        self.0.take().map_or(Ok(()), |restore| restore())
    }
}

impl<F: FnOnce() -> io::Result<()>> Drop for Screen<F> {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

// The backend is never allowed to choose buffer dimensions. Fixed viewports
// disable Ratatui's implicit size lookup both at construction and on draw.
fn checked_area(size: io::Result<(u16, u16)>) -> Result<Rect> {
    let (width, height) = size?;
    let cells = usize::from(width).checked_mul(usize::from(height));
    ensure!(
        (1..=500).contains(&width)
            && (1..=240).contains(&height)
            && cells.is_some_and(|n| n <= 60_000),
        "Unsupported terminal size {width}x{height} (maximum 500 columns, 240 rows, 60000 cells)"
    );
    Ok(Rect::new(0, 0, width, height))
}

pub(super) struct Display<B: Backend>(Terminal<B>);

impl<B: Backend> Display<B>
where
    B::Error: Send + Sync + 'static,
{
    pub(super) fn new(backend: B, size: io::Result<(u16, u16)>) -> Result<Self> {
        let viewport = Viewport::Fixed(checked_area(size)?);
        Ok(Self(Terminal::with_options(
            backend,
            TerminalOptions { viewport },
        )?))
    }

    pub(super) fn draw(
        &mut self,
        size: io::Result<(u16, u16)>,
        render: impl FnOnce(&mut Frame),
    ) -> Result<()> {
        let area = checked_area(size)?;
        if self.0.get_frame().area() != area {
            self.0.resize(area)?;
        }
        self.0.draw(render)?;
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, buffer::Cell};

    #[test]
    fn allocation_limits_cover_both_buffers() {
        for size in [(1, 1), (24, 6), (80, 24), (500, 120), (250, 240)] {
            assert!(checked_area(Ok(size)).is_ok());
        }
        for size in [
            (0, 24),
            (80, 0),
            (501, 1),
            (1, 241),
            (500, 121),
            (u16::MAX, u16::MAX),
        ] {
            assert!(checked_area(Ok(size)).is_err());
        }
        let bytes = std::mem::size_of::<Cell>() * 2 * 60_000;
        println!("Two 60000-cell buffers: {bytes} bytes before spare capacity");
        assert!(bytes <= 8 * 1024 * 1024);
    }

    #[test]
    fn failed_initial_size_or_resize_restores_once_without_rendering() {
        for initial in [true, false] {
            for unavailable in [true, false] {
                let mut restores = 0;
                let screen = Screen(Some(|| {
                    restores += 1;
                    Ok(())
                }));
                let bad = || {
                    if unavailable {
                        Err(io::Error::other("injected size failure"))
                    } else {
                        Ok((500, 121))
                    }
                };
                let result = screen.run(|| {
                    let mut display = Display::new(
                        TestBackend::new(80, 24),
                        if initial { bad() } else { Ok((80, 24)) },
                    )?;
                    assert!(!initial);
                    display.draw(Ok((24, 6)), |f| {
                        assert_eq!(f.area(), Rect::new(0, 0, 24, 6))
                    })?;
                    let failure = display.draw(bad(), |_| panic!("rendered invalid size"));
                    assert_eq!(display.0.get_frame().area(), Rect::new(0, 0, 24, 6));
                    failure
                });
                assert!(result.is_err());
                assert_eq!(restores, 1);
            }
        }
    }

    #[test]
    fn cleanup_is_attempted_once_even_on_unwind_or_restore_failure() {
        use std::cell::Cell;
        let restores = Cell::new(0);
        let guard = || {
            Screen(Some(|| {
                restores.set(restores.get() + 1);
                Err(io::Error::other("injected restore failure"))
            }))
        };
        assert!(guard().run(|| Ok(())).is_err());
        assert_eq!(restores.get(), 1);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            guard().run(|| panic!("injected render panic"))
        }))
        .is_err());
        assert_eq!(restores.get(), 2);
    }

    #[test]
    fn simulated_resize_never_uses_unchecked_backend_dimensions() {
        let mut display = Display::new(TestBackend::new(100, 30), Ok((24, 6))).unwrap();
        display.0.backend_mut().resize(120, 40);
        display
            .draw(Ok((80, 24)), |f| {
                assert_eq!(f.area(), Rect::new(0, 0, 80, 24))
            })
            .unwrap();
    }
}
